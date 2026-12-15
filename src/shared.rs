//! Grid constants, tile enums, coordinate helpers and the network protocol.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub const TILE_SIZE: f32 = 64.0;

pub const FIXED_HZ: f64 = 60.0;

pub const PLAYER_HITBOX: f32 = 44.0;
pub const PLAYER_HALF: f32 = PLAYER_HITBOX / 2.0;
/// Max perpendicular offset from a lane center that still gets nudged into the lane.
pub const CORNER_NUDGE_MAX: f32 = 28.0;

pub const BASE_SPEED_TILES: f32 = 4.5;
pub const MAX_SPEED_TILES: f32 = 9.0;

pub const BASE_MAX_BOMBS: u32 = 1;
pub const BASE_FLAME_RANGE: u32 = 2;
pub const MAX_BOMBS_CAP: u32 = 10;
pub const MAX_FLAME_CAP: u32 = 10;

pub const BOMB_FUSE_SECS: f32 = 2.0;
pub const FLAME_DURATION_SECS: f32 = 0.45;
pub const CHAIN_REACTION_DELAY_SECS: f32 = 0.05;
/// Flame range of an explosive block when it's blown up.
pub const EXPLOSIVE_BLOCK_RANGE: u32 = 2;

pub const MAX_PLAYERS: usize = 10;

pub const ITEM_DROP_CHANCE: f64 = 0.35;
/// Share of item drops that are the golden Jackpot (about one every 4 rounds on Classic).
pub const JACKPOT_CHANCE: f64 = 0.01;
/// Random good power-ups a Jackpot grants.
pub const JACKPOT_POWERUPS: usize = 10;
/// Fresh items survive the explosion that uncovered them.
pub const ITEM_GRACE_SECS: f32 = FLAME_DURATION_SECS;
pub const SKATE_STEP_TILES: f32 = 0.75;

pub const KICK_SPEED_TILES: f32 = 8.0;
pub const PUNCH_TILES: u32 = 3;
pub const THROW_TILES: u32 = 4;
/// Flight speed of punched/thrown bombs.
pub const AIR_SPEED_TILES: f32 = 12.0;

pub const DISEASE_SECS: f32 = 12.0;
pub const HYPER_SPEED_TILES: f32 = 11.0;
pub const SLOTH_SPEED_TILES: f32 = 2.0;
pub const SHORT_FUSE_SECS: f32 = 1.0;

/// Dog hazard (maps with `-D` spawns).
pub const DOG_SPEED_TILES: f32 = 3.0;
/// Dogs chase players within this many tiles (Manhattan); otherwise they wander.
pub const DOG_SCENT_TILES: i32 = 5;
pub const DOG_BITE_REACH: f32 = 36.0;
pub const DOG_BITE_COOLDOWN_SECS: f32 = 3.0;
pub const DOG_BITE_POSE_SECS: f32 = 0.4;
pub const BITE_STUN_SECS: f32 = 2.0;
/// After a stun wears off the player can't be bitten again for this long.
pub const STUN_GRACE_SECS: f32 = 1.0;

/// Lion hazard (maps with `-L` spawns): kills instead of stunning.
pub const LION_SPEED_TILES: f32 = 3.25;
pub const LION_SCENT_TILES: i32 = 6;
pub const LION_POUNCE_REACH: f32 = 36.0;
/// The lion stands still eating for this long after a kill...
pub const LION_EAT_SECS: f32 = 1.5;
/// ...and can't pounce again until this much time has passed since the kill.
pub const LION_COOLDOWN_SECS: f32 = 4.0;

/// Gorilla hazard (maps with `-G` spawns): climbs onto soft blocks, punches to stun.
pub const GORILLA_SPEED_TILES: f32 = 2.5;
pub const GORILLA_SCENT_TILES: i32 = 5;
/// Long arms: reaches a player hugging the block it stands on.
pub const GORILLA_PUNCH_REACH: f32 = 56.0;
pub const GORILLA_COOLDOWN_SECS: f32 = 3.0;
pub const GORILLA_PUNCH_POSE_SECS: f32 = 0.5;
/// Render height of a gorilla standing on a block (the block's front face), and the extra
/// arc height when it jumps on or off one.
pub const GORILLA_BLOCK_LIFT: f32 = 14.0;
pub const GORILLA_JUMP_ARC: f32 = 22.0;

