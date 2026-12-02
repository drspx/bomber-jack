//! 17x13 arena grid: classic layout generation and explosion propagation.

use std::collections::HashMap;

use bevy::prelude::*;
use rand::{Rng, RngExt};

use crate::shared::*;

#[derive(Resource, Clone)]
pub struct Arena {
    pub tiles: [[Tile; GRID_WIDTH as usize]; GRID_HEIGHT as usize],
    /// Render entities for soft blocks, so they can be despawned when destroyed.
    pub soft_entities: HashMap<IVec2, Entity>,
}

impl Default for Arena {
    fn default() -> Self {
        Self {
            tiles: [[Tile::Floor; GRID_WIDTH as usize]; GRID_HEIGHT as usize],
            soft_entities: HashMap::new(),
        }
    }
}

impl Arena {
    pub fn get(&self, cell: IVec2) -> Tile {
        if in_bounds(cell) {
            self.tiles[cell.y as usize][cell.x as usize]
        } else {
            Tile::HardBlock
        }
    }

    pub fn set(&mut self, cell: IVec2, tile: Tile) {
        if in_bounds(cell) {
            self.tiles[cell.y as usize][cell.x as usize] = tile;
        }
    }

    /// Classic layout: hard border, hard pillars on even interior coordinates,
    /// ~70% soft blocks on remaining floor outside spawn-protected L-shapes.
    pub fn generate_classic(spawns: &[IVec2], rng: &mut impl Rng) -> Self {
        let mut arena = Arena::default();
        let protected: Vec<IVec2> = spawns.iter().flat_map(|&s| spawn_l_shape(s)).collect();

        for y in 0..GRID_HEIGHT {
            for x in 0..GRID_WIDTH {
                let cell = IVec2::new(x, y);
                let border = x == 0 || y == 0 || x == GRID_WIDTH - 1 || y == GRID_HEIGHT - 1;
                let pillar = x % 2 == 0 && y % 2 == 0;
                let tile = if border || pillar {
                    Tile::HardBlock
                } else if !protected.contains(&cell) && rng.random_bool(SOFT_BLOCK_FILL) {
                    Tile::SoftBlock
                } else {
                    Tile::Floor
                };
                arena.set(cell, tile);
            }
        }
        arena
    }
}

/// Spawn tile plus its horizontal and vertical neighbours pointing toward the arena center.
pub fn spawn_l_shape(spawn: IVec2) -> [IVec2; 3] {
    let center = IVec2::new(GRID_WIDTH / 2, GRID_HEIGHT / 2);
    let sx = if spawn.x <= center.x { 1 } else { -1 };
    let sy = if spawn.y <= center.y { 1 } else { -1 };
    [spawn, spawn + IVec2::new(sx, 0), spawn + IVec2::new(0, sy)]
}

/// Default spawn points for the procedural arena (the four corners).
pub fn classic_spawns() -> Vec<IVec2> {
    vec![
        IVec2::new(1, 1),
        IVec2::new(GRID_WIDTH - 2, GRID_HEIGHT - 2),
        IVec2::new(GRID_WIDTH - 2, 1),
        IVec2::new(1, GRID_HEIGHT - 2),
    ]
}

pub struct Explosion {
    /// Every cell covered by flame, origin first.
    pub cells: Vec<IVec2>,
    /// Soft blocks that the flame destroyed (also included in `cells`).
    pub destroyed: Vec<IVec2>,
}

/// Cross-shaped propagation: stops at hard blocks, destroys and stops at the first soft block.
pub fn propagate_explosion(arena: &Arena, origin: IVec2, range: u32) -> Explosion {
    let mut cells = vec![origin];
    let mut destroyed = Vec::new();
    for dir in Dir::ALL {
        for step in 1..=range as i32 {
            let cell = origin + dir.grid_delta() * step;
            match arena.get(cell) {
                Tile::HardBlock => break,
                Tile::SoftBlock => {
                    cells.push(cell);
                    destroyed.push(cell);
                    break;
                }
                Tile::Floor => cells.push(cell),
            }
        }
    }
    Explosion { cells, destroyed }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_layout_rules() {
        let spawns = classic_spawns();
        let arena = Arena::generate_classic(&spawns, &mut rand::rng());
        for y in 0..GRID_HEIGHT {
            for x in 0..GRID_WIDTH {
                let border = x == 0 || y == 0 || x == GRID_WIDTH - 1 || y == GRID_HEIGHT - 1;
                if border || (x % 2 == 0 && y % 2 == 0) {
                    assert_eq!(arena.get(IVec2::new(x, y)), Tile::HardBlock);
                }
            }
        }
        for s in spawns {
            for c in spawn_l_shape(s) {
                assert_eq!(arena.get(c), Tile::Floor, "spawn L at {c} must be floor");
            }
        }
    }

    #[test]
    fn explosion_stops_at_hard_and_first_soft() {
        let mut arena = Arena::generate_classic(&[], &mut rand::rng());
        for y in 1..GRID_HEIGHT - 1 {
            for x in 1..GRID_WIDTH - 1 {
                if arena.get(IVec2::new(x, y)) == Tile::SoftBlock {
                    arena.set(IVec2::new(x, y), Tile::Floor);
                }
            }
        }
        arena.set(IVec2::new(3, 1), Tile::SoftBlock);
        arena.set(IVec2::new(4, 1), Tile::SoftBlock);

        let e = propagate_explosion(&arena, IVec2::new(1, 1), 5);
        assert_eq!(e.destroyed, vec![IVec2::new(3, 1)]);
        assert!(!e.cells.contains(&IVec2::new(4, 1)));
        // Up and Left hit the border immediately; Down runs until range.
        assert!(!e.cells.contains(&IVec2::new(1, 0)));
        assert!(e.cells.contains(&IVec2::new(1, 6)));
        assert!(!e.cells.contains(&IVec2::new(1, 7)));

        // Column 2 has pillars on even rows: flame going down from (2,1) is blocked by (2,2).
        let e = propagate_explosion(&arena, IVec2::new(2, 1), 3);
        assert!(!e.cells.contains(&IVec2::new(2, 2)));
    }
}
