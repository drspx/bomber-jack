//! Network client: sends local input every fixed tick, mirrors the server's world from reliable
//! events, and smooths remote players and bombs through a small snapshot jitter buffer.

use std::collections::VecDeque;
use std::net::{SocketAddr, UdpSocket};
use std::time::SystemTime;

use bevy::prelude::*;
use bevy_renet::netcode::{
    ClientAuthentication, NetcodeClientPlugin, NetcodeClientTransport, NetcodeErrorEvent,
};
use bevy_renet::renet::{ConnectionConfig, DefaultChannel};
use bevy_renet::{RenetClient, RenetClientPlugin, RenetReceive, client_connected};
use rand::RngExt;

use crate::gameplay::animal::{Animal, spawn_animal};
use crate::gameplay::audio::SfxQueue;
use crate::gameplay::bomb::{self, Bomb, BombMotion, spawn_flame};
use crate::gameplay::bots::{self, Bot};
use crate::gameplay::grid::{Arena, FlameCell};
use crate::gameplay::items::{Diseases, Item, Powerup, spawn_item};
use crate::gameplay::lobby::{MySlot, ToggleReady};
use crate::gameplay::player::{Dead, Human, KEY_BINDINGS, Player, PlayerInput, SimPos};
use crate::gameplay::round::{RoundState, Scoreboard, spawn_wall};
use crate::gameplay::sprites::SpriteAssets;
use crate::gameplay::{AppState, Role, RoundEntity, spawn_arena, spawn_player};
use crate::shared::*;

use super::{Launch, MenuStatus, NetMode, SessionLabel};

/// Snapshots buffered beyond this are skipped so latency can't build up.
const MAX_BUFFERED: usize = 3;

pub struct ClientPlugin;

impl Plugin for ClientPlugin {
    fn build(&self, app: &mut App) {
        let running = resource_exists::<RenetClient>;
        app.add_plugins((RenetClientPlugin, NetcodeClientPlugin))
            .init_resource::<ClientState>()
            .add_observer(|e: On<NetcodeErrorEvent>| error!("netcode: {}", *e))
            .add_observer(toggle_ready)
            .add_systems(PreUpdate, receive.after(RenetReceive).run_if(running))
            .add_systems(Update, handle_disconnect.run_if(running))
            .add_systems(
                FixedUpdate,
                (
                    apply_snapshot,
                    bots::bot_think,
                    send_input.run_if(client_connected),
                    bomb::tick_flames,
                )
                    .chain()
                    .run_if(running)
                    .run_if(in_state(AppState::Match)),
            );
    }
}

/// Connect to a server. The menu stays up ("connecting…") until the lobby arrives.
pub fn connect(commands: &mut Commands, addr: SocketAddr, autopilot: bool) -> Result<(), String> {
    let socket = UdpSocket::bind(SocketAddr::from(([0, 0, 0, 0], 0)))
        .map_err(|e| format!("Can't open a UDP socket: {e}"))?;
    let auth = ClientAuthentication::Unsecure {
        client_id: rand::rng().random(),
        protocol_id: PROTOCOL_ID,
        server_addr: addr,
        user_data: None,
    };
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap();
    let transport = NetcodeClientTransport::new(now, auth, socket)
        .map_err(|e| format!("Can't connect to {addr}: {e}"))?;
    info!(
        "Connecting to {addr}{}",
        if autopilot { " (autopilot)" } else { "" }
    );
    commands.insert_resource(RenetClient::new(ConnectionConfig::default()));
    commands.insert_resource(transport);
    commands.insert_resource(ClientState {
        autopilot,
        ..default()
    });
    commands.insert_resource(Role::Client);
    commands.insert_resource(MySlot(None));
    commands.insert_resource(SessionLabel(format!("client of {addr}")));
    commands.insert_resource(MenuStatus(format!("Connecting to {addr}...")));
    if !autopilot {
        commands.spawn((
            Human {
                keys: KEY_BINDINGS[0],
                held: Vec::new(),
            },
            PlayerInput::default(),
        ));
    }
    Ok(())
}

/// Leaving the session (or giving up on connecting).
pub fn stop(
    mut commands: Commands,
    client: Option<ResMut<RenetClient>>,
    transport: Option<ResMut<NetcodeClientTransport>>,
) {
    if let (Some(mut client), Some(mut transport)) = (client, transport) {
        if client.is_connected() {
            transport.disconnect();
        }
        client.disconnect();
        commands.remove_resource::<RenetClient>();
        commands.remove_resource::<NetcodeClientTransport>();
    }
}

