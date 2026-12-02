//! Grid constants, tile enums and coordinate helpers shared by gameplay and (later) networking.

use bevy::prelude::*;

pub const GRID_WIDTH: i32 = 17;
pub const GRID_HEIGHT: i32 = 13;
pub const TILE_SIZE: f32 = 64.0;

pub const FIXED_HZ: f64 = 60.0;

pub const PLAYER_HITBOX: f32 = 44.0;
pub const PLAYER_HALF: f32 = PLAYER_HITBOX / 2.0;
/// Max perpendicular offset from a lane center that still gets nudged into the lane.
pub const CORNER_NUDGE_MAX: f32 = 22.0;

pub const BASE_SPEED_TILES: f32 = 4.5;
pub const MAX_SPEED_TILES: f32 = 9.0;

pub const BASE_MAX_BOMBS: u32 = 1;
pub const BASE_FLAME_RANGE: u32 = 2;
pub const MAX_BOMBS_CAP: u32 = 10;
pub const MAX_FLAME_CAP: u32 = 10;

pub const BOMB_FUSE_SECS: f32 = 2.0;
pub const FLAME_DURATION_SECS: f32 = 0.45;
pub const CHAIN_REACTION_DELAY_SECS: f32 = 0.05;

pub const MAX_PLAYERS: usize = 10;

pub const ITEM_DROP_CHANCE: f64 = 0.35;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Tile {
    #[default]
    Floor,
    HardBlock,
    SoftBlock,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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

pub fn in_bounds(cell: IVec2) -> bool {
    cell.x >= 0 && cell.y >= 0 && cell.x < GRID_WIDTH && cell.y < GRID_HEIGHT
}

/// Wrap a cell into the playable interior (thrown bombs fly off one edge and in at the other).
pub fn wrap_interior(cell: IVec2) -> IVec2 {
    IVec2::new(
        (cell.x - 1).rem_euclid(GRID_WIDTH - 2) + 1,
        (cell.y - 1).rem_euclid(GRID_HEIGHT - 2) + 1,
    )
}

/// World-space center of a grid cell. The grid is centered on the origin.
pub fn cell_to_world(cell: IVec2) -> Vec2 {
    Vec2::new(
        (cell.x as f32 - (GRID_WIDTH - 1) as f32 / 2.0) * TILE_SIZE,
        ((GRID_HEIGHT - 1) as f32 / 2.0 - cell.y as f32) * TILE_SIZE,
    )
}

/// Grid cell containing a world-space point.
pub fn world_to_cell(pos: Vec2) -> IVec2 {
    IVec2::new(
        (pos.x / TILE_SIZE + (GRID_WIDTH - 1) as f32 / 2.0).round() as i32,
        ((GRID_HEIGHT - 1) as f32 / 2.0 - pos.y / TILE_SIZE).round() as i32,
    )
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
        for y in 0..GRID_HEIGHT {
            for x in 0..GRID_WIDTH {
                let c = IVec2::new(x, y);
                assert_eq!(world_to_cell(cell_to_world(c)), c);
            }
        }
        assert_eq!(cell_to_world(IVec2::new(8, 6)), Vec2::ZERO);
    }
}
