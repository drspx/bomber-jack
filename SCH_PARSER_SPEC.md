
# Atomic Bomberman — `.SCH` Scheme File Format & Parser Spec

## 1. Overview
Original *Atomic Bomberman* arenas are stored as plain-text `.SCH` files using line-prefixed commands (`-V`, `-N`, `-B`, `-R`, `-S`, `-P`). Lines starting with `;` or `#` (outside `-R` grid strings) and blank lines are comments and must be ignored.

## 2. File Syntax & Commands
- **`-V,<version>`**: Format version (typically `2`). Ignore or validate `>= 1`.
- **`-N,<name>`**: Human-readable scheme name (e.g., `-N,Classic Green`).
- **`-B,<density>`**: Soft-block fill percentage (`0` to `100`) applied to `.` (random/optional brick) tiles.
- **`-R,<row_index>,<15_char_string>`**: Defines row `0` through `10` (top-to-bottom) of the `15x11` inner playable arena.
  - `#` = Solid Pillar (`HardBlock`)
  - `.` = Candidate Soft Block (`SoftBlock` spawned with probability `-B%`, unless protected by a player spawn)
  - `:` = Guaranteed Soft Block (`SoftBlock` always spawns unless protected by a player spawn)
  - ` ` (space) or `_` = Empty Floor (`Floor`)
- **`-S,<player_id>,<x>,<y>,<team>`**: Defines spawn coordinates (`x` in `0..14`, `y` in `0..10`) for player `0` through `9`.
  - **Spawn Protection Rule:** Every tile at `(x, y)` and its 4 orthogonal neighbors `(x±1, y)`, `(x, y±1)` (if not a `#` Solid Pillar) MUST be forced to `Floor` after `-R` generation so no player spawns boxed in.
- **`-T,<theme>`** *(Bomber Jack extension)*: Arena tileset, loaded from `assets/sprites/arena_<theme>.png`. Built-in themes: `classic` (default), `park`, `ice`, `lava`, `keg`, `track`, `jungle`. Names are letters, digits and `_` only (case-insensitive); unknown themes fall back to `classic` with a warning.
- **`-D,<x>,<y>`** *(Bomber Jack extension, repeatable)*: Dog spawn in interior coordinates (same ranges as `-S`). Dog spawns get the same spawn protection as players. Dogs chase players within 5 tiles and bite (2 s stun); grounded bombs block them, and flames or a Sudden Death wall kill them.
- **`-L,<x>,<y>`** *(Bomber Jack extension, repeatable)*: Lion spawn, same rules as `-D`. Lions chase players within 6 tiles and **kill** on contact.
- **`-G,<x>,<y>`** *(Bomber Jack extension, repeatable)*: Gorilla spawn, same rules as `-D`. Gorillas chase within 5 tiles, can climb onto and walk across soft blocks, and punch (2 s stun) from up to 56 px.
- **`-E,<percent>`** *(Bomber Jack extension)*: Percentage (`0` to `100`, default `0`) of generated soft blocks (from `.` or `:`) that are **explosive**. When a flame destroys one, it explodes with range `2` from its own tile. That flame can destroy more blocks and set off other explosive blocks in the same tick. Explosive blocks drop items like normal soft blocks.
- **`-P,<powerup_id>,<born_with>,<override_value>,<forbid>,<weight>`**: Configures power-ups:
  - `powerup_id` (`0..13`):
    - `0` = Extra Bomb
    - `1` = Extended Flame
    - `2` = Skull / Disease
    - `3` = Kick
    - `4` = Skate
    - `5` = Punch (Boxing Glove)
    - `6` = Blue Hand (Grab)
    - `7` = Spooge (Line Bomb)
    - `8` = Golden Boy (Full Fire)
    - `9` = Trigger (Remote Control)
    - `10` = Jelly (Rubber Bomb)
    - `11` = Super Bad Disease
    - `12` = Random (`?`)
    - `13` = Jackpot (golden star, Bomber Jack extension): its `weight` is ignored. `1%` of item drops are a Jackpot unless it is forbidden.
  - `born_with` (`u8`): Number of this power-up every player starts the round with.
  - `override_value` (`i8`): If `>= 0`, overrides the default cap/count; `-1` uses default.
  - `forbid` (`0` or `1`): If `1`, item never drops from soft blocks.
  - `weight` (`u32`): Relative spawn weight when a soft block drops an item.

## 3. Outer Border Wrapping
- The `.SCH` `-R` rows define the **`15x11` playable interior**.
- The parser must wrap this `15x11` grid inside a 1-tile perimeter of `HardBlock` walls to produce the full **`17x13` world grid** (shifting interior coordinates by `+1` on both X and Y).

## 4. Rust Data Structures (`src/gameplay/scheme.rs`)
Implement a `SchemeData` struct implementing `Default` (falling back to the standard Classic layout if no `.SCH` file is loaded) and `SchemeData::from_str(contents: &str) -> Result<Self, String>`.