fn toggle_ready(
    _: On<ToggleReady>,
    role: Res<Role>,
    client: Option<ResMut<RenetClient>>,
    info: Res<LobbyInfo>,
    me: Res<MySlot>,
) {
    let (Role::Client, Some(mut client)) = (*role, client) else {
        return;
    };
    let ready =
        me.0.and_then(|s| info.roster.iter().find(|r| r.slot == s))
            .is_some_and(|r| r.ready);
    client.send_message(
        DefaultChannel::ReliableOrdered,
        encode(&ClientMessage::Ready(!ready)),
    );
}

/// Server entity id of a mirrored bomb or item.
#[derive(Component)]
pub struct NetId(pub u64);

#[derive(Resource, Default)]
pub struct ClientState {
    slot: Option<u8>,
    round: u32,
    last_tick: Option<u32>,
    buffer: VecDeque<Snapshot>,
    autopilot: bool,
    bomb_presses: u8,
    action_presses: u8,
}

impl ClientState {
    /// Queue a snapshot unless it's from another round or older than one already queued.
    pub fn buffer_snapshot(&mut self, snap: Snapshot) {
        if snap.round != self.round || self.last_tick.is_some_and(|t| snap.tick <= t) {
            return;
        }
        self.last_tick = Some(snap.tick);
        self.buffer.push_back(snap);
    }

    /// One snapshot per fixed tick; drop the oldest if the buffer has grown too long.
    pub fn next_snapshot(&mut self) -> Option<Snapshot> {
        while self.buffer.len() > MAX_BUFFERED {
            self.buffer.pop_front();
        }
        self.buffer.pop_front()
    }

    /// Turn latched button presses into the counters the server diffs.
    pub fn input_message(&mut self, input: &mut PlayerInput) -> ClientInput {
        if std::mem::take(&mut input.bomb) {
            self.bomb_presses = self.bomb_presses.wrapping_add(1);
        }
        if std::mem::take(&mut input.action) {
            self.action_presses = self.action_presses.wrapping_add(1);
        }
        ClientInput {
            dir: input.dir,
            bomb_presses: self.bomb_presses,
            action_presses: self.action_presses,
        }
    }
}

pub fn from_net_motion(motion: NetMotion) -> BombMotion {
    match motion {
        NetMotion::Stationary => BombMotion::Stationary,
        NetMotion::Sliding { dir } => BombMotion::Sliding {
            dir,
            kicker: Entity::PLACEHOLDER,
        },
        NetMotion::Airborne {
            to,
            dir,
            seg,
            left,
            done,
            total,
        } => BombMotion::Airborne {
            to: from_net_cell(to),
            dir,
            seg,
            left: left.into(),
            done: done.into(),
            total: total.into(),
        },
        NetMotion::Carried => BombMotion::Carried {
            by: Entity::PLACEHOLDER,
        },
    }
}

fn vec(p: NetPos) -> Vec2 {
    Vec2::new(p[0], p[1])
}

/// Reliable events are applied immediately (one cached system run each, so entities spawned by
/// one event are visible to the next); snapshots go to the jitter buffer.
fn receive(world: &mut World) {
    let mut events = Vec::new();
    {
        let mut client = world.resource_mut::<RenetClient>();
        for channel in [DefaultChannel::ReliableOrdered, DefaultChannel::Unreliable].map(u8::from) {
            while let Some(bytes) = client.receive_message(channel) {
                match decode::<ServerMessage>(&bytes) {
                    Some(msg) => events.push(msg),
                    None => warn!("Undecodable server message ({} bytes)", bytes.len()),
                }
            }
        }
    }
    for msg in events {
        match msg {
            ServerMessage::Snapshot(snap) => {
                world.resource_mut::<ClientState>().buffer_snapshot(snap)
            }
            msg => {
                if let Err(e) = world.run_system_cached_with(apply_event, msg) {
                    error!("apply_event: {e}");
                }
            }
        }
    }
}

fn spawn_bomb(commands: &mut Commands, sprites: &SpriteAssets, b: &BombSpawn, owner: Entity) {
    let pos = vec(b.pos);
    commands.spawn((
        RoundEntity,
        NetId(b.id),
        sprites.bomb(),
        Transform::from_translation(pos.extend(2.0)),
        Bomb {
            owner,
            range: b.range.into(),
            fuse: BOMB_FUSE_SECS,
            pos,
            prev: pos,
            jelly: false,
            age: 0.0,
            motion: BombMotion::Stationary,
        },
    ));
}

