//! Authoritative server: runs the 60 Hz simulation, maps client inputs onto players and
//! replicates the lobby and the world (unreliable snapshots + reliable discrete events).

use std::collections::HashSet;
use std::net::{SocketAddr, UdpSocket};
use std::time::SystemTime;

use bevy::prelude::*;
use bevy_renet::netcode::{
    NetcodeErrorEvent, NetcodeServerPlugin, NetcodeServerTransport, ServerAuthentication,
    ServerConfig,
};
use bevy_renet::renet::{ConnectionConfig, DefaultChannel, ServerEvent};
use bevy_renet::{RenetServer, RenetServerEvent, RenetServerPlugin};

use crate::gameplay::animal::Animal;
use crate::gameplay::audio::SfxQueue;
use crate::gameplay::bomb::{Bomb, BombMotion, Flame};
use crate::gameplay::bots::Bot;
use crate::gameplay::grid::Arena;
use crate::gameplay::items::Item;
use crate::gameplay::lobby::{LobbyState, MySlot};
use crate::gameplay::player::{Dead, KEY_BINDINGS, Player, PlayerInput, Remote, SimPos};
use crate::gameplay::round::{RoundState, Scoreboard};
use crate::gameplay::scheme::SchemeData;
use crate::gameplay::sprites::SpriteAssets;
use crate::gameplay::{AppState, Role, Round, Seat, Seats, SimSet, spawn_seat};
use crate::shared::*;

use super::SessionLabel;

pub struct ServerPlugin;

impl Plugin for ServerPlugin {
    fn build(&self, app: &mut App) {
        let running = resource_exists::<RenetServer>;
        app.add_plugins((RenetServerPlugin, NetcodeServerPlugin))
            .init_resource::<Replication>()
            .add_observer(on_server_event)
            .add_observer(|e: On<NetcodeErrorEvent>| error!("netcode: {}", *e))
            .add_systems(
                Update,
                (receive_messages, welcome_joiners, send_lobby)
                    .chain()
                    .run_if(running),
            )
            .add_systems(
                FixedUpdate,
                (
                    receive_inputs.before(SimSet).run_if(running),
                    broadcast
                        .after(SimSet)
                        .run_if(running)
                        .run_if(in_state(AppState::Match)),
                ),
            );
    }
}

/// Host a lobby on `port`; the host plays slot 0.
pub fn start(commands: &mut Commands, port: u16) -> Result<(), String> {
    let socket = UdpSocket::bind(SocketAddr::from(([0, 0, 0, 0], port)))
        .map_err(|e| format!("Can't host on UDP port {port}: {e}"))?;
    let config = ServerConfig {
        current_time: SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap(),
        max_clients: MAX_PLAYERS,
        protocol_id: PROTOCOL_ID,
        public_addresses: vec![SocketAddr::from(([127, 0, 0, 1], port))],
        authentication: ServerAuthentication::Unsecure,
    };
    let transport = NetcodeServerTransport::new(config, socket)
        .map_err(|e| format!("Can't start server: {e}"))?;
    info!("Server listening on UDP port {port}");
    commands.insert_resource(RenetServer::new(ConnectionConfig::default()));
    commands.insert_resource(transport);
    commands.insert_resource(Replication::default());
    commands.insert_resource(Role::Host);
    commands.insert_resource(Seats(vec![Seat::Human(KEY_BINDINGS[0])]));
    commands.insert_resource(MySlot(Some(0)));
    commands.insert_resource(SessionLabel(format!("host :{port}")));
    commands.set_state(AppState::Lobby);
    Ok(())
}

/// Leaving the session: tell every client and close the socket.
pub fn stop(
    mut commands: Commands,
    server: Option<ResMut<RenetServer>>,
    transport: Option<ResMut<NetcodeServerTransport>>,
) {
    if let (Some(mut server), Some(mut transport)) = (server, transport) {
        info!("Closing server");
        transport.disconnect_all(&mut server);
        commands.remove_resource::<RenetServer>();
        commands.remove_resource::<NetcodeServerTransport>();
    }
}

/// Give a connecting client the first bot slot, or a new slot if all are taken by clients.
pub fn claim_seat(seats: &mut Vec<Seat>, client_id: u64) -> Option<usize> {
    let slot = match seats.iter().position(|s| *s == Seat::Bot) {
        Some(slot) => slot,
        None if seats.len() < MAX_PLAYERS => {
            seats.push(Seat::Bot);
            seats.len() - 1
        }
        None => return None,
    };
    seats[slot] = Seat::Remote(client_id);
    Some(slot)
}

/// A disconnecting client's slot goes back to a bot.
pub fn release_seat(seats: &mut [Seat], client_id: u64) -> Option<usize> {
    let slot = seats.iter().position(|s| *s == Seat::Remote(client_id))?;
    seats[slot] = Seat::Bot;
    Some(slot)
}