/// Ghost hazard (maps with `h` spawns): a Pac-Man style ghost that kills and gobbles its prey.
pub const GHOST_SPEED_TILES: f32 = 3.0;
pub const GHOST_SCENT_TILES: i32 = 7;
pub const GHOST_GOBBLE_REACH: f32 = 36.0;
pub const GHOST_GOBBLE_SECS: f32 = 1.2;
pub const GHOST_COOLDOWN_SECS: f32 = 3.5;

/// Map animals (`-D` dogs, `-L` lions, `-G` gorillas, `h` ghosts).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Species {
    Dog,
    Lion,
    Gorilla,
    Ghost,
}

impl Species {
    pub fn speed_tiles(self) -> f32 {
        match self {
            Species::Dog => DOG_SPEED_TILES,
            Species::Lion => LION_SPEED_TILES,
            Species::Gorilla => GORILLA_SPEED_TILES,
            Species::Ghost => GHOST_SPEED_TILES,
        }
    }

    /// Chase radius in tiles (Manhattan).
    pub fn scent_tiles(self) -> i32 {
        match self {
            Species::Dog => DOG_SCENT_TILES,
            Species::Lion => LION_SCENT_TILES,
            Species::Gorilla => GORILLA_SCENT_TILES,
            Species::Ghost => GHOST_SCENT_TILES,
        }
    }

    /// Max distance (px, centre to centre) at which it attacks a player.
    pub fn reach(self) -> f32 {
        match self {
            Species::Dog => DOG_BITE_REACH,
            Species::Lion => LION_POUNCE_REACH,
            Species::Gorilla => GORILLA_PUNCH_REACH,
            Species::Ghost => GHOST_GOBBLE_REACH,
        }
    }

    pub fn cooldown_secs(self) -> f32 {
        match self {
            Species::Dog => DOG_BITE_COOLDOWN_SECS,
            Species::Lion => LION_COOLDOWN_SECS,
            Species::Gorilla => GORILLA_COOLDOWN_SECS,
            Species::Ghost => GHOST_COOLDOWN_SECS,
        }
    }

    /// How long it stands still in its attack pose (bite / eat / punch).
    pub fn attack_pose_secs(self) -> f32 {
        match self {
            Species::Dog => DOG_BITE_POSE_SECS,
            Species::Lion => LION_EAT_SECS,
            Species::Gorilla => GORILLA_PUNCH_POSE_SECS,
            Species::Ghost => GHOST_GOBBLE_SECS,
        }
    }

    /// Lions and ghosts kill; dogs and gorillas stun.
    pub fn kills(self) -> bool {
        matches!(self, Species::Lion | Species::Ghost)
    }

    /// Gorillas walk on top of soft blocks.
    pub fn climbs(self) -> bool {
        self == Species::Gorilla
    }

    pub fn attack_sfx(self) -> Sfx {
        match self {
            Species::Dog => Sfx::Bite,
            Species::Lion | Species::Ghost => Sfx::Roar,
            Species::Gorilla => Sfx::Pound,
        }
    }