fn spawn_net_item(commands: &mut Commands, sprites: &SpriteAssets, item: &NetItem) {
    let Some(&kind) = Powerup::ALL.get(item.kind as usize) else {
        warn!("Unknown item kind {}", item.kind);
        return;
    };
    let e = spawn_item(commands, sprites, from_net_cell(item.cell), kind);
    commands.entity(e).insert(NetId(item.id));
}

fn apply_event(
    In(msg): In<ServerMessage>,
    mut commands: Commands,
    mut state: ResMut<ClientState>,
    mut arena: ResMut<Arena>,
    mut sprites: ResMut<SpriteAssets>,
    round_entities: Query<Entity, With<RoundEntity>>,
    players: Query<(Entity, &Player)>,
    net: Query<(Entity, &NetId)>,
    items: Query<(Entity, &Item)>,
    app_state: Res<State<AppState>>,
    mut next_state: ResMut<NextState<AppState>>,
    mut my_slot: ResMut<MySlot>,
    mut lobby: ResMut<LobbyInfo>,
    mut settings: ResMut<MatchSettings>,
    mut score: ResMut<Scoreboard>,
    mut sfx: ResMut<SfxQueue>,
) {
    let mut go_to = |s: AppState| {
        if *app_state.get() != s {
            next_state.set(s);
        }
    };
    let by_net_id = |id: u64| net.iter().find(|(_, n)| n.0 == id).map(|(e, _)| e);
    let player = |id: u8| {
        players
            .iter()
            .find(|(_, p)| p.id == usize::from(id))
            .map(|(e, _)| e)
    };
    match msg {
        ServerMessage::Welcome { slot } => {
            info!("Joined as player {}", slot + 1);
            state.slot = Some(slot);
            my_slot.0 = Some(slot);
        }
        ServerMessage::Lobby(info) => {
            *settings = info.settings.clone();
            *lobby = info;
            go_to(AppState::Lobby);
        }
        ServerMessage::Score(s) => *score = s,
        ServerMessage::WallDropped(cell) => {
            let cell = from_net_cell(cell);
            arena.set(cell, Tile::HardBlock);
            if let Some(e) = arena.soft_entities.remove(&cell) {
                commands.entity(e).despawn();
            }
            for (e, item) in &items {
                if item.cell == cell {
                    commands.entity(e).despawn();
                }
            }
            spawn_wall(&mut commands, &sprites, cell);
        }
        ServerMessage::Sfx(list) => sfx.play.extend(list),
        ServerMessage::RoundStart {
            round,
            theme,
            size,
            tiles,
            items,
            bombs,
        } => {
            let Some(new_arena) = Arena::new(from_net_cell(size), tiles) else {
                error!("RoundStart tiles don't fit a {size:?} arena");
                return;
            };
            for e in &round_entities {
                commands.entity(e).despawn();
            }
            *arena = new_arena;
            sprites.use_theme(&theme);
            spawn_arena(&mut commands, &mut arena, &sprites);
            for item in &items {
                spawn_net_item(&mut commands, &sprites, item);
            }
            // Players are recreated by the next snapshot, so owners aren't known yet.
            for b in &bombs {
                spawn_bomb(&mut commands, &sprites, b, Entity::PLACEHOLDER);
            }
            state.round = round;
            state.buffer.clear();
            go_to(AppState::Match);
        }
        ServerMessage::BombPlaced(b) => {
            if by_net_id(b.id).is_none() {
                let owner = player(b.owner).unwrap_or(Entity::PLACEHOLDER);
                spawn_bomb(&mut commands, &sprites, &b, owner);
            }
        }
        ServerMessage::BombRemoved(id) | ServerMessage::ItemRemoved(id) => {
            if let Some(e) = by_net_id(id) {
                commands.entity(e).despawn();
            }
        }
        ServerMessage::Explosion(flames) => {
            for (cell, part) in flames {
                let cell = from_net_cell(cell);
                spawn_flame(&mut commands, &sprites, FlameCell { cell, part });
            }
        }
        ServerMessage::BlockDestroyed(cell) => {
            let cell = from_net_cell(cell);
            arena.set(cell, Tile::Floor);
            if let Some(e) = arena.soft_entities.remove(&cell) {
                commands.entity(e).despawn();
            }
        }
        ServerMessage::ItemSpawned(item) => {
            if by_net_id(item.id).is_none() {
                spawn_net_item(&mut commands, &sprites, &item);
            }
        }
        ServerMessage::PlayerDied(id) => {
            if let Some(e) = player(id) {
                commands.entity(e).insert(Dead);
            }
        }
        ServerMessage::Snapshot(_) => unreachable!("snapshots are buffered"),
    }
}

