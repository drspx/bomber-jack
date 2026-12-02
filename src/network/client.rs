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

use crate::gameplay::bomb::{self, Bomb, BombMotion, spawn_flame};
use crate::gameplay::bots::{self, Bot};
use crate::gameplay::grid::{Arena, FlameCell};
use crate::gameplay::items::{Diseases, Powerup, spawn_item};
use crate::gameplay::player::{Dead, Human, KEY_BINDINGS, Player, PlayerInput, SimPos};
use crate::gameplay::sprites::SpriteAssets;
use crate::gameplay::{RoundEntity, spawn_arena, spawn_player};
use crate::shared::*;

/// Snapshots buffered beyond this are skipped so latency can't build up.
const MAX_BUFFERED: usize = 3;

pub fn build(app: &mut App, addr: SocketAddr, autopilot: bool) {
    let socket = UdpSocket::bind(SocketAddr::from(([0, 0, 0, 0], 0))).expect("bind UDP socket");
    let auth = ClientAuthentication::Unsecure {
        client_id: rand::rng().random(),
        protocol_id: PROTOCOL_ID,
        server_addr: addr,
        user_data: None,
    };
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap();
    let transport = NetcodeClientTransport::new(now, auth, socket).expect("netcode transport");
    info!(
        "Connecting to {addr}{}",
        if autopilot { " (autopilot)" } else { "" }
    );

    app.add_plugins((RenetClientPlugin, NetcodeClientPlugin))
        .insert_resource(RenetClient::new(ConnectionConfig::default()))
        .insert_resource(transport)
        .insert_resource(ClientState {
            autopilot,
            ..default()
        })
        .add_observer(|e: On<NetcodeErrorEvent>| error!("netcode: {}", *e))
        .add_systems(Startup, move |mut commands: Commands| {
            if !autopilot {
                commands.spawn((
                    Human {
                        keys: KEY_BINDINGS[0],
                        held: Vec::new(),
                    },
                    PlayerInput::default(),
                ));
            }
        })
        .add_systems(PreUpdate, receive.after(RenetReceive))
        .add_systems(Update, exit_on_disconnect)
        .add_systems(
            FixedUpdate,
            (
                apply_snapshot,
                bots::bot_think,
                send_input.run_if(client_connected),
                bomb::tick_flames,
            )
                .chain(),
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
    sprites: Res<SpriteAssets>,
    round_entities: Query<Entity, With<RoundEntity>>,
    players: Query<(Entity, &Player)>,
    net: Query<(Entity, &NetId)>,
    mut windows: Query<&mut Window>,
) {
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
            let controls = if state.autopilot {
                "autopilot"
            } else {
                "Arrows/Space/Enter"
            };
            for mut w in &mut windows {
                w.title = format!("Atomic Bomber — client P{} ({controls})", slot + 1);
            }
        }
        ServerMessage::RoundStart {
            round,
            tiles,
            items,
            bombs,
        } => {
            if tiles.len() != (GRID_WIDTH * GRID_HEIGHT) as usize {
                error!("RoundStart with {} tiles", tiles.len());
                return;
            }
            for e in &round_entities {
                commands.entity(e).despawn();
            }
            for (i, tile) in tiles.into_iter().enumerate() {
                let i = i as i32;
                arena.set(IVec2::new(i % GRID_WIDTH, i / GRID_WIDTH), tile);
            }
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
) {
    for (_, mut pos, ..) in &mut players {
        pos.prev = pos.cur;
    }
    for (_, mut b) in &mut bombs {
        b.prev = b.pos;
    }
    let Some(snap) = state.next_snapshot() else {
        return;
    };
    for np in &snap.players {
        let pos = vec(np.pos);
        let diseases = Diseases::from_mask(np.diseases);
        match players
            .iter_mut()
            .find(|(p, ..)| p.id == usize::from(np.id))
        {
            Some((mut p, mut sim, dead, e)) => {
                sim.cur = pos;
                p.facing = np.facing;
                p.diseases = diseases;
                // Death is sticky: a late snapshot can't revive anyone.
                if !np.alive && !dead {
                    commands.entity(e).insert(Dead);
                }
            }
            None => {
                let mut player = Player::new(np.id.into());
                player.facing = np.facing;
                player.diseases = diseases;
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

fn exit_on_disconnect(client: Res<RenetClient>, mut exit: MessageWriter<AppExit>) {
    if let Some(reason) = client.disconnect_reason() {
        error!("Disconnected from server: {reason}");
        exit.write(AppExit::from_code(1));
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
            players,
            bombs: Vec::new(),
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
        let airborne = crate::gameplay::bomb::launch(IVec2::new(3, 4), Dir::Left, THROW_TILES);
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
        world
    }

    fn net_player(id: u8, x: f32, alive: bool) -> NetPlayer {
        NetPlayer {
            id,
            pos: [x, 0.0],
            facing: Dir::Right,
            alive,
            diseases: 0,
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
