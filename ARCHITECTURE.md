
# Atomic Bomberman Rust Remake — Architecture & AI Blueprint

## 1. Project Vision

A fast-paced, 10-player online multiplayer party game inspired by *Atomic Bomberman* (1997).

- **Priority:** Snappy "game feel" (corner-sliding, fast movement, chain reactions) and reliable 10-player online matches.
- **Security Model:** Trusted host/server model. Anti-cheat packet hardening is NOT required; simplicity and stability take priority.
- **Asset Pipeline:** Sprites and animations are generated locally (FLUX.2 via `mflux` on Apple Silicon, `rembg` for transparency, ImageMagick for stitching; see `assets/sprites/MANIFEST.md`) and loaded as fixed-grid PNG texture atlases. Arenas support both procedural generation and original plain-text `.SCH` scheme files.

## 2. Tech Stack

- **Language:** Rust (2024 Edition)
- **Engine:** Bevy `0.20.1` (2D Orthographic camera, `FixedUpdate` at 60Hz for deterministic grid physics)
- **Networking:** `bevy_renet` `6.0.0` (`renet` `2.0.1` + `renet_netcode` `2.0.1`) over UDP
- **Serialization:** `postcard` `1.1` with `alloc` (network packets), `serde_json` `1.0` (sprite atlases & settings)
- **Randomness:** `rand` `0.10.4` (use `rand::rng()` and `.random_range()`)

## 3. Directory Structure

```text
├── Cargo.toml
├── ARCHITECTURE.md
├── GAME_RULES.md
├── assets/
│   ├── sprites/        # PNG sprite sheets (fixed grids, see MANIFEST.md)
│   ├── maps/           # Plain-text .SCH arena scheme files
│   └── audio/          # Sound effects & announcer voice lines
└── src/
    ├── main.rs         # App entry, CLI flags (--server / --client), Bevy plugins
    ├── shared.rs       # Network protocol structs, grid constants, tile/item enums
    ├── gameplay/
    │   ├── mod.rs
    │   ├── grid.rs     # 17x13 arena grid (15x11 playable) built from a scheme, explosion propagation
    │   ├── scheme.rs   # .SCH parser (SchemeData: blocks, spawns, -B density, -P power-up rules)
    │   ├── sprites.rs  # Texture-atlas handles & sprite animation systems
    │   ├── player.rs   # Movement, corner-clipping physics, player state
    │   ├── bomb.rs     # Bomb timers, chain reactions, kick/punch/grab/jelly/spooge/trigger
    │   ├── items.rs    # Power-ups & Skull/Super Bad Disease state machine
    │   └── bots.rs     # Basic local AI bots (testing aid)
    └── network/
        ├── mod.rs
        ├── server.rs   # Authoritative 60Hz simulation & state broadcast (up to 10 clients)
        └── client.rs   # Input transmission & entity interpolation/rendering
tools/
└── sprites/            # Sprite-sheet generation scripts (placeholder_sprites.sh)
```

## 4. Core Gameplay Constants & Mechanics

- **Grid Dimensions:** `17 columns x 13 rows` total (`15x11` playable interior surrounded by a 1-tile outer wall). Tile size: `64.0 x 64.0` pixels.
- **Corner-Clipping (Crucial):** Player hitbox is `44x44 px`. If moving into a Solid Pillar or Bomb while offset by `<= 22 px` from the open lane center, automatically slide the player smoothly into the open lane at full movement speed.
- **Bomb Chain Reactions:** When a bomb's flame hits another active bomb, trigger the second bomb after a `0.05s` cascade delay rather than waiting for its full fuse.
- **10-Player Support:** Spawn points defined per scheme (`0` through `9`). Distinct color tints applied to the base Bomber sprite per player ID (`0..10`).

## 5. Phased Implementation Plan (Strict Order)

- **Phase 1 (Done):** Local single-player/shared-keyboard prototype. Colored primitives (`Sprite::from_color`), `17x13` total (`15x11` playable) grid, smooth corner-clipping movement, bomb placement, destructible soft blocks, and chain-reaction explosions.
- **Phase 2 (Done, placeholder art):** Local sprite-sheet generation & `.SCH` map loader. Replace colored primitives with sprite sheets, directional walk cycles, pulsing bombs, and explosion animations. Parse plain-text `.SCH` map files from `assets/maps/`. Sheets are currently procedural ImageMagick placeholders; the FLUX.2 art pass is deferred (see `assets/sprites/MANIFEST.md` §5).
- **Phase 3 (Done):** Full Power-Up & Disease system per `GAME_RULES.md`: Extra Bomb, Extended Flame, Golden Boy, Skate, Kick, Punch, Blue Hand (Grab), Jelly, Spooge, Trigger, Random (`?`), and Skull / Super Bad Diseases.
- **Phase 4 (Done):** 10-Player Multiplayer via `bevy_renet` + `postcard`. Authoritative spectator server (`cargo run -- --server [port]`, bots fill empty seats) and client mode (`cargo run -- --client <ip[:port]>`). Syncs player positions/state, bomb spawns and motion, tile destructions, item spawns/pickups, explosions, and deaths.
- **Phase 5 (Next):** Lobby UI (up to 10 players), match settings toggles, Sudden Death wall drops, win/draw screens, and sound effects.

## 6. Rules for the AI Developer

1. Always read `GAME_RULES.md` alongside this file before implementing any gameplay mechanic.
2. Always run `cargo check` after modifying files and fix all compiler errors/warnings before finishing a task.
3. Keep physics and bomb timers inside `FixedUpdate` (60Hz) so single-player and multiplayer simulations behave identically.
4. Serialize network messages with `postcard::to_allocvec` and `postcard::from_bytes`. Use `DefaultChannel::Unreliable` for frequent position updates and `DefaultChannel::ReliableOrdered` for discrete events (bomb placed, block destroyed, item picked up, player died).