/// Advance mirrored players and bombs by one buffered snapshot. `prev` always rolls forward, so
/// `Update` interpolates between the last two applied snapshots exactly like the local simulation.
pub fn apply_snapshot(
    mut commands: Commands,
    mut state: ResMut<ClientState>,
    sprites: Res<SpriteAssets>,
    mut players: Query<(&mut Player, &mut SimPos, Has<Dead>, Entity)>,
    mut bombs: Query<(&NetId, &mut Bomb)>,
    mut animals: Query<&mut Animal>,
    mut round: ResMut<RoundState>,
) {
    for (_, mut pos, ..) in &mut players {
        pos.prev = pos.cur;
    }
    for (_, mut b) in &mut bombs {
        b.prev = b.pos;
    }
    for mut a in &mut animals {
        a.prev = a.pos;
    }
    let Some(snap) = state.next_snapshot() else {
        return;
    };
    round.time_left = snap.time_left;
    round.countdown = snap.countdown;
    for np in &snap.players {
        let pos = vec(np.pos);
        let diseases = Diseases::from_mask(np.diseases);
        // Only `stunned()` matters for rendering.
        let stun = if np.stunned {
            BITE_STUN_SECS + STUN_GRACE_SECS
        } else {
            0.0
        };
        match players
            .iter_mut()
            .find(|(p, ..)| p.id == usize::from(np.id))
        {
            Some((mut p, mut sim, dead, e)) => {
                sim.cur = pos;
                p.facing = np.facing;
                p.diseases = diseases;
                p.stun = stun;
                // Death is sticky: a late snapshot can't revive anyone.
                if !np.alive && !dead {
                    commands.entity(e).insert(Dead);
                }
            }
            None => {
                let mut player = Player::new(np.id.into());
                player.facing = np.facing;
                player.diseases = diseases;
                player.stun = stun;
                let mut e = spawn_player(&mut commands, &sprites, player, pos);
                if !np.alive {
                    e.insert(Dead);
                }
                if state.autopilot && state.slot == Some(np.id) {
                    e.insert((Bot::default(), PlayerInput::default()));
                }
            }
        }
    }
    for na in &snap.animals {
        let apply = |a: &mut Animal| {
            a.pos = vec(na.pos);
            a.facing = na.facing;
            // Death is sticky, like players.
            a.alive &= na.alive;
            a.attack = if na.attacking {
                a.species.attack_pose_secs()
            } else {
                0.0
            };
            a.lift = na.lift;
        };
        match animals.iter_mut().find(|a| a.id == na.id) {
            Some(mut a) => apply(&mut a),
            None => {
                let mut animal = Animal::new(na.id, na.species, world_to_cell(vec(na.pos)));
                apply(&mut animal);
                animal.prev = animal.pos;
                spawn_animal(&mut commands, &sprites, animal);
            }
        }
    }
    for nb in &snap.bombs {
        if let Some((_, mut b)) = bombs.iter_mut().find(|(n, _)| n.0 == nb.id) {
            b.pos = vec(nb.pos);
            b.fuse = nb.fuse;
            b.age = nb.age;
            b.motion = from_net_motion(nb.motion);
            if b.pos.distance(b.prev) > TILE_SIZE {
                // Wrapped across the arena: don't interpolate across the screen.
                b.prev = b.pos;
            }
        }
    }
}

fn send_input(
    mut client: ResMut<RenetClient>,
    mut state: ResMut<ClientState>,
    mut inputs: Query<&mut PlayerInput>,
) {
    let Ok(mut input) = inputs.single_mut() else {
        return;
    };
    let msg = state.input_message(&mut input);
    client.send_message(DefaultChannel::Unreliable, encode(&msg));
}

