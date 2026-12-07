# Map Format

Maps are [RON](https://github.com/ron-rs/ron) files in `assets/maps/`. Every `*.ron` file there shows up in the lobby. Parsing lives in `src/gameplay/map.rs`; unknown fields and bad layouts are rejected with an error that points at the problem, and the game falls back to the built-in Classic map.

```ron
// Speedway: long open straights and everyone starts on three pairs of skates
(
    name: "Speedway",
    theme: "track",
    soft_block_chance: 0.55,
    powerups: {
        Skate: (start: 3),
    },
    layout: [
        "0......4......2",
        ".######.######.",
        "...............",
        ".#.#.#.#.#.#.#.",
        ".......8.......",
        "6##.##...##.##7",
        ".......9.......",
        ".#.#.#.#.#.#.#.",
        "...............",
        ".######.######.",
        "3......5......1",
    ],
)
```

## Fields

| Field | Required | Meaning |
|---|---|---|
| `name` | yes | Display name. |
| `theme` | no (`"classic"`) | Arena tileset `assets/sprites/arena_<theme>.png`: `classic`, `park`, `ice`, `lava`, `keg`, `track`, `jungle`, `gladiator`, `pacman`. |
| `soft_block_chance` | yes | `0.0`–`1.0`: chance that each `.` cell becomes a soft block. |
| `explosive_chance` | no (`0.0`) | `0.0`–`1.0`: share of soft blocks that are explosive (they blow up with range 2 when destroyed, and chain). |
| `powerups` | no | Per power-up overrides, see below. |
| `layout` | yes | The playable grid, one string per row. All rows must be the same width. |

## Layout

The arena is the layout plus a ring of hard walls around it, so a 15×11 layout makes a 17×13 arena. Any size from 1×1 up to 63×63 works; the camera zooms to fit.

| Char | Cell |
|---|---|
| `#` | Hard block (indestructible pillar) |
| `.` | Soft block, with `soft_block_chance` |
| `:` | Soft block, always |
| `_` | Empty floor |
| `0`–`9` | Player spawn (by player id) |
| `d` / `l` / `g` / `h` | Dog / lion / gorilla / ghost spawn (see `GAME_RULES.md` §6) |

Player spawns must be numbered from `0` without gaps; players beyond the map's spawn count sit the round out, so ship all ten. Spawns and their four neighbours are always cleared to floor (unless they're hard blocks), so nobody starts boxed in.

## Power-ups

`powerups` maps a power-up name to any of these fields:

- `start`: how many every player starts with (default `0`).
- `weight`: relative chance among dropped items (defaults below).
- `forbidden`: never drops, and Random/Jackpot never hand it out (default `false`).

| Name | Default weight | | Name | Default weight |
|---|---|---|---|---|
| `ExtraBomb` | 10 | | `GoldenBoy` | 2 |
| `Flame` | 10 | | `Trigger` | 2 |
| `Skull` | 4 | | `Jelly` | 3 |
| `Kick` | 5 | | `SuperBad` | 2 |
| `Skate` | 8 | | `Random` | 3 |
| `Punch` | 4 | | `Jackpot` | rare roll of its own; weight unused |
| `Grab` | 4 | | | |
| `Spooge` | 3 | | | |

```ron
powerups: {
    Kick: (start: 1),
    Skull: (forbidden: true),
    Trigger: (weight: 6),
},
```
