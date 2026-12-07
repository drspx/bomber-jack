//! Map files: `assets/maps/*.ron` (format in `MAPS.md`).

use std::collections::HashMap;
use std::str::FromStr;

use bevy::prelude::*;
use serde::Deserialize;

use super::items::Powerup;
use crate::shared::{MAX_PLAYERS, Species};

pub const POWERUP_KINDS: usize = 14;
/// Largest layout side; world coordinates (layout plus the wall ring) must fit a `NetCell`.
pub const MAX_MAP_SIDE: usize = 63;

/// Drop weights by `Powerup` id. The Jackpot's is ignored: it drops through its own `JACKPOT_CHANCE` roll.
const DEFAULT_WEIGHTS: [u32; POWERUP_KINDS] = [10, 10, 4, 5, 8, 4, 4, 3, 2, 2, 3, 2, 3, 1];

/// A layout cell; resolved into a `Tile` when the arena is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapCell {
    Hard,
    /// `.`: soft block with probability `soft_block_chance`.
    MaybeSoft,
    /// `:`: soft block always.
    Soft,
    Empty,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerupRule {
    /// How many every player starts with.
    pub start: u8,
    pub weight: u32,
    /// Never drops, and never handed out by Random or Jackpot.
    pub forbidden: bool,
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct MapData {
    pub name: String,
    /// Arena tileset (`assets/sprites/arena_<theme>.png`).
    pub theme: String,
    pub soft_block_chance: f64,
    /// Share of soft blocks that are explosive.
    pub explosive_chance: f64,
    /// Layout rows, without the outer wall ring the arena adds.
    pub cells: Vec<Vec<MapCell>>,
    /// Player spawns in world-grid coordinates, by player id.
    pub spawns: Vec<IVec2>,
    /// Animal spawns in world-grid coordinates, in layout reading order (which is also their id).
    pub animals: Vec<(Species, IVec2)>,
    pub powerups: [PowerupRule; POWERUP_KINDS],
}

impl Default for MapData {
    fn default() -> Self {
        include_str!("../../assets/maps/classic.ron")
            .parse()
            .expect("built-in classic.ron")
    }
}

impl MapData {
    /// World grid size: the layout plus its wall ring.
    pub fn size(&self) -> IVec2 {
        IVec2::new(self.cells[0].len() as i32, self.cells.len() as i32) + 2
    }

    /// Layout cell at a world-grid cell, or `None` for the wall ring.
    pub fn cell(&self, cell: IVec2) -> Option<MapCell> {
        let c = cell - 1;
        let row = self.cells.get(usize::try_from(c.y).ok()?)?;
        row.get(usize::try_from(c.x).ok()?).copied()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MapFile {
    name: String,
    #[serde(default = "classic")]
    theme: String,
    soft_block_chance: f64,
    #[serde(default)]
    explosive_chance: f64,
    #[serde(default)]
    powerups: HashMap<Powerup, PowerupOverride>,
    layout: Vec<String>,
}

fn classic() -> String {
    "classic".into()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PowerupOverride {
    start: Option<u8>,
    weight: Option<u32>,
    forbidden: Option<bool>,
}

impl FromStr for MapData {
    type Err = String;

    fn from_str(src: &str) -> Result<Self, String> {
        let file: MapFile = ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str(src)
            .map_err(|e| e.to_string())?;
        if file.theme.is_empty()
            || !file
                .theme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err(format!("invalid theme `{}`", file.theme));
        }
        for (what, p) in [
            ("soft_block_chance", file.soft_block_chance),
            ("explosive_chance", file.explosive_chance),
        ] {
            if !(0.0..=1.0).contains(&p) {
                return Err(format!("{what} must be between 0.0 and 1.0, got {p}"));
            }
        }

        let width = file.layout.first().map_or(0, |r| r.chars().count());
        if !(1..=MAX_MAP_SIDE).contains(&width) || !(1..=MAX_MAP_SIDE).contains(&file.layout.len())
        {
            return Err(format!(
                "layout must be 1 to {MAX_MAP_SIDE} cells on each side"
            ));
        }
        let mut spawns = [None; MAX_PLAYERS];
        let mut animals = Vec::new();
        let mut cells = Vec::new();
        for (y, line) in file.layout.iter().enumerate() {
            let err = |e: String| format!("layout row {y}: {e}");
            if line.chars().count() != width {
                return Err(err(format!("expected {width} cells like row 0")));
            }
            let mut row = Vec::new();
            for (x, c) in line.chars().enumerate() {
                let world = IVec2::new(x as i32, y as i32) + 1;
                row.push(match c {
                    '#' => MapCell::Hard,
                    '.' => MapCell::MaybeSoft,
                    ':' => MapCell::Soft,
                    '_' => MapCell::Empty,
                    '0'..='9' => {
                        let id = c as usize - '0' as usize;
                        if spawns[id].replace(world).is_some() {
                            return Err(err(format!("player {id} spawns twice")));
                        }
                        MapCell::Empty
                    }
                    'd' | 'l' | 'g' | 'h' => {
                        let species = match c {
                            'd' => Species::Dog,
                            'l' => Species::Lion,
                            'h' => Species::Ghost,
                            _ => Species::Gorilla,
                        };
                        animals.push((species, world));
                        MapCell::Empty
                    }
                    _ => return Err(err(format!("unknown cell `{c}` in column {x}"))),
                });
            }
            cells.push(row);
        }
        let count = spawns.iter().take_while(|s| s.is_some()).count();
        if count == 0 || spawns[count..].iter().any(Option::is_some) {
            return Err("player spawns must be numbered 0, 1, 2... without gaps".into());
        }

        let mut powerups = DEFAULT_WEIGHTS.map(|weight| PowerupRule {
            start: 0,
            weight,
            forbidden: false,
        });
        for (kind, o) in file.powerups {
            let rule = &mut powerups[kind.id()];
            rule.start = o.start.unwrap_or(rule.start);
            rule.weight = o.weight.unwrap_or(rule.weight);
            rule.forbidden = o.forbidden.unwrap_or(rule.forbidden);
        }

        Ok(MapData {
            name: file.name,
            theme: file.theme,
            soft_block_chance: file.soft_block_chance,
            explosive_chance: file.explosive_chance,
            cells,
            spawns: spawns.into_iter().flatten().collect(),
            animals,
            powerups,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLASSIC: &str = include_str!("../../assets/maps/classic.ron");

    #[test]
    fn parses_cells_spawns_animals_and_powerups() {
        let src = r##"(
            name: "Test",
            theme: "park",
            soft_block_chance: 0.4,
            powerups: { Skate: (start: 2), Kick: (forbidden: true) },
            layout: ["#.:_0", "d1lg_"],
        )"##;
        let m: MapData = src.parse().unwrap();
        assert_eq!(m.size(), IVec2::new(7, 4));
        assert_eq!(
            m.cells[0],
            [
                MapCell::Hard,
                MapCell::MaybeSoft,
                MapCell::Soft,
                MapCell::Empty,
                MapCell::Empty
            ]
        );
        assert_eq!(m.spawns, [IVec2::new(5, 1), IVec2::new(2, 2)]);
        assert_eq!(
            m.animals,
            [
                (Species::Dog, IVec2::new(1, 2)),
                (Species::Lion, IVec2::new(3, 2)),
                (Species::Gorilla, IVec2::new(4, 2)),
            ]
        );
        assert_eq!(m.cell(IVec2::ZERO), None);
        assert_eq!(m.cell(IVec2::ONE), Some(MapCell::Hard));
        let skate = m.powerups[Powerup::Skate.id()];
        assert_eq!((skate.start, skate.weight), (2, DEFAULT_WEIGHTS[4]));
        assert!(m.powerups[Powerup::Kick.id()].forbidden);
        assert_eq!(m.explosive_chance, 0.0);
    }

    #[test]
    fn rejects_malformed_maps() {
        let bad = |from: &str, to: &str| {
            let src = CLASSIC.replacen(from, to, 1);
            assert_ne!(src, CLASSIC, "`{from}` not in classic.ron");
            src.parse::<MapData>().unwrap_err()
        };
        assert!(bad("\".#.#.#.#.#.#.#.\"", "\".#.#\"").contains("row 1"));
        assert!(bad("\".#.#.#.#.#.#.#.\"", "\".#.#.#.X.#.#.#.\"").contains("`X`"));
        assert!(bad("\"0.....", "\"5.....").contains("player 5 spawns twice"));
        assert!(bad("\"0.....", "\"......").contains("player spawns"));
        assert!(bad("theme: \"classic\"", "theme: \"../x\"").contains("theme"));
        assert!(bad("soft_block_chance: 0.75", "soft_block_chance: 75").contains("between"));
        assert!(bad("name:", "nmae:").contains("nmae"));
        assert!(bad("layout:", "powerups: { Rocket: () },\n    layout:").contains("Rocket"));
    }

    /// Every shipped map parses, uses a known tileset, and has all spawns (players and animals) on
    /// open ground that's connected, so nobody starts walled off.
    #[test]
    fn shipped_maps_are_playable() {
        use super::super::grid::Arena;
        use super::super::sprites::THEMES;
        use crate::shared::{Dir, Tile};
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/maps");
        let mut seen = 0;
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|e| e != "ron") {
                continue;
            }
            seen += 1;
            let name = path.display();
            let map: MapData = std::fs::read_to_string(&path)
                .unwrap()
                .parse()
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(THEMES.contains(&map.theme.as_str()), "{name}: theme");
            assert_eq!(map.spawns.len(), MAX_PLAYERS, "{name}: spawns");
            let arena = Arena::from_map(&map, &mut rand::rng());
            let starts: Vec<IVec2> = map
                .spawns
                .iter()
                .copied()
                .chain(map.animals.iter().map(|&(_, c)| c))
                .collect();
            let mut reached = std::collections::HashSet::from([starts[0]]);
            let mut stack = vec![starts[0]];
            while let Some(c) = stack.pop() {
                for d in Dir::ALL {
                    let n = c + d.grid_delta();
                    if arena.get(n) != Tile::HardBlock && reached.insert(n) {
                        stack.push(n);
                    }
                }
            }
            for s in starts {
                assert_eq!(arena.get(s), Tile::Floor, "{name}: start {s} blocked");
                assert!(reached.contains(&s), "{name}: start {s} unreachable");
            }
        }
        assert!(seen >= 7, "expected all shipped maps, found {seen}");
    }
}
