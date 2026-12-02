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

- **Phase 1:** Done. **Phase 2:** Done with placeholder art; the FLUX.2 art pass is deferred (see `PROMPTS.md`). **Phase 3:** Next.
- **Code map:** `src/shared.rs` holds constants, `Tile`/`Dir` and `cell_to_world`/`world_to_cell`. `src/gameplay/` contains:
  - `mod.rs`: plugin wiring, `load_scheme`, `start_round`, `LOCAL_PLAYERS`.
  - `scheme.rs`: `SchemeData`. `powerups[0..13]` already holds the `-P` weights and born-with/forbid flags.
  - `grid.rs`: `Arena::from_scheme`, explosions as `FlameCell`/`FlamePart`.
  - `player.rs`, `bomb.rs`: movement and bomb simulation.
  - `sprites.rs`: `SpriteAssets` atlas handles plus the animation systems. Add the `items_sheet.png` atlas here (48x48, 13x1, index = powerup id).
- **Simulation:** Runs in `FixedUpdate` at 60 Hz. Player transforms are interpolated in `Update` from `SimPos { prev, cur }`.
- **Running:** Start the game with `cargo run`. The bare `target/debug` binary fails because of Bevy `dynamic_linking`.
- **Checks:** Keep `cargo clippy --all-targets`, `cargo fmt --check` and `cargo test` clean.
- **Sprite sheets:** Must be 8-bit RGBA (`magick ... -depth 8 PNG32:out.png`). 16-bit PNGs load as linear textures and look washed out.
- **Flame rotation:** Bevy rotation is counter-clockwise, and the flame tip art points right.
- **Git:** This is a personal repo. Commit with the repo-local identity `drspx <76571284+drspx@users.noreply.github.com>`, never a work email. Work on a branch per phase (`phase-N-...`) and open a PR into `master`.
