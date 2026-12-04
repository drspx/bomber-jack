//! 17x13 arena grid: building from `.SCH` schemes and explosion propagation.

use std::collections::HashMap;

use bevy::prelude::*;
use rand::{Rng, RngExt};

use super::scheme::{SCHEME_COLS, SCHEME_ROWS, SchemeCell, SchemeData};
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

    /// Build the 17x13 world grid from a scheme: wrap the 15x11 interior in hard walls,
    /// roll `.` cells against the scheme density, then clear every player/animal spawn and its open
    /// neighbours.
    pub fn from_scheme(scheme: &SchemeData, rng: &mut impl Rng) -> Self {
        let mut arena = Arena::default();
        let density = f64::from(scheme.density) / 100.0;
        let explosive = f64::from(scheme.explosive) / 100.0;
        for y in 0..GRID_HEIGHT {
            for x in 0..GRID_WIDTH {
                let cell = IVec2::new(x, y);
                let tile = match scheme_cell(scheme, cell) {
                    None | Some(SchemeCell::Hard) => Tile::HardBlock,
                    Some(SchemeCell::Soft) => Tile::SoftBlock,
                    Some(SchemeCell::MaybeSoft) if rng.random_bool(density) => Tile::SoftBlock,
                    Some(SchemeCell::MaybeSoft | SchemeCell::Empty) => Tile::Floor,
                };
                let tile = if tile == Tile::SoftBlock && rng.random_bool(explosive) {
                    Tile::ExplosiveBlock
                } else {
                    tile
                };
                arena.set(cell, tile);
            }
        }
        let animals = scheme.world_animals().into_iter().map(|(_, c)| c);
        for spawn in scheme.world_spawns().into_iter().chain(animals) {
            for cell in spawn_protection(spawn) {
                if arena.get(cell) != Tile::HardBlock {
                    arena.set(cell, Tile::Floor);
                }
            }
        }
        arena
    }
}

/// Scheme cell for a world-grid cell, or `None` for the outer border.
fn scheme_cell(scheme: &SchemeData, cell: IVec2) -> Option<SchemeCell> {
    let (x, y) = (cell.x - 1, cell.y - 1);
    if (0..SCHEME_COLS as i32).contains(&x) && (0..SCHEME_ROWS as i32).contains(&y) {
        Some(scheme.cells[y as usize][x as usize])
    } else {
        None
    }
}

/// Spawn tile plus its 4 orthogonal neighbours, which must start as floor (unless solid pillars).
pub fn spawn_protection(spawn: IVec2) -> [IVec2; 5] {
    [
        spawn,
        spawn + IVec2::X,
        spawn - IVec2::X,
        spawn + IVec2::Y,
        spawn - IVec2::Y,
    ]
}

/// Which explosion sprite a flame cell shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FlamePart {
    Center,
    /// Mid-beam cell travelling in this direction.
    Beam(Dir),
    /// Last cell of an arm, pointing in this direction.
    Tip(Dir),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlameCell {
    pub cell: IVec2,
    pub part: FlamePart,
}

pub struct Explosion {
    /// Every cell covered by flame, origin first.
    pub cells: Vec<FlameCell>,
    /// Soft blocks that the flame destroyed (also included in `cells`).
    pub destroyed: Vec<IVec2>,
}

/// Cross-shaped propagation: stops at hard blocks, destroys and stops at the first soft block.
pub fn propagate_explosion(arena: &Arena, origin: IVec2, range: u32) -> Explosion {
    let mut cells = vec![FlameCell {
        cell: origin,
        part: FlamePart::Center,
    }];
    let mut destroyed = Vec::new();
    for dir in Dir::ALL {
        let arm_start = cells.len();
        for step in 1..=range as i32 {
            let cell = origin + dir.grid_delta() * step;
            let tile = arena.get(cell);
            if tile == Tile::HardBlock {
                break;
            }
            cells.push(FlameCell {
                cell,
                part: FlamePart::Beam(dir),
            });
            if tile.is_soft() {
                destroyed.push(cell);
                break;
            }
        }
        if cells.len() > arm_start
            && let Some(last) = cells.last_mut()
        {
            last.part = FlamePart::Tip(dir);
        }
    }
    Explosion { cells, destroyed }
}