/// Lost the server: back to the menu, or quit if this window was launched with `--client`.
fn handle_disconnect(
    mut commands: Commands,
    client: Res<RenetClient>,
    launch: Res<Launch>,
    mut status: ResMut<MenuStatus>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(reason) = client.disconnect_reason() else {
        return;
    };
    error!("Disconnected from server: {reason}");
    if matches!(launch.mode, NetMode::Client { .. }) {
        exit.write(AppExit::from_code(1));
    } else {
        status.0 = format!("Disconnected: {reason}");
        commands.remove_resource::<RenetClient>();
        commands.remove_resource::<NetcodeClientTransport>();
        commands.set_state(AppState::Menu);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::player::Remote;
    use crate::network::server::to_net_motion;
    use bevy::ecs::system::RunSystemOnce;

    fn snap(round: u32, tick: u32, players: Vec<NetPlayer>) -> Snapshot {
        Snapshot {
            round,
            tick,
            time_left: 0.0,
            countdown: 0.0,
            players,
            bombs: Vec::new(),
            animals: Vec::new(),
        }
    }

    #[test]
    fn jitter_buffer_drops_stale_and_caps_latency() {
        let mut state = ClientState {
            round: 2,
            ..default()
        };
        state.buffer_snapshot(snap(1, 50, vec![]));
        state.buffer_snapshot(snap(2, 10, vec![]));
        state.buffer_snapshot(snap(2, 9, vec![]));
        state.buffer_snapshot(snap(2, 10, vec![]));
        assert_eq!(
            state.buffer.len(),
            1,
            "other-round and out-of-order dropped"
        );
        for tick in 11..=15 {
            state.buffer_snapshot(snap(2, tick, vec![]));
        }
        assert_eq!(state.next_snapshot().unwrap().tick, 13);
        assert_eq!(state.next_snapshot().unwrap().tick, 14);
        assert_eq!(state.next_snapshot().unwrap().tick, 15);
        assert!(state.next_snapshot().is_none());
    }

    #[test]
    fn client_presses_reach_server_input_once() {
        let mut state = ClientState::default();
        let mut remote = Remote::new(1);
        let (mut local, mut server) = (PlayerInput::default(), PlayerInput::default());
        remote.apply(&state.input_message(&mut local), &mut server);
        local.bomb = true;
        local.dir = Some(Dir::Right);
        let msg = state.input_message(&mut local);
        assert!(!local.bomb, "latch consumed");
        // The same packet arriving twice still means one press.
        remote.apply(&msg, &mut server);
        remote.apply(&msg, &mut server);
        assert_eq!(
            (server.dir, server.bomb, server.action),
            (Some(Dir::Right), true, false)
        );
    }

    #[test]
    fn bomb_motion_survives_the_wire() {
        let airborne = crate::gameplay::bomb::launch(
            IVec2::new(3, 4),
            Dir::Left,
            THROW_TILES,
            IVec2::new(17, 13),
        );
        for m in [BombMotion::Stationary, airborne] {
            assert_eq!(from_net_motion(to_net_motion(m)), m);
        }
        assert!(matches!(
            from_net_motion(NetMotion::Sliding { dir: Dir::Up }),
            BombMotion::Sliding { dir: Dir::Up, .. }
        ));
    }

    fn test_world() -> World {
        let mut world = World::new();
        world.insert_resource(SpriteAssets {
            arena: default(),
            themes: default(),
            animals: default(),
            animal_layout: default(),
            arena_layout: default(),
            bomber: default(),
            bomber_layout: default(),
            fx: default(),
            fx_layout: default(),
            items: default(),
            items_layout: default(),
        });
        world.insert_resource(ClientState {
            round: 1,
            ..default()
        });
        world.init_resource::<RoundState>();
        world
    }

    fn net_player(id: u8, x: f32, alive: bool) -> NetPlayer {
        NetPlayer {
            id,
            pos: [x, 0.0],
            facing: Dir::Right,
            alive,
            diseases: 0,
            stunned: false,
        }
    }

    #[test]
    fn snapshot_apply_spawns_moves_and_keeps_death_sticky() {
        let mut world = test_world();
        let push = |world: &mut World, tick, players| {
            world
                .resource_mut::<ClientState>()
                .buffer_snapshot(snap(1, tick, players));
            world.run_system_once(apply_snapshot).unwrap();
        };
        push(
            &mut world,
            1,
            vec![net_player(0, 10.0, true), net_player(1, 0.0, false)],
        );
        push(
            &mut world,
            2,
            vec![net_player(0, 14.0, true), net_player(1, 0.0, true)],
        );

        let mut q = world.query::<(&Player, &SimPos, Has<Dead>)>();
        let mut seen: Vec<_> = q
            .iter(&world)
            .map(|(p, s, dead)| (p.id, s.prev.x, s.cur.x, dead))
            .collect();
        seen.sort_by_key(|s| s.0);
        assert_eq!(seen, vec![(0, 10.0, 14.0, false), (1, 0.0, 0.0, true)]);

        // No new snapshot: the player holds still (prev catches up) instead of extrapolating.
        world.run_system_once(apply_snapshot).unwrap();
        let s = q.iter(&world).find(|(p, ..)| p.id == 0).unwrap().1;
        assert_eq!((s.prev.x, s.cur.x), (14.0, 14.0));
    }
}
