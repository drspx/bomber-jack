//! Plain-text Atomic Bomberman `.SCH` scheme parser (see `SCH_PARSER_SPEC.md`).

use std::str::FromStr;

use bevy::prelude::*;

use crate::shared::{MAX_PLAYERS, Species};

pub const SCHEME_COLS: usize = 15;
pub const SCHEME_ROWS: usize = 11;
pub const POWERUP_KINDS: usize = 14;

/// Raw cell from a `-R` row string; resolved into a `Tile` when the arena is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SchemeCell {
    Hard,
    /// `.`: soft block with probability `density`%.
    MaybeSoft,
    /// `:`: soft block always.
    Soft,
    Empty,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SchemeSpawn {
    /// Interior coordinates (`0..15`, `0..11`), before border wrapping.
    pub x: i32,
    pub y: i32,
    // Read by later phases (team play).
    #[allow(dead_code)]
    pub team: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerupRule {
    pub born_with: u8,
    // shortcut: parsed but not applied (spec leaves its meaning vague); wire up when a scheme needs it.
    #[allow(dead_code)]
    pub override_value: i8,
    pub forbid: bool,
    pub weight: u32,
}

impl Default for PowerupRule {
    fn default() -> Self {
        Self {
            born_with: 0,
            override_value: -1,
            forbid: false,
            weight: 1,
        }
    }
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct SchemeData {
    pub version: u32,
    pub name: String,
    /// Soft-block fill percentage (`0..=100`) for `.` cells.
    pub density: u8,
    pub cells: [[SchemeCell; SCHEME_COLS]; SCHEME_ROWS],
    pub spawns: [Option<SchemeSpawn>; MAX_PLAYERS],
    pub powerups: [PowerupRule; POWERUP_KINDS],
    /// Arena tileset name (`assets/sprites/arena_<theme>.png`), from `-T`.
    pub theme: String,
    /// Animal spawn points in interior coordinates, from `-D` (dog), `-L` (lion), `-G` (gorilla).
    pub animals: Vec<(Species, IVec2)>,
    /// Percentage (`0..=100`) of soft blocks that are explosive, from `-E`.
    pub explosive: u8,
}

impl Default for SchemeData {
    /// The Classic layout: candidate soft blocks everywhere, pillars on odd interior coordinates.
    fn default() -> Self {
        let mut cells = [[SchemeCell::MaybeSoft; SCHEME_COLS]; SCHEME_ROWS];
        for (y, row) in cells.iter_mut().enumerate() {
            for (x, cell) in row.iter_mut().enumerate() {
                if x % 2 == 1 && y % 2 == 1 {
                    *cell = SchemeCell::Hard;
                }
            }
        }
        let spawn = |x, y| Some(SchemeSpawn { x, y, team: 0 });
        // The Jackpot (13) weight is ignored: it drops through its own `JACKPOT_CHANCE` roll.
        let weights = [10, 10, 4, 5, 8, 4, 4, 3, 2, 2, 3, 2, 3, 1];
        Self {
            version: 2,
            name: "Classic Arena".into(),
            density: 75,
            cells,
            spawns: [
                spawn(0, 0),
                spawn(14, 10),
                spawn(14, 0),
                spawn(0, 10),
                spawn(6, 0),
                spawn(8, 10),
                spawn(0, 4),
                spawn(14, 6),
                spawn(4, 4),
                spawn(10, 6),
            ],
            powerups: weights.map(|weight| PowerupRule {
                weight,
                ..default()
            }),
            theme: "classic".into(),
            animals: Vec::new(),
            explosive: 0,
        }
    }
}

fn field<T: FromStr>(parts: &[&str], i: usize, what: &str) -> Result<T, String> {
    let raw = parts
        .get(i)
        .ok_or_else(|| format!("missing {what}"))?
        .trim();
    raw.parse().map_err(|_| format!("invalid {what} `{raw}`"))
}

impl FromStr for SchemeData {
    type Err = String;

    fn from_str(contents: &str) -> Result<Self, String> {
        let mut scheme = SchemeData {
            version: 0,
            name: String::new(),
            density: 0,
            cells: [[SchemeCell::Empty; SCHEME_COLS]; SCHEME_ROWS],
            spawns: [None; MAX_PLAYERS],
            powerups: [PowerupRule::default(); POWERUP_KINDS],
            theme: "classic".into(),
            animals: Vec::new(),
            explosive: 0,
        };
        let mut rows_seen = [false; SCHEME_ROWS];

        for (n, line) in contents.lines().enumerate() {
            let err = |e: String| format!("line {}: {e}", n + 1);
            // Only strip the line ending: trailing spaces in `-R` rows are empty floor.
            let line = line.trim_end_matches(['\r', '\n']);
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with(';') || trimmed.starts_with('#') {
                continue;
            }
            let Some(cmd) = trimmed.get(..2).filter(|c| c.starts_with('-')) else {
                return Err(err(format!("unknown line `{trimmed}`")));
            };
            let cmd = cmd.to_ascii_uppercase();

            if cmd == "-R" {
                // Split from the untrimmed line so row strings keep leading/trailing spaces.
                let body = line.trim_start();
                let mut parts = body.splitn(3, ',');
                parts.next();
                let row: usize = parts
                    .next()
                    .ok_or_else(|| err("missing row index".into()))?
                    .trim()
                    .parse()
                    .map_err(|_| err("invalid row index".into()))?;
                if row >= SCHEME_ROWS {
                    return Err(err(format!("row index {row} out of range")));
                }
                let chars: Vec<char> = parts.next().unwrap_or("").chars().collect();
                if chars.len() < SCHEME_COLS {
                    return Err(err(format!(
                        "row {row} has {} columns, expected {SCHEME_COLS}",
                        chars.len()
                    )));
                }
                for (x, &c) in chars.iter().take(SCHEME_COLS).enumerate() {
                    scheme.cells[row][x] = match c {
                        '#' => SchemeCell::Hard,
                        '.' => SchemeCell::MaybeSoft,
                        ':' => SchemeCell::Soft,
                        ' ' | '_' => SchemeCell::Empty,
                        other => return Err(err(format!("invalid cell `{other}` in row {row}"))),
                    };
                }
                rows_seen[row] = true;
                continue;
            }

            let parts: Vec<&str> = trimmed.split(',').collect();
            match cmd.as_str() {
                "-V" => {
                    scheme.version = field(&parts, 1, "version").map_err(err)?;
                    if scheme.version < 1 {
                        return Err(err(format!("unsupported version {}", scheme.version)));
                    }
                }
                "-N" => scheme.name = parts[1..].join(",").trim().to_string(),
                "-B" => {
                    let d: u32 = field(&parts, 1, "density").map_err(err)?;
                    scheme.density = d.min(100) as u8;
                }
                "-S" => {
                    let id: usize = field(&parts, 1, "player id").map_err(err)?;
                    let x: i32 = field(&parts, 2, "spawn x").map_err(err)?;
                    let y: i32 = field(&parts, 3, "spawn y").map_err(err)?;
                    let team: u8 = if parts.len() > 4 {
                        field(&parts, 4, "team").map_err(err)?
                    } else {
                        0
                    };
                    if id >= MAX_PLAYERS {
                        return Err(err(format!("player id {id} out of range")));
                    }
                    if !(0..SCHEME_COLS as i32).contains(&x)
                        || !(0..SCHEME_ROWS as i32).contains(&y)
                    {
                        return Err(err(format!("spawn ({x},{y}) out of range")));
                    }
                    scheme.spawns[id] = Some(SchemeSpawn { x, y, team });
                }
                "-E" => {
                    let e: u32 = field(&parts, 1, "explosive percentage").map_err(err)?;
                    scheme.explosive = e.min(100) as u8;
                }
                "-T" => {
                    let theme = parts.get(1).map_or("", |t| t.trim());
                    if theme.is_empty()
                        || !theme.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                    {
                        return Err(err(format!("invalid theme `{theme}`")));
                    }
                    scheme.theme = theme.to_ascii_lowercase();
                }
                "-D" | "-L" | "-G" => {
                    let (species, what) = match cmd.as_str() {
                        "-D" => (Species::Dog, "dog"),
                        "-L" => (Species::Lion, "lion"),
                        _ => (Species::Gorilla, "gorilla"),
                    };
                    let x: i32 = field(&parts, 1, &format!("{what} x")).map_err(err)?;
                    let y: i32 = field(&parts, 2, &format!("{what} y")).map_err(err)?;
                    if !(0..SCHEME_COLS as i32).contains(&x)
                        || !(0..SCHEME_ROWS as i32).contains(&y)
                    {
                        return Err(err(format!("{what} ({x},{y}) out of range")));
                    }
                    scheme.animals.push((species, IVec2::new(x, y)));
                }
                "-P" => {
                    let id: usize = field(&parts, 1, "powerup id").map_err(err)?;
                    if id >= POWERUP_KINDS {
                        return Err(err(format!("powerup id {id} out of range")));
                    }
                    let forbid: u8 = field(&parts, 4, "forbid").map_err(err)?;
                    scheme.powerups[id] = PowerupRule {
                        born_with: field(&parts, 2, "born_with").map_err(err)?,
                        override_value: field(&parts, 3, "override").map_err(err)?,
                        forbid: forbid != 0,
                        weight: field(&parts, 5, "weight").map_err(err)?,
                    };
                }
                _ => return Err(err(format!("unknown command `{cmd}`"))),
            }
        }

        if let Some(missing) = rows_seen.iter().position(|seen| !seen) {
            return Err(format!("missing -R row {missing}"));
        }
        if scheme.spawns.iter().all(Option::is_none) {
            return Err("scheme defines no -S spawn points".into());
        }
        Ok(scheme)
    }
}

impl SchemeData {
    /// Spawn cells in world-grid coordinates (interior shifted by +1 for the border), by player id.
    pub fn world_spawns(&self) -> Vec<IVec2> {
        self.spawns
            .iter()
            .flatten()
            .map(|s| IVec2::new(s.x + 1, s.y + 1))
            .collect()
    }

    /// Animal spawn cells in world-grid coordinates, in file order (which is also their id).
    pub fn world_animals(&self) -> Vec<(Species, IVec2)> {
        self.animals
            .iter()
            .map(|&(s, c)| (s, c + IVec2::ONE))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLASSIC: &str = include_str!("../../assets/maps/classic.sch");

    #[test]
    fn classic_file_matches_default() {
        let parsed: SchemeData = CLASSIC.parse().unwrap();
        assert_eq!(parsed, SchemeData::default());
        assert_eq!(parsed.name, "Classic Arena");
        assert_eq!(parsed.density, 75);
        assert_eq!(parsed.cells[1][1], SchemeCell::Hard);
        assert_eq!(parsed.cells[0][0], SchemeCell::MaybeSoft);
        assert_eq!(parsed.world_spawns()[1], IVec2::new(15, 11));
        assert_eq!(parsed.powerups[8].weight, 2);
    }

    #[test]
    fn parses_cell_kinds_and_keeps_trailing_spaces() {
        let mut src = String::from("-V,2\n-N,Test, with comma\n-B,40\n");
        src.push_str("-R,0,#.:_           \n");
        for row in 1..SCHEME_ROWS {
            src.push_str(&format!("-R,{row},{}\n", " ".repeat(SCHEME_COLS)));
        }
        src.push_str("-S,3,4,5,1\n-P,7,1,2,1,9\n-T,Park\n-D,2,3\n-L,14,10\n-G,0,0\n-E,30\n");
        let s: SchemeData = src.parse().unwrap();
        assert_eq!(s.name, "Test, with comma");
        assert_eq!(s.theme, "park");
        assert_eq!(s.explosive, 30);
        assert_eq!(
            s.world_animals(),
            vec![
                (Species::Dog, IVec2::new(3, 4)),
                (Species::Lion, IVec2::new(15, 11)),
                (Species::Gorilla, IVec2::new(1, 1)),
            ]
        );
        assert_eq!(
            s.cells[0][..5],
            [
                SchemeCell::Hard,
                SchemeCell::MaybeSoft,
                SchemeCell::Soft,
                SchemeCell::Empty,
                SchemeCell::Empty
            ]
        );
        assert_eq!(
            s.spawns[3],
            Some(SchemeSpawn {
                x: 4,
                y: 5,
                team: 1
            })
        );
        assert_eq!(
            s.powerups[7],
            PowerupRule {
                born_with: 1,
                override_value: 2,
                forbid: true,
                weight: 9
            }
        );
    }

    #[test]
    fn rejects_malformed_schemes() {
        let missing_row = CLASSIC.replace("-R,4,...............\n", "");
        assert!(
            missing_row
                .parse::<SchemeData>()
                .unwrap_err()
                .contains("row 4")
        );
        let short_row = CLASSIC.replace("-R,4,...............", "-R,4,....");
        assert!(short_row.parse::<SchemeData>().is_err());
        let bad_cell = CLASSIC.replace("-R,4,...............", "-R,4,......X........");
        assert!(bad_cell.parse::<SchemeData>().is_err());
        let bad_spawn = CLASSIC.replace("-S,0,0,0,0", "-S,0,15,0,0");
        assert!(bad_spawn.parse::<SchemeData>().is_err());
        assert!(format!("{CLASSIC}-D,15,0\n").parse::<SchemeData>().is_err());
        assert!(format!("{CLASSIC}-L,0,11\n").parse::<SchemeData>().is_err());
        assert!(format!("{CLASSIC}-G,x,1\n").parse::<SchemeData>().is_err());
        assert!(format!("{CLASSIC}-T,../x\n").parse::<SchemeData>().is_err());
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
            if path.extension().is_none_or(|e| e != "sch") {
                continue;
            }
            seen += 1;
            let name = path.display();
            let scheme: SchemeData = std::fs::read_to_string(&path).unwrap().parse().unwrap();
            assert!(THEMES.contains(&scheme.theme.as_str()), "{name}: theme");
            assert_eq!(scheme.world_spawns().len(), MAX_PLAYERS, "{name}: spawns");
            let arena = Arena::from_scheme(&scheme, &mut rand::rng());
            let starts: Vec<IVec2> = scheme
                .world_spawns()
                .into_iter()
                .chain(scheme.world_animals().into_iter().map(|(_, c)| c))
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
        assert!(seen >= 4, "expected the new maps too, found {seen}");
    }
}
