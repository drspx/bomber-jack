# Atomic Bomberman Rust Remake — Master Initialization Guide

Welcome, AI Developer. Before writing any code, read the specification files in this repository in the following order:

1. **`ARCHITECTURE.md`** — Project vision, Bevy `0.20.1` + `bevy_renet` `6.0.0` + `postcard` `1.1` tech stack, directory structure, and 60Hz `FixedUpdate` determinism rules.
2. **`GAME_RULES.md`** — Exact *Atomic Bomberman* (1997) mechanics: `15x11` playable grid (`17x13` with outer border), corner-clipping physics, `2.0s` fuses, `0.05s` chain reactions, all 11 power-ups, and Skull / Super Bad Disease curses.
3. **`SCH_PARSER_SPEC.md`** — Plain-text `.SCH` scheme file syntax (`-V`, `-N`, `-B`, `-R`, `-S`, `-P`) and spawn-protection rules.
4. **`assets/sprites/MANIFEST.md`** — Exact pixel dimensions, frame counts, and atlas indices for Artcraft MCP sprite sheets.
5. **`PROMPTS.md`** — Sequential phase-by-phase execution instructions (`Phase 1` through `Phase 5`).

## Global AI Development Rules

- **Strict Phasing:** Never skip ahead. Complete, compile, and verify the current phase in `PROMPTS.md` before starting the next.
- **Compiler Verification:** Always run `cargo check` (and `cargo clippy` if available) after code changes and resolve all errors and warnings before reporting completion.
- **Keep `main.rs` Clean:** Modularize logic into `src/shared.rs`, `src/gameplay/*`, and `src/network/*` as defined in `ARCHITECTURE.md`.
