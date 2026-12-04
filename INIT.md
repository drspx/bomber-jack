# Atomic Bomberman Rust Remake — Master Initialization Guide

Welcome, AI Developer. Before writing any code, read the specification files in this repository in the following order:

1. **`ARCHITECTURE.md`** — Project vision, Bevy `0.20.1` + `bevy_renet` `6.0.0` + `postcard` `1.1` tech stack, directory structure, and 60Hz `FixedUpdate` determinism rules.
2. **`GAME_RULES.md`** — Exact *Atomic Bomberman* (1997) mechanics: `15x11` classic grid (`17x13` with outer border; maps can set any size), corner-clipping physics, `2.0s` fuses, `0.05s` chain reactions, all 11 power-ups, and Skull / Super Bad Disease curses.
3. **`MAPS.md`** — RON map file format: layout legend, spawns, animals, power-up overrides.
4. **`assets/sprites/MANIFEST.md`** — Exact pixel dimensions, frame counts, and atlas indices for the sprite sheets, plus the local generation pipeline (`mflux` FLUX.2 + `rembg` + ImageMagick).
5. **`PROMPTS.md`** — Sequential phase-by-phase execution instructions (`Phase 1` through `Phase 5`).

## Global AI Development Rules

- **Strict Phasing:** Never skip ahead. Complete, compile, and verify the current phase in `PROMPTS.md` before starting the next.
- **Compiler Verification:** Always run `cargo check` (and `cargo clippy` if available) after code changes and resolve all errors and warnings before reporting completion.
- **Keep `main.rs` Clean:** Modularize logic into `src/shared.rs`, `src/gameplay/*`, and `src/network/*` as defined in `ARCHITECTURE.md`.

## Current Status & Handoff Notes

- **Phase 1:** Done. **Phase 2:** Done with placeholder art; the FLUX.2 art pass is deferred (see `PROMPTS.md`). **Phase 3:** Done (see `PROMPTS.md` for interpretations and open items). **Phase 4:** Done (see `PROMPTS.md` for its open items, to be fixed later). **Phase 5:** Done (lobby, Sudden Death, round loop, audio; see `PROMPTS.md` for interpretations and open items). All listed phases are complete; the remaining work is the open items.
- **Code map:** `src/shared.rs` holds constants, `Tile`/`Dir` and `cell_to_world`/`world_to_cell`. `src/gameplay/` contains:
  - `mod.rs`: plugin wiring, `AppState { Menu, Lobby, Match }`, `Role { Local, Host, Client }` (the `authoritative()` run condition gates the sim), `load_map`, `start_round` (applies power-up `start` counts), `Seats` (`Human`/`Bot`/`Remote` per player slot), `Round`, `SimSet`.
  - `round.rs`: round clock, Sudden Death spiral, 0.15 s draw window, `Scoreboard` (best-of-N), round/match transitions.
  - `lobby.rs`: `LobbyState` (ready set, countdown), bot seat filling, `LobbyInfo` publishing, map listing.
  - `audio.rs`: `SfxQueue`/`Sfx` → sound playback (WAVs from `tools/audio/make_sfx.sh`), inferred sounds, camera shake.
  - `map.rs`: `MapData` parsed from RON. `powerups[0..13]` holds each power-up's start count, weight and forbidden flag.
  - `grid.rs`: `Arena::from_map` (size comes from the map), explosions as `FlameCell`/`FlamePart`.
  - `player.rs`: `Player` stats and effective speed/range/fuse, per-entity `PlayerInput` (written by `Human` keyboard bindings in `Update` or by bots in `FixedUpdate`), movement.
  - `bomb.rs`: `Bomb` with `BombMotion` (`Stationary`/`Sliding`/`Airborne`/`Carried`), `player_actions` (Bomb/Action buttons), kick, fuses, detonation and item drops.
  - `items.rs`: `Powerup` (ids = `items_sheet.png` indices; maps use the variant names), `roll_drop`, `apply_powerup`, `Diseases` (timer, contagion).
  - `bots.rs`: BFS bots that flee blast zones (and animals), bomb crates/enemies when an escape exists, and collect items.
  - `animal.rs`: `Animal` hazards (`Species` Dog/Lion/Gorilla) from `d`/`l`/`g` map layout cells: tile-to-tile chase/wander; dogs bite and gorillas punch (set `Player::stun`), lions kill (insert `Dead`); gorillas can walk on soft blocks (`lift` for the jump). Die in flames or under a Sudden Death wall. Synced to clients as `Snapshot::animals`.
  - `sprites.rs`: `SpriteAssets` atlas handles (incl. the 48x48 `items_sheet.png`) plus the animation systems. The arena tileset follows the map's `theme` (`SpriteAssets::use_theme`; clients get it in `RoundStart`). Diseased players flash green; stunned ones wobble.