    pub fn death_sfx(self) -> Sfx {
        match self {
            Species::Dog => Sfx::Yelp,
            Species::Lion | Species::Gorilla | Species::Ghost => Sfx::Groan,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Tile {
    #[default]
    Floor,
    HardBlock,
    SoftBlock,
    /// Soft block that explodes when a flame destroys it.
    ExplosiveBlock,
}

impl Tile {
    /// Destructible by flames (plain or explosive soft block).
    pub fn is_soft(self) -> bool {
        matches!(self, Tile::SoftBlock | Tile::ExplosiveBlock)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

    /// Grid delta; grid `y` grows downward (row 0 is the top wall).
    pub fn grid_delta(self) -> IVec2 {
        match self {
            Dir::Up => IVec2::new(0, -1),
            Dir::Down => IVec2::new(0, 1),
            Dir::Left => IVec2::new(-1, 0),
            Dir::Right => IVec2::new(1, 0),
        }
    }

    /// World-space unit vector; world `y` grows upward.
    pub fn world_vec(self) -> Vec2 {
        let d = self.grid_delta();
        Vec2::new(d.x as f32, -d.y as f32)
    }

    pub fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }

    pub fn is_horizontal(self) -> bool {
        matches!(self, Dir::Left | Dir::Right)
    }
}

/// Wrap a cell into the playable interior of a `size` arena (thrown bombs fly off one edge and in
/// at the other).
pub fn wrap_interior(cell: IVec2, size: IVec2) -> IVec2 {
    (cell - 1).rem_euclid(size - 2) + 1
}

/// World-space center of a grid cell. Cell `(0, 0)` is at the origin; rows grow downward.
pub fn cell_to_world(cell: IVec2) -> Vec2 {
    Vec2::new(cell.x as f32, -cell.y as f32) * TILE_SIZE
}

/// Grid cell containing a world-space point.
pub fn world_to_cell(pos: Vec2) -> IVec2 {
    IVec2::new(
        (pos.x / TILE_SIZE).round() as i32,
        (-pos.y / TILE_SIZE).round() as i32,
    )
}

// ---------------------------------------------------------------------------------------------
// Network protocol (postcard over renet). Snapshots go on `DefaultChannel::Unreliable`, every
// other `ServerMessage` on `DefaultChannel::ReliableOrdered`.
// ---------------------------------------------------------------------------------------------

pub const PROTOCOL_ID: u64 = 0xA70B_0009;
pub const DEFAULT_PORT: u16 = 5000;

pub type NetCell = [i8; 2];
pub type NetPos = [f32; 2];

pub fn to_net_cell(cell: IVec2) -> NetCell {
    [cell.x as i8, cell.y as i8]
}

pub fn from_net_cell(cell: NetCell) -> IVec2 {
    IVec2::new(cell[0].into(), cell[1].into())
}

/// Client -> server, sent every fixed tick on the unreliable channel. Buttons are press counters,
/// so a lost packet delays a press instead of dropping it.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct ClientInput {
    pub dir: Option<Dir>,
    pub bomb_presses: u8,
    pub action_presses: u8,
}

/// `BombMotion` without entity references.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum NetMotion {
    Stationary,
    Sliding {
        dir: Dir,
    },
    Airborne {
        to: NetCell,
        dir: Dir,
        seg: f32,
        left: u8,
        done: u8,
        total: u8,
    },
    Carried,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct NetPlayer {
    pub id: u8,
    pub pos: NetPos,
    pub facing: Dir,
    pub alive: bool,
    /// `Diseases` bit mask (drives the green flash).
    pub diseases: u8,
    /// Bitten or punched and can't move (drives the wobble).
    pub stunned: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct NetAnimal {
    pub id: u8,
    pub species: Species,
    pub pos: NetPos,
    pub facing: Dir,
    pub alive: bool,
    /// In its bite / eat / punch pose.
    pub attacking: bool,
    /// Render height above the floor (gorilla on a block or mid-jump).
    pub lift: f32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct NetBomb {
    pub id: u64,
    pub pos: NetPos,
    pub fuse: f32,
    pub age: f32,
    pub motion: NetMotion,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct BombSpawn {
    pub id: u64,
    pub owner: u8,
    pub range: u8,
    pub pos: NetPos,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct NetItem {
    pub id: u64,
    pub cell: NetCell,
    pub kind: u8,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub round: u32,
    pub tick: u32,
    /// Round clock in seconds.
    pub time_left: f32,
    /// Seconds until the round goes live; 0 once it is live.
    pub countdown: f32,
    pub players: Vec<NetPlayer>,
    pub bombs: Vec<NetBomb>,
    pub animals: Vec<NetAnimal>,
}

/// Client -> server lobby actions, on `DefaultChannel::ReliableOrdered`.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum ClientMessage {
    Ready(bool),
}

/// Who sits in a lobby slot.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeatKind {
    /// The hosting (or local) player, always slot 0.
    Host,
    /// Second shared-keyboard player (local games).
    Keyboard,
    Remote,
    Bot,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct RosterEntry {
    pub slot: u8,
    pub kind: SeatKind,
    pub ready: bool,
}

pub const ROUND_SECS_CHOICES: [u16; 6] = [60, 90, 120, 180, 240, 300];
pub const WINS_CHOICES: [u8; 4] = [1, 2, 3, 5];

/// Host-editable match rules.
#[derive(Resource, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MatchSettings {
    /// Map file name inside `assets/maps/`.
    pub map: String,
    pub round_secs: u16,
    pub sudden_death: bool,
    /// Round wins needed to take the match (best-of-`2n-1`).
    pub wins_needed: u8,
    /// Total seats; bots fill the ones humans don't take.
    pub seats: u8,
}

impl Default for MatchSettings {
    fn default() -> Self {
        Self {
            map: "classic.ron".into(),
            round_secs: 90,
            sudden_death: true,
            wins_needed: 3,
            seats: 4,
        }
    }
}

/// What every lobby screen shows (authoritative side builds it, clients mirror it).
#[derive(Resource, Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct LobbyInfo {
    pub roster: Vec<RosterEntry>,
    pub settings: MatchSettings,
    /// Whole seconds until the match starts, once everyone is ready.
    pub countdown: Option<u8>,
}

/// Sounds the simulation triggers that clients can't infer from other events.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    Kick,
    Punch,
    Throw,
    Grab,
    Pickup,
    Disease,
    WallDrop,
    HurryUp,
    Bite,
    Yelp,
    /// Lion kill.
    Roar,
    /// Gorilla punch.
    Pound,
    /// Lion or gorilla killed.
    Groan,
    /// Golden Jackpot picked up.
    Jackpot,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum ServerMessage {
    /// Sent once on connect: the player slot (`0..10`) this client controls.
    Welcome {
        slot: u8,
    },
    /// Full state: on every round start and to late joiners. `tiles` is row-major, `size` wide.
    RoundStart {
        round: u32,
        /// Arena tileset (`MapData::theme`).
        theme: String,
        size: NetCell,
        tiles: Vec<Tile>,
        items: Vec<NetItem>,
        bombs: Vec<BombSpawn>,
    },
    BombPlaced(BombSpawn),
    BombRemoved(u64),
    Explosion(Vec<(NetCell, crate::gameplay::grid::FlamePart)>),
    BlockDestroyed(NetCell),
    ItemSpawned(NetItem),
    ItemRemoved(u64),
    PlayerDied(u8),
    Snapshot(Snapshot),
    /// Lobby roster and settings; also tells an in-match client to return to the lobby.
    Lobby(LobbyInfo),
    /// Scores, plus the round result while the win/draw screen is up.
    Score(crate::gameplay::round::Scoreboard),
    /// Sudden Death turned this cell into a solid pillar.
    WallDropped(NetCell),
    Sfx(Vec<Sfx>),
}

pub fn encode<T: Serialize>(msg: &T) -> Vec<u8> {
    postcard::to_allocvec(msg).expect("protocol types always serialize")
}

pub fn decode<'a, T: Deserialize<'a>>(bytes: &'a [u8]) -> Option<T> {
    postcard::from_bytes(bytes).ok()
}

pub const PLAYER_COLORS: [Color; MAX_PLAYERS] = [
    Color::srgb(1.0, 1.0, 1.0),
    Color::srgb(0.15, 0.15, 0.15),
    Color::srgb(0.9, 0.15, 0.15),
    Color::srgb(0.2, 0.4, 1.0),
    Color::srgb(0.2, 0.85, 0.3),
    Color::srgb(1.0, 0.9, 0.2),
    Color::srgb(0.0, 0.85, 0.85),
    Color::srgb(0.85, 0.3, 0.85),
    Color::srgb(1.0, 0.55, 0.1),
    Color::srgb(0.55, 0.35, 0.95),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_world_roundtrip() {
        for y in 0..20 {
            for x in 0..30 {
                let c = IVec2::new(x, y);
                assert_eq!(world_to_cell(cell_to_world(c)), c);
            }
        }
        assert_eq!(cell_to_world(IVec2::new(2, 1)), Vec2::new(128.0, -64.0));
    }

    #[test]
    fn protocol_roundtrips_through_postcard() {
        use crate::gameplay::grid::FlamePart;
        let input = ClientInput {
            dir: Some(Dir::Left),
            bomb_presses: 255,
            action_presses: 3,
        };
        assert_eq!(decode::<ClientInput>(&encode(&input)), Some(input));
        for msg in [ClientMessage::Ready(true), ClientMessage::Ready(false)] {
            assert_eq!(decode::<ClientMessage>(&encode(&msg)), Some(msg));
        }

        let msgs = [
            ServerMessage::Welcome { slot: 9 },
            ServerMessage::RoundStart {
                round: 2,
                theme: "park".into(),
                size: [3, 1],
                tiles: vec![Tile::HardBlock, Tile::SoftBlock, Tile::Floor],
                items: vec![NetItem {
                    id: u64::MAX,
                    cell: [15, 11],
                    kind: 12,
                }],
                bombs: vec![BombSpawn {
                    id: 1,
                    owner: 3,
                    range: 10,
                    pos: [-1.5, 64.0],
                }],
            },
            ServerMessage::Explosion(vec![
                ([3, 3], FlamePart::Center),
                ([4, 3], FlamePart::Tip(Dir::Right)),
            ]),
            ServerMessage::Lobby(LobbyInfo {
                roster: vec![
                    RosterEntry {
                        slot: 0,
                        kind: SeatKind::Host,
                        ready: true,
                    },
                    RosterEntry {
                        slot: 9,
                        kind: SeatKind::Remote,
                        ready: false,
                    },
                ],
                settings: MatchSettings {
                    map: "arena two.ron".into(),
                    round_secs: 300,
                    sudden_death: false,
                    wins_needed: 5,
                    seats: 10,
                },
                countdown: Some(3),
            }),
            ServerMessage::Score(crate::gameplay::round::Scoreboard {
                wins: vec![0, 2, 1],
                wins_needed: 3,
                outcome: Some(crate::gameplay::round::RoundOutcome::Win(1)),
                champion: None,
            }),
            ServerMessage::Score(crate::gameplay::round::Scoreboard {
                outcome: Some(crate::gameplay::round::RoundOutcome::Draw),
                champion: Some(7),
                ..default()
            }),
            ServerMessage::WallDropped([15, 11]),
            ServerMessage::Sfx(vec![
                Sfx::Kick,
                Sfx::HurryUp,
                Sfx::WallDrop,
                Sfx::Bite,
                Sfx::Roar,
                Sfx::Jackpot,
            ]),
            ServerMessage::Snapshot(Snapshot {
                round: 1,
                tick: 99,
                time_left: 59.5,
                countdown: 2.5,
                players: vec![NetPlayer {
                    id: 0,
                    pos: [12.0, -7.5],
                    facing: Dir::Up,
                    alive: false,
                    diseases: 0b101,
                    stunned: true,
                }],
                animals: vec![NetAnimal {
                    id: 1,
                    species: Species::Gorilla,
                    pos: [64.0, -32.0],
                    facing: Dir::Left,
                    alive: true,
                    attacking: true,
                    lift: 14.0,
                }],
                bombs: vec![NetBomb {
                    id: 42,
                    pos: [0.0, 0.0],
                    // Trigger bombs have an infinite fuse.
                    fuse: f32::INFINITY,
                    age: 0.5,
                    motion: NetMotion::Airborne {
                        to: [1, 2],
                        dir: Dir::Down,
                        seg: 0.25,
                        left: 2,
                        done: 1,
                        total: 4,
                    },
                }],
            }),
        ];
        for msg in msgs {
            assert_eq!(decode::<ServerMessage>(&encode(&msg)), Some(msg));
        }
        assert_eq!(decode::<ServerMessage>(&[0xFF, 0xFF]), None);
        assert_eq!(
            from_net_cell(to_net_cell(IVec2::new(16, 12))),
            IVec2::new(16, 12)
        );
    }
}
