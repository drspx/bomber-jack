//! Player state, input buffering, movement with corner-clipping, and death.

use bevy::prelude::*;

use super::bomb::{Bomb, Flame};
use super::grid::Arena;
use super::items::{Disease, Diseases};
use crate::shared::*;

#[derive(Component, Clone)]
pub struct Player {
    pub id: usize,
    pub speed_tiles: f32,
    pub max_bombs: u32,
    pub flame_range: u32,
    pub facing: Dir,
    pub kick: bool,
    pub punch: bool,
    pub grab: bool,
    pub jelly: bool,
    pub spooge: bool,
    pub trigger: bool,
    pub golden: bool,
    pub diseases: Diseases,
    /// Seconds left of a dog bite or gorilla punch: stunned while above `STUN_GRACE_SECS`, bite-proof until 0.
    pub stun: f32,
}

impl Player {
    pub fn new(id: usize) -> Self {
        Self {
            id,
            speed_tiles: BASE_SPEED_TILES,
            max_bombs: BASE_MAX_BOMBS,
            flame_range: BASE_FLAME_RANGE,
            facing: Dir::Down,
            kick: false,
            punch: false,
            grab: false,
            jelly: false,
            spooge: false,
            trigger: false,
            golden: false,
            diseases: Diseases::default(),
            stun: 0.0,
        }
    }

    /// Bitten by a dog or punched by a gorilla: can't move, bomb or act.
    pub fn stunned(&self) -> bool {
        self.stun > STUN_GRACE_SECS
    }

    /// Movement speed in tiles/s after Hyper-Speed / Sloth.
    pub fn speed(&self) -> f32 {
        if self.diseases.has(Disease::HyperSpeed) {
            HYPER_SPEED_TILES
        } else if self.diseases.has(Disease::Sloth) {
            SLOTH_SPEED_TILES
        } else {
            self.speed_tiles.min(MAX_SPEED_TILES)
        }
    }

    /// Flame range for a new bomb; Golden Boy ignores Short Flame.
    pub fn bomb_range(&self) -> u32 {
        if self.diseases.has(Disease::ShortFlame) && !self.golden {
            1
        } else {
            self.flame_range.min(MAX_FLAME_CAP)
        }
    }

    pub fn bomb_fuse(&self) -> f32 {
        if self.trigger {
            // Remote bombs only go off via Action or another explosion.
            f32::INFINITY
        } else if self.diseases.has(Disease::ShortFuse) {
            SHORT_FUSE_SECS
        } else {
            BOMB_FUSE_SECS
        }
    }
}

#[derive(Component)]
pub struct Dead;

/// Simulation position (world px). `prev` is kept for render interpolation between fixed ticks.
#[derive(Component, Clone, Copy)]
pub struct SimPos {
    pub prev: Vec2,
    pub cur: Vec2,
}

impl SimPos {
    pub fn new(pos: Vec2) -> Self {
        Self {
            prev: pos,
            cur: pos,
        }
    }
}

/// Bombs this player may still walk through (placed under them and not yet left).
#[derive(Component, Default)]
pub struct PassableBombs(pub Vec<Entity>);

/// Per-player intent for the next fixed tick, written by keyboard (`Update`) or bot (`FixedUpdate`).
/// Button presses are latched until the simulation consumes them.
#[derive(Component, Default)]
pub struct PlayerInput {
    pub dir: Option<Dir>,
    pub bomb: bool,
    pub action: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyBindings {
    pub dirs: [(Dir, KeyCode); 4],
    pub bomb: KeyCode,
    pub action: KeyCode,
}

pub const KEY_BINDINGS: [KeyBindings; 2] = [
    KeyBindings {
        dirs: [
            (Dir::Up, KeyCode::ArrowUp),
            (Dir::Down, KeyCode::ArrowDown),
            (Dir::Left, KeyCode::ArrowLeft),
            (Dir::Right, KeyCode::ArrowRight),
        ],
        bomb: KeyCode::Space,
        action: KeyCode::Enter,
    },
    KeyBindings {
        dirs: [
            (Dir::Up, KeyCode::KeyW),
            (Dir::Down, KeyCode::KeyS),
            (Dir::Left, KeyCode::KeyA),
            (Dir::Right, KeyCode::KeyD),
        ],
        bomb: KeyCode::ShiftLeft,
        action: KeyCode::Tab,
    },
];

/// A keyboard-driven player. `held` lists pressed directions in press order; the latest wins.
#[derive(Component)]
pub struct Human {
    pub keys: KeyBindings,
    pub held: Vec<Dir>,
}

/// A player driven by a network client (server side). Remembers the client's last press counters.
#[derive(Component)]
pub struct Remote {
    pub client_id: u64,
    last: Option<(u8, u8)>,
}

impl Remote {
    pub fn new(client_id: u64) -> Self {
        Self {
            client_id,
            last: None,
        }
    }