fn on_server_event(
    event: On<RenetServerEvent>,
    mut commands: Commands,
    mut server: ResMut<RenetServer>,
    mut seats: ResMut<Seats>,
    mut replication: ResMut<Replication>,
    mut lobby: ResMut<LobbyState>,
    state: Res<State<AppState>>,
    scheme: Res<SchemeData>,
    sprites: Res<SpriteAssets>,
    players: Query<(Entity, &Player)>,
) {
    let entity_of = |slot: usize| players.iter().find(|(_, p)| p.id == slot).map(|(e, _)| e);
    match **event {
        ServerEvent::ClientConnected { client_id } => {
            let Some(slot) = claim_seat(&mut seats.0, client_id) else {
                warn!("Client {client_id} rejected: all {MAX_PLAYERS} slots taken");
                server.disconnect(client_id);
                return;
            };
            info!("Client {client_id} connected as player {}", slot + 1);
            match entity_of(slot) {
                // In the lobby there's nothing to take over yet.
                _ if *state.get() != AppState::Match => {}
                Some(e) => {
                    commands
                        .entity(e)
                        .remove::<Bot>()
                        .insert((Remote::new(client_id), PlayerInput::default()));
                }
                None => spawn_seat(
                    &mut commands,
                    &sprites,
                    &scheme,
                    slot,
                    Seat::Remote(client_id),
                ),
            }
            replication.joining.push((client_id, slot as u8));
        }
        ServerEvent::ClientDisconnected {
            client_id,
            ref reason,
        } => {
            info!("Client {client_id} disconnected: {reason}");
            lobby.ready.remove(&client_id);
            if let Some(e) = release_seat(&mut seats.0, client_id).and_then(entity_of) {
                commands
                    .entity(e)
                    .remove::<Remote>()
                    .insert((Bot::default(), PlayerInput::default()));
            }
        }
    }
}

/// Lobby actions from clients (reliable channel).
fn receive_messages(
    mut server: ResMut<RenetServer>,
    seats: Res<Seats>,
    state: Res<State<AppState>>,
    mut lobby: ResMut<LobbyState>,
) {
    for client_id in server.clients_id() {
        while let Some(bytes) = server.receive_message(client_id, DefaultChannel::ReliableOrdered) {
            match decode::<ClientMessage>(&bytes) {
                Some(ClientMessage::Ready(ready)) => {
                    let seated = seats.0.contains(&Seat::Remote(client_id));
                    if *state.get() != AppState::Lobby || !seated {
                        continue;
                    }
                    if ready {
                        lobby.ready.insert(client_id);
                    } else {
                        lobby.ready.remove(&client_id);
                    }
                }
                None => warn!("Bad message from client {client_id}"),
            }
        }
    }
}

/// Newly connected clients get their slot, then the lobby, or the running match.
fn welcome_joiners(
    mut server: ResMut<RenetServer>,
    mut rep: ResMut<Replication>,
    state: Res<State<AppState>>,
    info: Res<LobbyInfo>,
    score: Res<Scoreboard>,
    round: Res<Round>,
    arena: Res<Arena>,
    scheme: Res<SchemeData>,
    players: Query<&Player>,
    bombs: Query<(Entity, &Bomb)>,
    items: Query<(Entity, &Item)>,
) {
    for (client_id, slot) in std::mem::take(&mut rep.joining) {
        let mut msgs = vec![
            ServerMessage::Welcome { slot },
            ServerMessage::Lobby(info.clone()),
        ];
        if *state.get() == AppState::Match {
            msgs.push(round_start(
                round.0,
                &scheme.theme,
                &arena,
                &players,
                &bombs,
                &items,
            ));
            msgs.push(ServerMessage::Score(score.clone()));
        }
        for msg in msgs {
            server.send_message(client_id, DefaultChannel::ReliableOrdered, encode(&msg));
        }
    }
}

fn send_lobby(mut server: ResMut<RenetServer>, state: Res<State<AppState>>, info: Res<LobbyInfo>) {
    if *state.get() == AppState::Lobby && info.is_changed() {
        server.broadcast_message(
            DefaultChannel::ReliableOrdered,
            encode(&ServerMessage::Lobby(info.clone())),
        );
    }
}

fn receive_inputs(
    mut server: ResMut<RenetServer>,
    mut players: Query<(&mut Remote, &mut PlayerInput)>,
) {
    for client_id in server.clients_id() {
        while let Some(bytes) = server.receive_message(client_id, DefaultChannel::Unreliable) {
            let Some(msg) = decode::<ClientInput>(&bytes) else {
                warn!("Bad input packet from client {client_id}");
                continue;
            };
            if let Some((mut remote, mut input)) =
                players.iter_mut().find(|(r, _)| r.client_id == client_id)
            {
                remote.apply(&msg, &mut input);
            }
        }
    }
}

