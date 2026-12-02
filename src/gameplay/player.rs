//! Player state, input buffering, movement with corner-clipping, and death.

use bevy::prelude::*;

use super::bomb::{Bomb, Flame};
use super::grid::Arena;
use crate::shared::*;

#[derive(Component)]
pub struct Player {
    pub id: usize,
    pub speed_tiles: f32,
    pub max_bombs: u32,
    pub flame_range: u32,
    pub facing: Dir,
}

impl Player {
    pub fn new(id: usize) -> Self {
        Self {
            id,
            speed_tiles: BASE_SPEED_TILES,
            max_bombs: BASE_MAX_BOMBS,
            flame_range: BASE_FLAME_RANGE,
            facing: Dir::Down,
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

/// Keyboard state for the local player, buffered in `Update` and consumed in `FixedUpdate`.
#[derive(Resource, Default)]
pub struct LocalInput {
    /// Held directions in press order; the most recent one wins.
    pub held: Vec<Dir>,
    pub bomb_queued: bool,
}

impl LocalInput {
    pub fn direction(&self) -> Option<Dir> {
        self.held.last().copied()
    }
}

const DIR_KEYS: [(Dir, [KeyCode; 2]); 4] = [
    (Dir::Up, [KeyCode::ArrowUp, KeyCode::KeyW]),
    (Dir::Down, [KeyCode::ArrowDown, KeyCode::KeyS]),
    (Dir::Left, [KeyCode::ArrowLeft, KeyCode::KeyA]),
    (Dir::Right, [KeyCode::ArrowRight, KeyCode::KeyD]),
];

pub fn gather_input(keys: Res<ButtonInput<KeyCode>>, mut input: ResMut<LocalInput>) {
    for (dir, codes) in DIR_KEYS {
        let pressed = keys.any_pressed(codes);
        let listed = input.held.contains(&dir);
        if keys.any_just_pressed(codes) {
            input.held.retain(|&d| d != dir);
            input.held.push(dir);
        } else if pressed && !listed {
            input.held.push(dir);
        } else if !pressed && listed {
            input.held.retain(|&d| d != dir);
        }
    }
    if keys.just_pressed(KeyCode::Space) {
        input.bomb_queued = true;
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
    input: Res<LocalInput>,
    arena: Res<Arena>,
    bombs: Query<(Entity, &Bomb)>,
    mut players: Query<(&mut Player, &mut SimPos, &PassableBombs), Without<Dead>>,
) {
    let dt = time.delta_secs();
    for (mut player, mut pos, passable) in &mut players {
        pos.prev = pos.cur;
        // Phase 1: only player 0 is driven by the local keyboard.
        let Some(dir) = (player.id == 0).then(|| input.direction()).flatten() else {
            continue;
        };
        player.facing = dir;
        let is_solid = |cell: IVec2| {
            arena.get(cell) != Tile::Floor
                || bombs
                    .iter()
                    .any(|(e, b)| b.cell == cell && !passable.0.contains(&e))
        };
        let dist = player.speed_tiles.min(MAX_SPEED_TILES) * TILE_SIZE * dt;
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
            bombs
                .get(e)
                .is_ok_and(|b| hitbox_cells(pos.cur).any(|c| c == b.cell))
        });
    }
}

/// Inset applied to flame tiles so grazing a flame's edge isn't lethal.
const FLAME_HIT_INSET: f32 = 10.0;

pub fn kill_players_in_flames(
    mut commands: Commands,
    flames: Query<&Flame>,
    players: Query<(Entity, &SimPos), (With<Player>, Without<Dead>)>,
) {
    let reach = PLAYER_HALF + TILE_SIZE / 2.0 - FLAME_HIT_INSET;
    for (entity, pos) in &players {
        let hit = flames.iter().any(|f| {
            let d = (pos.cur - cell_to_world(f.cell)).abs();
            d.x < reach && d.y < reach
        });
        if hit {
            commands.entity(entity).insert((Dead, Visibility::Hidden));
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
        let start = center + Vec2::new(25.0, -10.0);
        assert!(step_movement(start, Dir::Down, 5.0, &pillars).distance(start) < 0.05);

        // Column 2 lane is blocked by pillar (2,2): no nudge.
        let start = cell_to_world(IVec2::new(2, 1)) + Vec2::new(5.0, -10.0);
        assert!(step_movement(start, Dir::Down, 5.0, &pillars).distance(start) < 0.05);
    }
}