    /// Fold a received `ClientInput` into the player's intent. A changed press counter latches the
    /// button; the first packet only syncs the counters (the client's count survives round resets).
    pub fn apply(&mut self, msg: &ClientInput, input: &mut PlayerInput) {
        input.dir = msg.dir;
        if let Some((bomb, action)) = self.last {
            input.bomb |= msg.bomb_presses != bomb;
            input.action |= msg.action_presses != action;
        }
        self.last = Some((msg.bomb_presses, msg.action_presses));
    }
}

pub fn gather_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut humans: Query<(&mut Human, &mut PlayerInput)>,
) {
    for (mut human, mut input) in &mut humans {
        for (dir, code) in human.keys.dirs {
            let listed = human.held.contains(&dir);
            if keys.just_pressed(code) {
                human.held.retain(|&d| d != dir);
                human.held.push(dir);
            } else if keys.pressed(code) && !listed {
                human.held.push(dir);
            } else if !keys.pressed(code) && listed {
                human.held.retain(|&d| d != dir);
            }
        }
        input.dir = human.held.last().copied();
        input.bomb |= keys.just_pressed(human.keys.bomb);
        input.action |= keys.just_pressed(human.keys.action);
    }
}

/// Grid cells overlapped by a player hitbox centered at `pos`.
pub fn hitbox_cells(pos: Vec2) -> impl Iterator<Item = IVec2> {
    const EPS: f32 = 0.01;
    let min = world_to_cell(pos + Vec2::new(-PLAYER_HALF + EPS, PLAYER_HALF - EPS));
    let max = world_to_cell(pos + Vec2::new(PLAYER_HALF - EPS, -PLAYER_HALF + EPS));
    (min.y..=max.y).flat_map(move |y| (min.x..=max.x).map(move |x| IVec2::new(x, y)))
}

fn blocked(pos: Vec2, is_solid: &impl Fn(IVec2) -> bool, ignore: &[IVec2]) -> bool {
    hitbox_cells(pos).any(|c| !ignore.contains(&c) && is_solid(c))
}