/// What clients have been told about, so each tick only the differences are sent.
#[derive(Resource)]
pub struct Replication {
    tick: u32,
    tiles: [[Tile; GRID_WIDTH as usize]; GRID_HEIGHT as usize],
    bombs: HashSet<u64>,
    items: HashSet<u64>,
    /// Clients that connected since the last frame and still need `Welcome` + full state.
    joining: Vec<(u64, u8)>,
}

impl Default for Replication {
    fn default() -> Self {
        Self {
            tick: 0,
            tiles: Arena::default().tiles,
            bombs: HashSet::new(),
            items: HashSet::new(),
            joining: Vec::new(),
        }
    }
}

pub fn to_net_motion(motion: BombMotion) -> NetMotion {
    match motion {
        BombMotion::Stationary => NetMotion::Stationary,
        BombMotion::Sliding { dir, .. } => NetMotion::Sliding { dir },
        BombMotion::Airborne {
            to,
            dir,
            seg,
            left,
            done,
            total,
        } => NetMotion::Airborne {
            to: to_net_cell(to),
            dir,
            seg,
            left: left as u8,
            done: done as u8,
            total: total as u8,
        },
        BombMotion::Carried { .. } => NetMotion::Carried,
    }
}

fn net_pos(p: Vec2) -> NetPos {
    [p.x, p.y]
}

fn bomb_spawn(players: &Query<&Player>, e: Entity, b: &Bomb) -> BombSpawn {
    BombSpawn {
        id: e.to_bits(),
        owner: players.get(b.owner).map_or(u8::MAX, |p| p.id as u8),
        range: b.range as u8,
        pos: net_pos(b.pos),
    }
}

fn net_item(e: Entity, i: &Item) -> NetItem {
    NetItem {
        id: e.to_bits(),
        cell: to_net_cell(i.cell),
        kind: i.kind.id() as u8,
    }
}

/// Full world state: sent on every round start and to late joiners.
fn round_start(
    round: u32,
    theme: &str,
    arena: &Arena,
    players: &Query<&Player>,
    bombs: &Query<(Entity, &Bomb)>,
    items: &Query<(Entity, &Item)>,
) -> ServerMessage {
    ServerMessage::RoundStart {
        round,
        theme: theme.to_string(),
        tiles: arena.tiles.iter().flatten().copied().collect(),
        items: items.iter().map(|(e, i)| net_item(e, i)).collect(),
        bombs: bombs
            .iter()
            .map(|(e, b)| bomb_spawn(players, e, b))
            .collect(),
    }
}

/// Tile changes as events: a soft block burnt away, or a Sudden Death pillar dropped.
pub fn tile_events(before: &Arena, after: &Arena) -> Vec<ServerMessage> {
    let mut events = Vec::new();
    for y in 0..GRID_HEIGHT {
        for x in 0..GRID_WIDTH {
            let cell = IVec2::new(x, y);
            let (old, new) = (before.get(cell), after.get(cell));
            if new == Tile::HardBlock && old != Tile::HardBlock {
                events.push(ServerMessage::WallDropped(to_net_cell(cell)));
            } else if old.is_soft() && !new.is_soft() {
                events.push(ServerMessage::BlockDestroyed(to_net_cell(cell)));
            }
        }
    }
    events
}

