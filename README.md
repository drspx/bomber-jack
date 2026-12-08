# Bomber Jack

A fast-paced, up-to-10-player online party game inspired by *Atomic Bomberman* (1997), built in Rust with [Bevy](https://bevyengine.org/) 0.20 and [renet](https://github.com/lucaspoffo/renet) networking.

Drop bombs, chain explosions, grab power-ups (kick, punch, throw, remote bombs…), dodge diseases, and be the last bomber standing.

## Features

- Arenas of any size, defined in simple [RON map files](MAPS.md)
- Local play (2 players on one keyboard) plus bots
- Online client/server multiplayer for up to 10 players over UDP
- Lobby with ready-up, bot seat filling and host-configurable settings
- 11 power-ups, Skull diseases, Sudden Death spiral, best-of-N matches

## Download

Prebuilt builds for **Linux x86_64**, **macOS Apple Silicon** and **Windows x86_64** are attached to each [GitHub release](https://github.com/drspx/bomber-jack/releases). CI artifacts are also available for every push. Extract the archive and run `bomber-jack` (or `bomber-jack.exe`). Keep the `assets/` folder next to the binary.

- **macOS:** the binary is unsigned, so run `xattr -dr com.apple.quarantine bomber-jack-macos-arm64` before launching it the first time.
- **Linux:** needs ALSA, udev, Vulkan and Wayland/X11 runtime libraries (present on most desktops).

## Running from source

Requires a recent stable Rust toolchain (edition 2024). A Nix flake dev shell is also provided (`nix develop`).

```sh
cargo run                                   # main menu
cargo run -- --local                        # local match, skip the menu
cargo run -- --server [port]                # host (default port 5000)
cargo run -- --client 127.0.0.1:5000        # join a host
```

Extra flags: `--autopilot` (bot drives your player), `--round-secs N`, `--wins N`.

> Use `cargo run` rather than the bare `target/debug` binary. The default `dev` feature enables Bevy's `dynamic_linking`, which needs Cargo to set up the library path. For a self-contained binary, run `cargo build --release --no-default-features`.

## Controls

| | Move | Bomb | Action |
|---|---|---|---|
| Player 1 | Arrows | Space | Enter |
| Player 2 | WASD | Left Shift | Tab |

The menu and lobby are fully keyboard-driven: Up/Down move the highlighted item, Enter selects it, and typing edits the highlighted text field (Tab switches fields). In the lobby, focus starts on Ready, Left/Right cycle the highlighted setting (host only), and Esc leaves. Local games are single-player by default (P1 plus bots); Player 2 joins or leaves by pressing Left Shift in the lobby and is never needed for the countdown.

## Maps

Pick a map in the lobby. All `.ron` files in `assets/maps/` are listed:

- **Classic Arena**: the original hard-block grid.
- **Dog Park**: open lawn with two dogs that chase and bite (2 s stun). Block them with bombs or blow them up.
- **Gladiator Arena**: a completely open sand pit with eight lions on the hunt; no soft blocks and no cover. Every bomber enters with a golden Jackpot.
- **Ghost Maze**: a Pac-Man style maze of neon corridors. Four ghosts glide around the middle and gobble anyone they catch (instant kill); bombs block them and flames destroy them.
- **Jungle Ruins**: overgrown temple ruins with soft-block clusters. A lion hunts the clearing and eats anyone it catches; two gorillas climb over the soft blocks and punch (2 s stun). Bombs and flames work on both.
- **Frozen Lake**: ice rink with an open middle; everyone starts with Kick.
- **Lava Forge**: tight furnace corridors; everyone starts with an extra Flame.
- **Powder Keg**: gunpowder warehouse packed with soft blocks; about a third are explosive blocks. They blow up with range 2 when hit and can chain.
- **Speedway**: race track with long open straights; everyone starts with 3 Skates.

To make your own, copy one and see [`MAPS.md`](MAPS.md) for the format.

## Development

```sh
cargo test
cargo clippy --all-targets
cargo fmt --check
```

CI (`.github/workflows/build.yml`) runs these checks and builds all three platforms. Pushing a `v*` tag publishes a GitHub release with the archives.

See [`ARCHITECTURE.md`](ARCHITECTURE.md) for the code map, [`GAME_RULES.md`](GAME_RULES.md) and [`MAPS.md`](MAPS.md) for the design specs, [`GLOSSARY.md`](GLOSSARY.md) for the domain terms and [`TODO.md`](TODO.md) for known gaps. AI agents start at [`AGENTS.md`](AGENTS.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Bomber Jack is an independent fan project. It is not affiliated with or endorsed by the owners of *Atomic Bomberman* or *Bomberman*, and it ships no original game assets.
