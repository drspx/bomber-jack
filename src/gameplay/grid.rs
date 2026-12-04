//! The arena grid: building it from a map, and explosion propagation.

use std::collections::HashMap;

use bevy::prelude::*;
use rand::{Rng, RngExt};

use super::map::{MapCell, MapData};
use crate::shared::*;

/// World grid: the map layout wrapped in a ring of hard walls. Cell `(0, 0)` is the top-left wall.
#[derive(Resource, Clone, Default)]
pub struct Arena {
    pub size: IVec2,
    /// Row-major.
    tiles: Vec<Tile>,
    /// Render entities for soft blocks, so they can be despawned when destroyed.
    pub soft_entities: HashMap<IVec2, Entity>,
}

impl Arena {
    pub fn new(size: IVec2, tiles: Vec<Tile>) -> Option<Self> {
        (size.min_element() >= 0 && tiles.len() == (size.x * size.y) as usize).then(|| Self {
            size,
            tiles,
            soft_entities: HashMap::new(),
        })
    }

    pub fn filled(size: IVec2, tile: Tile) -> Self {
        Self::new(size, vec![tile; (size.x * size.y) as usize]).expect("valid size")
    }

    pub fn tiles(&self) -> &[Tile] {
        &self.tiles
    }

    pub fn in_bounds(&self, cell: IVec2) -> bool {
        cell.cmpge(IVec2::ZERO).all() && cell.cmplt(self.size).all()
    }

    /// Every cell, row by row.
    pub fn cells(&self) -> impl Iterator<Item = IVec2> + use<> {
        let size = self.size;
        (0..size.y).flat_map(move |y| (0..size.x).map(move |x| IVec2::new(x, y)))
    }

    /// World-space center of the arena.
    pub fn center(&self) -> Vec2 {
        (cell_to_world(self.size - 1)) / 2.0
    }

    pub fn get(&self, cell: IVec2) -> Tile {
        if self.in_bounds(cell) {
            self.tiles[(cell.y * self.size.x + cell.x) as usize]
        } else {
            Tile::HardBlock
        }
    }

    pub fn set(&mut self, cell: IVec2, tile: Tile) {
        if self.in_bounds(cell) {
            self.tiles[(cell.y * self.size.x + cell.x) as usize] = tile;
        }
    }

    /// Build the world grid from a map: wrap the layout in hard walls, roll `.` cells against the
    /// soft block chance, then clear every player/animal spawn and its open neighbours.
    pub fn from_map(map: &MapData, rng: &mut impl Rng) -> Self {
        let mut arena = Arena::filled(map.size(), Tile::HardBlock);
        for cell in arena.cells() {
            let tile = match map.cell(cell) {
                None | Some(MapCell::Hard) => Tile::HardBlock,
                Some(MapCell::Soft) => Tile::SoftBlock,
                Some(MapCell::MaybeSoft) if rng.random_bool(map.soft_block_chance) => {
                    Tile::SoftBlock
                }
                Some(MapCell::MaybeSoft | MapCell::Empty) => Tile::Floor,
            };
            let tile = if tile == Tile::SoftBlock && rng.random_bool(map.explosive_chance) {
                Tile::ExplosiveBlock
            } else {
                tile
            };
            arena.set(cell, tile);
        }
        let animals = map.animals.iter().map(|&(_, c)| c);
        for spawn in map.spawns.iter().copied().chain(animals) {
            for cell in spawn_protection(spawn) {
                if arena.get(cell) != Tile::HardBlock {
                    arena.set(cell, Tile::Floor);
                }
            }
        }
        arena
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

    #[test]
    fn classic_map_layout_rules() {
        let map = MapData::default();
        let arena = Arena::from_map(&map, &mut rand::rng());
        assert_eq!(arena.size, IVec2::new(17, 13));
        for c in arena.cells() {
            let border = c.x == 0 || c.y == 0 || c.x == 16 || c.y == 12;
            if border || (c.x % 2 == 0 && c.y % 2 == 0) {
                assert_eq!(arena.get(c), Tile::HardBlock);
            } else {
                assert_ne!(arena.get(c), Tile::HardBlock);
            }
        }
        assert_eq!(map.spawns.len(), MAX_PLAYERS);
        for &s in &map.spawns {
            for c in spawn_protection(s) {
                if arena.get(c) != Tile::HardBlock {
                    assert_eq!(arena.get(c), Tile::Floor, "spawn area {c} must be floor");
                }
            }
            assert_eq!(arena.get(s), Tile::Floor);
        }
    }

    #[test]
    fn arena_takes_its_size_from_the_map() {
        let map: MapData =
            r#"(name: "Wide", soft_block_chance: 0.0, layout: ["0________#_", "____1______"])"#
                .parse()
                .unwrap();
        let arena = Arena::from_map(&map, &mut rand::rng());
        assert_eq!(arena.size, IVec2::new(13, 4));
        assert_eq!(arena.get(IVec2::new(10, 1)), Tile::HardBlock);
        assert_eq!(arena.get(IVec2::new(11, 2)), Tile::Floor);
        assert_eq!(arena.get(IVec2::new(12, 2)), Tile::HardBlock, "wall ring");
        assert_eq!(
            wrap_interior(IVec2::new(12, 2), arena.size),
            IVec2::new(1, 2)
        );
        assert_eq!(
            arena.center(),
            cell_to_world(IVec2::new(6, 0)) + Vec2::new(0.0, -96.0)
        );
    }

    #[test]
    fn density_extremes_and_guaranteed_blocks() {
        let mut map = MapData {
            spawns: Vec::new(),
            ..default()
        };
        map.cells[0][0] = MapCell::Soft;
        map.cells[0][2] = MapCell::Empty;

        map.soft_block_chance = 0.0;
        let arena = Arena::from_map(&map, &mut rand::rng());
        assert_eq!(arena.get(IVec2::new(1, 1)), Tile::SoftBlock);
        assert_eq!(arena.get(IVec2::new(2, 1)), Tile::Floor);

        map.soft_block_chance = 1.0;
        let arena = Arena::from_map(&map, &mut rand::rng());
        assert_eq!(arena.get(IVec2::new(2, 1)), Tile::SoftBlock);
        assert_eq!(arena.get(IVec2::new(3, 1)), Tile::Floor);

        map.explosive_chance = 1.0;
        let arena = Arena::from_map(&map, &mut rand::rng());
        assert_eq!(arena.get(IVec2::new(2, 1)), Tile::ExplosiveBlock);
    }

    fn open_arena() -> Arena {
        let map = MapData {
            soft_block_chance: 0.0,
            ..default()
        };
        Arena::from_map(&map, &mut rand::rng())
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
