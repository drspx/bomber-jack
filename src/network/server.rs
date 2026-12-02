//! Authoritative server: runs the 60 Hz simulation, maps client inputs onto players and
//! replicates the world (unreliable snapshots + reliable discrete events).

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

use crate::gameplay::bomb::{Bomb, BombMotion, Flame};
use crate::gameplay::bots::Bot;
use crate::gameplay::grid::Arena;
use crate::gameplay::items::Item;
use crate::gameplay::player::{Dead, Player, PlayerInput, Remote, SimPos};
use crate::gameplay::scheme::SchemeData;
use crate::gameplay::sprites::SpriteAssets;
use crate::gameplay::{Round, Seat, Seats, SimSet, restart_round, spawn_seat};
use crate::shared::*;

/// Server starts with this many bot-filled slots; clients take them over (and add more, up to 10).
const MIN_SEATS: usize = 4;
/// Pause after the round is decided before the next one starts.
const RESTART_DELAY_SECS: f32 = 3.0;

pub fn build(app: &mut App, port: u16) {
    let socket = UdpSocket::bind(SocketAddr::from(([0, 0, 0, 0], port)))
        .unwrap_or_else(|e| panic!("can't bind UDP port {port}: {e}"));
    let config = ServerConfig {
        current_time: SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap(),
        max_clients: MAX_PLAYERS,
        protocol_id: PROTOCOL_ID,
        public_addresses: vec![SocketAddr::from(([127, 0, 0, 1], port))],
        authentication: ServerAuthentication::Unsecure,
    };
    let transport = NetcodeServerTransport::new(config, socket).expect("netcode server transport");
    info!("Server listening on UDP port {port}");

    app.add_plugins((RenetServerPlugin, NetcodeServerPlugin))
        .insert_resource(RenetServer::new(ConnectionConfig::default()))
        .insert_resource(transport)
        .insert_resource(Seats(vec![Seat::Bot; MIN_SEATS]))
        .init_resource::<Replication>()
        .add_observer(on_server_event)
        .add_observer(|e: On<NetcodeErrorEvent>| error!("netcode: {}", *e))
        .add_systems(Update, auto_restart)
        .add_systems(
            FixedUpdate,
            (receive_inputs.before(SimSet), broadcast.after(SimSet)),
        );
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
            if let Some(e) = release_seat(&mut seats.0, client_id).and_then(entity_of) {
                commands
                    .entity(e)
                    .remove::<Remote>()
                    .insert((Bot::default(), PlayerInput::default()));
            }
        }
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
    /// Clients that connected since the last broadcast and still need `Welcome` + full state.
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

fn broadcast(
    mut server: ResMut<RenetServer>,
    mut rep: ResMut<Replication>,
    round: Res<Round>,
    arena: Res<Arena>,
    players: Query<(&Player, &SimPos, Has<Dead>)>,
    new_dead: Query<&Player, Added<Dead>>,
    bombs: Query<(Entity, &Bomb)>,
    items: Query<(Entity, &Item)>,
    new_flames: Query<&Flame, Added<Flame>>,
) {
    let owner_id = |b: &Bomb| players.get(b.owner).map_or(u8::MAX, |(p, ..)| p.id as u8);
    let bomb_spawn = |e: Entity, b: &Bomb| BombSpawn {
        id: e.to_bits(),
        owner: owner_id(b),
        range: b.range as u8,
        pos: net_pos(b.pos),
    };
    let net_item = |e: Entity, i: &Item| NetItem {
        id: e.to_bits(),
        cell: to_net_cell(i.cell),
        kind: i.kind.id() as u8,
    };
    let full_state = || ServerMessage::RoundStart {
        round: round.0,
        tiles: arena.tiles.iter().flatten().copied().collect(),
        items: items.iter().map(|(e, i)| net_item(e, i)).collect(),
        bombs: bombs.iter().map(|(e, b)| bomb_spawn(e, b)).collect(),
    };
    let mut events = Vec::new();

    if round.is_changed() {
        events.push(full_state());
    } else {
        for (e, b) in &bombs {
            if !rep.bombs.contains(&e.to_bits()) {
                events.push(ServerMessage::BombPlaced(bomb_spawn(e, b)));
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
        for y in 0..GRID_HEIGHT {
            for x in 0..GRID_WIDTH {
                let cell = IVec2::new(x, y);
                if rep.tiles[y as usize][x as usize] == Tile::SoftBlock
                    && arena.get(cell) != Tile::SoftBlock
                {
                    events.push(ServerMessage::BlockDestroyed(to_net_cell(cell)));
                }
            }
        }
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
    rep.tiles = arena.tiles;
    rep.bombs = bombs.iter().map(|(e, _)| e.to_bits()).collect();
    rep.items = items.iter().map(|(e, _)| e.to_bits()).collect();

    for msg in &events {
        server.broadcast_message(DefaultChannel::ReliableOrdered, encode(msg));
    }
    // Late joiners may also have got this tick's deltas above; `RoundStart` resets them anyway.
    for (client_id, slot) in std::mem::take(&mut rep.joining) {
        for msg in [ServerMessage::Welcome { slot }, full_state()] {
            server.send_message(client_id, DefaultChannel::ReliableOrdered, encode(&msg));
        }
    }

    rep.tick += 1;
    let snapshot = ServerMessage::Snapshot(Snapshot {
        round: round.0,
        tick: rep.tick,
        players: players
            .iter()
            .map(|(p, pos, dead)| NetPlayer {
                id: p.id as u8,
                pos: net_pos(pos.cur),
                facing: p.facing,
                alive: !dead,
                diseases: p.diseases.mask(),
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
    });
    server.broadcast_message(DefaultChannel::Unreliable, encode(&snapshot));
}

/// shortcut: bare auto-restart once at most one player is left; Phase 5 adds the real round loop.
fn auto_restart(
    mut commands: Commands,
    time: Res<Time>,
    players: Query<Has<Dead>, With<Player>>,
    mut decided_for: Local<f32>,
) {
    let alive = players.iter().filter(|dead| !dead).count();
    if players.iter().len() < 2 || alive > 1 {
        *decided_for = 0.0;
        return;
    }
    *decided_for += time.delta_secs();
    if *decided_for >= RESTART_DELAY_SECS {
        *decided_for = 0.0;
        commands.run_system_cached(restart_round);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seats_fill_bot_slots_then_grow_to_ten() {
        let mut seats = vec![Seat::Bot; MIN_SEATS];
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
}