- **UI:** `src/ui/` (`menu.rs`, `lobby.rs`, `hud.rs`) is Bevy UI rebuilt from resources on change; buttons emit a `UiAction` event handled in `ui/mod.rs`.
- **Network:** The protocol types (`ClientInput`, `ServerMessage`, `Snapshot`) and `encode`/`decode` are in `src/shared.rs`. `src/network/mod.rs` parses the CLI into `Launch`/`NetMode` and starts local/host/client sessions at runtime (renet resources are inserted on Host/Join and removed on Leave).
  - `server.rs`: seat claiming, maps `ClientInput` onto `Remote` → `PlayerInput` before `SimSet`, and diffs state into events after it.
  - `client.rs`: mirrors the world from events, plus a snapshot jitter buffer.
  - Net ids are the server's `Entity::to_bits()`.
- **Simulation:** Runs in `FixedUpdate` at 60 Hz. Player transforms are interpolated in `Update` from `SimPos { prev, cur }`, and bomb transforms from `Bomb { prev, pos }`.
- **Running:** Start the game with `cargo run` (main menu). The bare `target/debug` binary fails because of Bevy `dynamic_linking` (enabled by the default `dev` feature; release/CI builds use `--no-default-features`). Shortcuts that skip the menu: `cargo run -- --local`, `cargo run -- --server [port]`, `cargo run -- --client 127.0.0.1:5000`. Test/tuning flags: `--autopilot`, `--round-secs N`, `--wins N`.
- **Audio:** Regenerate the placeholder SFX with `tools/audio/make_sfx.sh [name...]` (needs ffmpeg; names limit it to those sounds).
- **Controls:**
  - In play: P1 uses Arrows/Space/Enter, P2 uses WASD/LShift/Tab.
  - Menu: click the buttons. Click a field (or press Tab to switch fields) to type a port or address. Enter hosts or joins from the focused field, Esc unfocuses.
  - Lobby: Enter toggles ready, Esc leaves. Local only: Left Shift seats/unseats P2 (slot 1), otherwise a bot. The host changes settings by clicking them.
  - Match: `R` restarts the current round. It's a debug key that works on the local/host side only, and doesn't change the score.
- **Visual verification without Accessibility permission:** Synthetic keys and clicks are blocked. Drive the game with CLI flags + `--autopilot` instead, e.g. `--server --autopilot --round-secs 60 --wins 2` plus `--client 127.0.0.1 --autopilot` clients. To capture a window:
  - Find its id with a Swift `CGWindowListCopyWindowInfo` snippet (owner `bomber-jack`, title starting with `Bomber Jack`).
  - Bring it to the front with `NSRunningApplication(processIdentifier:).activate`, then run `screencapture -x -o -l<id>`.
  - If images can't be viewed directly, read them with a Swift Vision (`VNRecognizeTextRequest`) OCR snippet, or sample per-tile colours. The arena is 17×13 tiles of 56 px below a 32 px title bar, ×2 on Retina displays.
  - The server logs `Round over: …` for every outcome, which is useful for triggering captures.
- **Checks:** Keep `cargo clippy --all-targets`, `cargo fmt --check`, `cargo test` and `cargo build --release` clean.
- **Sprite sheets:** Must be 8-bit RGBA (`magick ... -depth 8 PNG32:out.png`). 16-bit PNGs load as linear textures and look washed out.
- **Flame rotation:** Bevy rotation is counter-clockwise, and the flame tip art points right.
- **Git:** This is a personal repo. Commit with the repo-local identity `drspx <76571284+drspx@users.noreply.github.com>`, never a work email. Work on a branch per phase (`phase-N-...`) and open a PR into `master`.