/// Detonate bombs at `origins` (cell, range) and remove the soft blocks they burn. All bombs
/// propagate against the pre-explosion grid; explosive blocks then blow up in turn (chaining).
/// `destroyed` lists each removed block once.
pub fn blast(arena: &mut Arena, origins: &[(IVec2, u32)]) -> Explosion {
    let mut cells = Vec::new();
    let mut pending = Vec::new();
    for &(origin, range) in origins {
        let e = propagate_explosion(arena, origin, range);
        cells.extend(e.cells);
        pending.extend(e.destroyed);
    }
    let mut destroyed = Vec::new();
    while let Some(cell) = pending.pop() {
        // Two flames may hit the same block; only the first destroys it.
        let tile = arena.get(cell);
        if !tile.is_soft() {
            continue;
        }
        arena.set(cell, Tile::Floor);
        destroyed.push(cell);
        if tile == Tile::ExplosiveBlock {
            let e = propagate_explosion(arena, cell, EXPLOSIVE_BLOCK_RANGE);
            cells.extend(e.cells);
            pending.extend(e.destroyed);
        }
    }
    Explosion { cells, destroyed }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_border(x: i32, y: i32) -> bool {
        x == 0 || y == 0 || x == GRID_WIDTH - 1 || y == GRID_HEIGHT - 1
    }

    #[test]
    fn classic_scheme_layout_rules() {
        let scheme = SchemeData::default();
        let arena = Arena::from_scheme(&scheme, &mut rand::rng());
        for y in 0..GRID_HEIGHT {
            for x in 0..GRID_WIDTH {
                if is_border(x, y) || (x % 2 == 0 && y % 2 == 0) {
                    assert_eq!(arena.get(IVec2::new(x, y)), Tile::HardBlock);
                } else {
                    assert_ne!(arena.get(IVec2::new(x, y)), Tile::HardBlock);
                }
            }
        }
        let spawns = scheme.world_spawns();
        assert_eq!(spawns.len(), MAX_PLAYERS);
        for s in spawns {
            for c in spawn_protection(s) {
                if arena.get(c) != Tile::HardBlock {
                    assert_eq!(arena.get(c), Tile::Floor, "spawn area {c} must be floor");
                }
            }
            assert_eq!(arena.get(s), Tile::Floor);
        }
    }

    #[test]
    fn density_extremes_and_guaranteed_blocks() {
        let mut scheme = SchemeData {
            spawns: [None; MAX_PLAYERS],
            ..default()
        };
        scheme.cells[0][0] = SchemeCell::Soft;
        scheme.cells[0][2] = SchemeCell::Empty;

        scheme.density = 0;
        let arena = Arena::from_scheme(&scheme, &mut rand::rng());
        assert_eq!(arena.get(IVec2::new(1, 1)), Tile::SoftBlock);
        assert_eq!(arena.get(IVec2::new(2, 1)), Tile::Floor);

        scheme.density = 100;
        let arena = Arena::from_scheme(&scheme, &mut rand::rng());
        assert_eq!(arena.get(IVec2::new(2, 1)), Tile::SoftBlock);
        assert_eq!(arena.get(IVec2::new(3, 1)), Tile::Floor);

        scheme.explosive = 100;
        let arena = Arena::from_scheme(&scheme, &mut rand::rng());
        assert_eq!(arena.get(IVec2::new(2, 1)), Tile::ExplosiveBlock);
    }

    fn open_arena() -> Arena {
        let scheme = SchemeData {
            density: 0,
            ..default()
        };
        Arena::from_scheme(&scheme, &mut rand::rng())
    }

    #[test]
    fn explosion_stops_at_hard_and_first_soft() {
        let mut arena = open_arena();
        arena.set(IVec2::new(3, 1), Tile::SoftBlock);
        arena.set(IVec2::new(4, 1), Tile::SoftBlock);

        let e = propagate_explosion(&arena, IVec2::new(1, 1), 5);
        assert_eq!(e.destroyed, vec![IVec2::new(3, 1)]);
        assert!(!e.cells.iter().any(|c| c.cell == IVec2::new(4, 1)));
        // Up and Left hit the border immediately; Down runs until range.
        assert!(!e.cells.iter().any(|c| c.cell == IVec2::new(1, 0)));
        assert!(e.cells.iter().any(|c| c.cell == IVec2::new(1, 6)));
        assert!(!e.cells.iter().any(|c| c.cell == IVec2::new(1, 7)));

        // Column 2 has pillars on even rows: flame going down from (2,1) is blocked by (2,2).
        let e = propagate_explosion(&arena, IVec2::new(2, 1), 3);
        assert!(!e.cells.iter().any(|c| c.cell == IVec2::new(2, 2)));
    }

    #[test]
    fn explosive_blocks_chain() {
        let mut arena = open_arena();
        // Bomb at (1,1) range 1 hits the explosive at (2,1), which reaches (4,1) and chains on.
        arena.set(IVec2::new(2, 1), Tile::ExplosiveBlock);
        arena.set(IVec2::new(4, 1), Tile::ExplosiveBlock);
        arena.set(IVec2::new(6, 1), Tile::SoftBlock);
        arena.set(IVec2::new(9, 1), Tile::SoftBlock);
        let e = blast(&mut arena, &[(IVec2::new(1, 1), 1)]);
        let mut destroyed = e.destroyed.clone();
        destroyed.sort_by_key(|c| c.x);
        assert_eq!(
            destroyed,
            vec![IVec2::new(2, 1), IVec2::new(4, 1), IVec2::new(6, 1)]
        );
        assert_eq!(arena.get(IVec2::new(9, 1)), Tile::SoftBlock, "out of range");
        assert!(e.cells.iter().any(|c| c.cell == IVec2::new(6, 1)));
    }

    #[test]
    fn explosion_parts_mark_center_beams_and_tips() {
        let arena = open_arena();
        let e = propagate_explosion(&arena, IVec2::new(3, 3), 2);
        let part = |x, y| {
            e.cells
                .iter()
                .find(|c| c.cell == IVec2::new(x, y))
                .unwrap()
                .part
        };
        assert_eq!(part(3, 3), FlamePart::Center);
        assert_eq!(part(4, 3), FlamePart::Beam(Dir::Right));
        assert_eq!(part(5, 3), FlamePart::Tip(Dir::Right));
        assert_eq!(part(1, 3), FlamePart::Tip(Dir::Left));
        // Up/Down from row 3 in column 3 are open: (3,2) and (3,1) / (3,4) and (3,5).
        assert_eq!(part(3, 1), FlamePart::Tip(Dir::Up));
        assert_eq!(part(3, 4), FlamePart::Beam(Dir::Down));
    }
}