fn broadcast(
    mut server: ResMut<RenetServer>,
    mut rep: ResMut<Replication>,
    round: Res<Round>,
    arena: Res<Arena>,
    scheme: Res<SchemeData>,
    score: Res<Scoreboard>,
    round_state: Res<RoundState>,
    mut sfx: ResMut<SfxQueue>,
    player_ids: Query<&Player>,
    players: Query<(&Player, &SimPos, Has<Dead>)>,
    new_dead: Query<&Player, Added<Dead>>,
    bombs: Query<(Entity, &Bomb)>,
    items: Query<(Entity, &Item)>,
    new_flames: Query<&Flame, Added<Flame>>,
    animals: Query<&Animal>,
) {
    let mut events = Vec::new();

    if round.is_changed() {
        events.push(round_start(
            round.0,
            &scheme.theme,
            &arena,
            &player_ids,
            &bombs,
            &items,
        ));
    } else {
        for (e, b) in &bombs {
            if !rep.bombs.contains(&e.to_bits()) {
                events.push(ServerMessage::BombPlaced(bomb_spawn(&player_ids, e, b)));
            }
        }
        let flames: Vec<_> = new_flames
            .iter()
            .map(|f| (to_net_cell(f.cell), f.part))
            .collect();
        if !flames.is_empty() {
            events.push(ServerMessage::Explosion(flames));
        }
        let live: HashSet<u64> = bombs.iter().map(|(e, _)| e.to_bits()).collect();
        events.extend(
            rep.bombs
                .difference(&live)
                .map(|&id| ServerMessage::BombRemoved(id)),
        );
        let before = Arena {
            tiles: rep.tiles,
            ..default()
        };
        events.extend(tile_events(&before, &arena));
        let live: HashSet<u64> = items.iter().map(|(e, _)| e.to_bits()).collect();
        for (e, i) in &items {
            if !rep.items.contains(&e.to_bits()) {
                events.push(ServerMessage::ItemSpawned(net_item(e, i)));
            }
        }
        events.extend(
            rep.items
                .difference(&live)
                .map(|&id| ServerMessage::ItemRemoved(id)),
        );
        events.extend(
            new_dead
                .iter()
                .map(|p| ServerMessage::PlayerDied(p.id as u8)),
        );
    }
    if score.is_changed() {
        events.push(ServerMessage::Score(score.clone()));
    }
    if !sfx.send.is_empty() {
        events.push(ServerMessage::Sfx(std::mem::take(&mut sfx.send)));
    }
    rep.tiles = arena.tiles;
    rep.bombs = bombs.iter().map(|(e, _)| e.to_bits()).collect();
    rep.items = items.iter().map(|(e, _)| e.to_bits()).collect();

    for msg in &events {
        server.broadcast_message(DefaultChannel::ReliableOrdered, encode(msg));
    }

    rep.tick += 1;
    let snapshot = ServerMessage::Snapshot(Snapshot {
        round: round.0,
        tick: rep.tick,
        time_left: round_state.time_left,
        players: players
            .iter()
            .map(|(p, pos, dead)| NetPlayer {
                id: p.id as u8,
                pos: net_pos(pos.cur),
                facing: p.facing,
                alive: !dead,
                diseases: p.diseases.mask(),
                stunned: p.stunned(),
            })
            .collect(),
        bombs: bombs
            .iter()
            .map(|(e, b)| NetBomb {
                id: e.to_bits(),
                pos: net_pos(b.pos),
                fuse: b.fuse,
                age: b.age,
                motion: to_net_motion(b.motion),
            })
            .collect(),
        animals: animals
            .iter()
            .map(|a| NetAnimal {
                id: a.id,
                species: a.species,
                pos: net_pos(a.pos),
                facing: a.facing,
                alive: a.alive,
                attacking: a.attack > 0.0,
                lift: a.lift,
            })
            .collect(),
    });
    server.broadcast_message(DefaultChannel::Unreliable, encode(&snapshot));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seats_fill_bot_slots_then_grow_to_ten() {
        let mut seats = vec![Seat::Bot; 4];
        assert_eq!(claim_seat(&mut seats, 100), Some(0));
        assert_eq!(claim_seat(&mut seats, 101), Some(1));
        assert_eq!(seats[1], Seat::Remote(101));
        // Leaving frees the slot for a bot and the next joiner.
        assert_eq!(release_seat(&mut seats, 100), Some(0));
        assert_eq!(release_seat(&mut seats, 100), None);
        assert_eq!(seats[0], Seat::Bot);
        assert_eq!(claim_seat(&mut seats, 102), Some(0));
        for id in 103..111 {
            assert!(claim_seat(&mut seats, id).is_some());
        }
        assert_eq!(seats.len(), MAX_PLAYERS);
        assert!(seats.iter().all(|s| matches!(s, Seat::Remote(_))));
        assert_eq!(claim_seat(&mut seats, 999), None);
    }

    #[test]
    fn tile_events_distinguish_wall_drops_from_destroyed_blocks() {
        let mut before = Arena::default();
        before.set(IVec2::new(1, 1), Tile::SoftBlock);
        before.set(IVec2::new(3, 1), Tile::SoftBlock);
        before.set(IVec2::new(5, 1), Tile::HardBlock);
        let mut after = before.clone();
        after.set(IVec2::new(1, 1), Tile::Floor); // blown up
        after.set(IVec2::new(3, 1), Tile::HardBlock); // crushed by a falling wall
        after.set(IVec2::new(2, 1), Tile::HardBlock); // wall drops on floor
        let events = tile_events(&before, &after);
        assert_eq!(events.len(), 3);
        assert!(
            matches!(events[0], ServerMessage::BlockDestroyed(c) if c == to_net_cell(IVec2::new(1, 1)))
        );
        assert!(
            matches!(events[1], ServerMessage::WallDropped(c) if c == to_net_cell(IVec2::new(2, 1)))
        );
        assert!(
            matches!(events[2], ServerMessage::WallDropped(c) if c == to_net_cell(IVec2::new(3, 1)))
        );
        assert!(tile_events(&after, &after).is_empty());
    }
}
