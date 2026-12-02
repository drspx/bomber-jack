# Atomic Bomberman Rust Remake — Master Initialization Guide

Welcome, AI Developer. Before writing any code, read the specification files in this repository in the following order:

1. **`ARCHITECTURE.md`** — Project vision, Bevy `0.20.1` + `bevy_renet` `6.0.0` + `postcard` `1.1` tech stack, directory structure, and 60Hz `FixedUpdate` determinism rules.
2. **`GAME_RULES.md`** — Exact *Atomic Bomberman* (1997) mechanics: `15x11` playable grid (`17x13` with outer border), corner-clipping physics, `2.0s` fuses, `0.05s` chain reactions, all 11 power-ups, and Skull / Super Bad Disease curses.
3. **`SCH_PARSER_SPEC.md`** — Plain-text `.SCH` scheme file syntax (`-V`, `-N`, `-B`, `-R`, `-S`, `-P`) and spawn-protection rules.
4. **`assets/sprites/MANIFEST.md`** — Exact pixel dimensions, frame counts, and atlas indices for the sprite sheets, plus the local generation pipeline (`mflux` FLUX.2 + `rembg` + ImageMagick).
5. **`PROMPTS.md`** — Sequential phase-by-phase execution instructions (`Phase 1` through `Phase 5`).

## Global AI Development Rules

- **Strict Phasing:** Never skip ahead. Complete, compile, and verify the current phase in `PROMPTS.md` before starting the next.
- **Compiler Verification:** Always run `cargo check` (and `cargo clippy` if available) after code changes and resolve all errors and warnings before reporting completion.
- **Keep `main.rs` Clean:** Modularize logic into `src/shared.rs`, `src/gameplay/*`, and `src/network/*` as defined in `ARCHITECTURE.md`.

## Current Status & Handoff Notes

- **Phase 1:** Done. **Phase 2:** Done with placeholder art; the FLUX.2 art pass is deferred (see `PROMPTS.md`). **Phase 3:** Done (see `PROMPTS.md` for interpretations and open items). **Phase 4:** Done (see `PROMPTS.md` for its open items, to be fixed later). **Phase 5:** Next.
- **Code map:** `src/shared.rs` holds constants, `Tile`/`Dir` and `cell_to_world`/`world_to_cell`. `src/gameplay/` contains:
  - `mod.rs`: plugin wiring, `load_scheme`, `start_round` (applies `-P` born-with), `Seats` (`Human`/`Bot`/`Remote` per player slot), `Round`, `SimSet`. `GameplayPlugin { authoritative: false }` (client) only renders.
  - `scheme.rs`: `SchemeData`. `powerups[0..13]` already holds the `-P` weights and born-with/forbid flags.
  - `grid.rs`: `Arena::from_scheme`, explosions as `FlameCell`/`FlamePart`.
  - `player.rs`: `Player` stats and effective speed/range/fuse, per-entity `PlayerInput` (written by `Human` keyboard bindings in `Update` or by bots in `FixedUpdate`), movement.
  - `bomb.rs`: `Bomb` with `BombMotion` (`Stationary`/`Sliding`/`Airborne`/`Carried`), `player_actions` (Bomb/Action buttons), kick, fuses, detonation and item drops.
  - `items.rs`: `Powerup` (ids = `-P` ids = `items_sheet.png` indices), `roll_drop`, `apply_powerup`, `Diseases` (timer, contagion).
  - `bots.rs`: BFS bots that flee blast zones, bomb crates/enemies when an escape exists, and collect items.
  - `sprites.rs`: `SpriteAssets` atlas handles (incl. the 48x48 `items_sheet.png`) plus the animation systems. Diseased players flash green.
- **Network:** The protocol types (`ClientInput`, `ServerMessage`, `Snapshot`) and `encode`/`decode` are in `src/shared.rs`. `src/network/mod.rs` parses the CLI into `NetMode`.
  - `server.rs`: seat claiming, maps `ClientInput` onto `Remote` → `PlayerInput` before `SimSet`, and diffs state into events after it.
  - `client.rs`: mirrors the world from events, plus a snapshot jitter buffer.
  - Net ids are the server's `Entity::to_bits()`.
- **Simulation:** Runs in `FixedUpdate` at 60 Hz. Player transforms are interpolated in `Update` from `SimPos { prev, cur }`, and bomb transforms from `Bomb { prev, pos }`.
- **Running:** Start the game with `cargo run`. The bare `target/debug` binary fails because of Bevy `dynamic_linking`. Multiplayer: `cargo run -- --server [port]` and `cargo run -- --client 127.0.0.1:5000 [--autopilot]`.
- **Checks:** Keep `cargo clippy --all-targets`, `cargo fmt --check` and `cargo test` clean.
- **Sprite sheets:** Must be 8-bit RGBA (`magick ... -depth 8 PNG32:out.png`). 16-bit PNGs load as linear textures and look washed out.
- **Flame rotation:** Bevy rotation is counter-clockwise, and the flame tip art points right.
- **Git:** This is a personal repo. Commit with the repo-local identity `drspx <76571284+drspx@users.noreply.github.com>`, never a work email. Work on a branch per phase (`phase-N-...`) and open a PR into `master`.