/// Move straight along `dir` as far as possible (up to `dist`), stopping flush against solids.
/// Cells already overlapped at the start are ignored so a player can always walk out of them.
fn slide(pos: Vec2, dir: Dir, dist: f32, is_solid: &impl Fn(IVec2) -> bool) -> Vec2 {
    let ignore: Vec<IVec2> = hitbox_cells(pos).collect();
    let step = dir.world_vec();
    if !blocked(pos + step * dist, is_solid, &ignore) {
        return pos + step * dist;
    }
    let (mut lo, mut hi) = (0.0, dist);
    for _ in 0..16 {
        let mid = (lo + hi) / 2.0;
        if blocked(pos + step * mid, is_solid, &ignore) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    pos + step * lo
}

/// One movement tick: straight slide, then corner-clipping lane nudge if blocked.
pub fn step_movement(pos: Vec2, dir: Dir, dist: f32, is_solid: &impl Fn(IVec2) -> bool) -> Vec2 {
    let moved = slide(pos, dir, dist, is_solid);
    let remaining = dist - moved.distance(pos);
    if remaining <= 1e-3 {
        return moved;
    }

    let cell = world_to_cell(moved);
    if is_solid(cell + dir.grid_delta()) {
        return moved;
    }
    let center = cell_to_world(cell);
    let offset = if dir.is_horizontal() {
        moved.y - center.y
    } else {
        moved.x - center.x
    };
    if offset.abs() < 1e-3 || offset.abs() > CORNER_NUDGE_MAX {
        return moved;
    }

    // Slide toward the open lane's center at full speed, then spend any leftover moving forward.
    let nudge = remaining.min(offset.abs());
    let mut nudged = moved;
    if dir.is_horizontal() {
        nudged.y -= offset.signum() * nudge;
    } else {
        nudged.x -= offset.signum() * nudge;
    }
    let leftover = remaining - nudge;
    if leftover > 1e-3 {
        slide(nudged, dir, leftover, is_solid)
    } else {
        nudged
    }
}

pub fn move_players(
    time: Res<Time>,
    arena: Res<Arena>,
    bombs: Query<(Entity, &Bomb)>,
    mut players: Query<(&mut Player, &mut SimPos, &PassableBombs, &PlayerInput), Without<Dead>>,
) {
    let dt = time.delta_secs();
    for (mut player, mut pos, passable, input) in &mut players {
        pos.prev = pos.cur;
        let Some(mut dir) = input.dir else {
            continue;
        };
        if player.stunned() {
            continue;
        }
        if player.diseases.has(Disease::Reverse) {
            dir = dir.opposite();
        }
        player.facing = dir;
        let is_solid = |cell: IVec2| {
            arena.get(cell) != Tile::Floor
                || bombs
                    .iter()
                    .any(|(e, b)| b.cell() == Some(cell) && !passable.0.contains(&e))
        };
        let dist = player.speed() * TILE_SIZE * dt;
        pos.cur = step_movement(pos.cur, dir, dist, &is_solid);
    }
}

/// Once a player's hitbox fully leaves a bomb's tile, that bomb becomes solid to them.
pub fn update_passable_bombs(
    bombs: Query<&Bomb>,
    mut players: Query<(&SimPos, &mut PassableBombs)>,
) {
    for (pos, mut passable) in &mut players {
        passable.0.retain(|&e| {
            bombs.get(e).is_ok_and(|b| {
                b.cell()
                    .is_some_and(|cell| hitbox_cells(pos.cur).any(|c| c == cell))
            })
        });
    }
}

/// Inset applied to flame tiles so grazing a flame's edge isn't lethal.
const FLAME_HIT_INSET: f32 = 10.0;

/// Max center distance (per axis) at which a flame tile hits a player-sized body.
pub fn flame_reach() -> f32 {
    PLAYER_HALF + TILE_SIZE / 2.0 - FLAME_HIT_INSET
}

pub fn kill_players_in_flames(
    mut commands: Commands,
    flames: Query<&Flame>,
    players: Query<(Entity, &SimPos), (With<Player>, Without<Dead>)>,
) {
    let reach = flame_reach();
    for (entity, pos) in &players {
        let hit = flames.iter().any(|f| {
            let d = (pos.cur - cell_to_world(f.cell)).abs();
            d.x < reach && d.y < reach
        });
        if hit {
            commands.entity(entity).insert(Dead);
        }
    }
}

/// Smoothly interpolate rendered positions between fixed simulation ticks.
pub fn sync_player_transforms(
    fixed: Res<Time<Fixed>>,
    mut players: Query<(&SimPos, &mut Transform), With<Player>>,
) {
    let alpha = fixed.overstep_fraction();
    for (pos, mut tf) in &mut players {
        let p = pos.prev.lerp(pos.cur, alpha);
        tf.translation.x = p.x;
        tf.translation.y = p.y;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Open floor everywhere except the border and even-coordinate pillars.
    fn pillars(cell: IVec2) -> bool {
        !in_bounds(cell)
            || cell.x == 0
            || cell.y == 0
            || cell.x == GRID_WIDTH - 1
            || cell.y == GRID_HEIGHT - 1
            || (cell.x % 2 == 0 && cell.y % 2 == 0)
    }

    #[test]
    fn two_keyboard_players_read_their_own_keys() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, gather_input);
        let [p1, p2] = KEY_BINDINGS.map(|keys| {
            app.world_mut()
                .spawn((
                    Human {
                        keys,
                        held: Vec::new(),
                    },
                    PlayerInput::default(),
                ))
                .id()
        });
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::ArrowLeft);
        keys.press(KeyCode::Space);
        keys.press(KeyCode::KeyS);
        keys.press(KeyCode::Tab);
        app.update();
        let input = |e| app.world().get::<PlayerInput>(e).unwrap();
        let (a, b) = (input(p1), input(p2));
        assert_eq!((a.dir, a.bomb, a.action), (Some(Dir::Left), true, false));
        assert_eq!((b.dir, b.bomb, b.action), (Some(Dir::Down), false, true));
    }

    #[test]
    fn remote_input_latches_each_press_once() {
        let mut remote = Remote::new(7);
        let mut input = PlayerInput::default();
        let msg = |dir, bomb_presses, action_presses| ClientInput {
            dir,
            bomb_presses,
            action_presses,
        };
        // First packet only syncs counters, even if they're non-zero.
        remote.apply(&msg(Some(Dir::Up), 5, 9), &mut input);
        assert_eq!(
            (input.dir, input.bomb, input.action),
            (Some(Dir::Up), false, false)
        );
        // A press (with wrap-around) latches; duplicates of the same packet don't re-latch.
        remote.apply(&msg(None, 6, 9), &mut input);
        assert!(input.bomb && !input.action);
        input.bomb = false;
        remote.apply(&msg(None, 6, 9), &mut input);
        assert!(!input.bomb);
        remote.apply(&msg(Some(Dir::Left), 6, 10), &mut input);
        assert_eq!((input.dir, input.action), (Some(Dir::Left), true));
        let mut remote = Remote::new(7);
        remote.apply(&msg(None, 255, 0), &mut input);
        input.bomb = false;
        remote.apply(&msg(None, 0, 0), &mut input);
        assert!(input.bomb, "counter wrap is still a press");
    }

    #[test]
    fn stops_flush_against_wall() {
        let start = cell_to_world(IVec2::new(1, 1));
        let p = step_movement(start, Dir::Up, 20.0, &pillars);
        assert!((p.y - (start.y + TILE_SIZE / 2.0 - PLAYER_HALF)).abs() < 0.01);
    }

    #[test]
    fn corner_clip_nudges_into_lane() {
        // In row 1, offset 15 px right of column 3's center, moving down into the column 3 lane:
        // the hitbox clips pillar (4,2), so the player is nudged left toward the lane center.
        // Start flush against row 2 so any downward move would hit the pillar.
        let start = cell_to_world(IVec2::new(3, 1)) + Vec2::new(15.0, -10.0);
        let p = step_movement(start, Dir::Down, 5.0, &pillars);
        assert!((p.x - (start.x - 5.0)).abs() < 0.05, "nudged left: {p}");
        assert!((p.y - start.y).abs() < 0.05);

        // Once centered, leftover distance continues downward.
        let p = step_movement(start, Dir::Down, 20.0, &pillars);
        assert!((p.x - cell_to_world(IVec2::new(3, 1)).x).abs() < 0.05);
        assert!(p.y < start.y);
    }

    #[test]
    fn no_nudge_beyond_threshold_or_into_wall() {
        let center = cell_to_world(IVec2::new(3, 1));
        let start = center + Vec2::new(30.0, -10.0);
        assert!(step_movement(start, Dir::Down, 5.0, &pillars).distance(start) < 0.05);
        // 25 px off still counts as close enough to round the corner.
        let start = center + Vec2::new(25.0, -10.0);
        assert!(step_movement(start, Dir::Down, 5.0, &pillars).x < start.x - 4.9);

        // Column 2 lane is blocked by pillar (2,2): no nudge.
        let start = cell_to_world(IVec2::new(2, 1)) + Vec2::new(5.0, -10.0);
        assert!(step_movement(start, Dir::Down, 5.0, &pillars).distance(start) < 0.05);
    }
}
