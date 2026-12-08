# AGENTS.md

Bomber Jack: an *Atomic Bomberman*-style party game in Rust (Bevy 0.20, bevy_renet, postcard). Read before changing:

- **Domain terms:** `GLOSSARY.md`. Use its words in code, docs and commits.
- **Gameplay mechanics** (timings, power-ups, diseases, animals, win rules): `GAME_RULES.md`, before touching any of them.
- **Map format:** `MAPS.md`.
- **Code layout, runtime model and deliberate choices:** `ARCHITECTURE.md`.
- **Sprite sheet layout and generation:** `assets/sprites/MANIFEST.md`.
- **Known gaps and planned work:** `TODO.md`. Strike or remove an item when you fix it.

## Checks

CI runs these; keep them clean before reporting done:

```sh
cargo fmt --check
cargo clippy --all-targets --no-default-features -- -D warnings
cargo test --no-default-features
cargo build --release --locked --no-default-features
```

## Running

Use `cargo run`, never the bare `target/debug` binary: the default `dev` feature enables Bevy `dynamic_linking`, which needs Cargo's library path. CLI flags are listed in `README.md`.

## Rules

- Gameplay systems run in `FixedUpdate` and are gated by the `authoritative()` run condition, so local and networked games behave the same and Clients never mutate game state.
- Any change to a protocol type in `src/shared.rs` bumps `PROTOCOL_ID` and gets a postcard round-trip test.
- Sprite sheets are 8-bit RGBA (`magick ... -depth 8 PNG32:out.png`). 16-bit PNGs load as linear textures and look washed out.
- Bevy rotation is counter-clockwise; the flame tip art points right.
- Regenerate placeholder SFX with `tools/audio/make_sfx.sh [name...]` (needs ffmpeg) and placeholder sprites with `tools/sprites/placeholder_sprites.sh`.

## Visual verification

Synthetic keys and clicks are blocked (the terminal has no Accessibility permission). Drive the game with CLI flags and `--autopilot` instead, e.g. `cargo run -- --server --autopilot --round-secs 60 --wins 2` plus `cargo run -- --client 127.0.0.1 --autopilot` clients. To capture a window:

1. Find its id with a Swift `CGWindowListCopyWindowInfo` snippet (owner `bomber-jack`, title starting with `Bomber Jack`).
2. Bring it to the front with `NSRunningApplication(processIdentifier:).activate`, then run `screencapture -x -o -l<id>`.
3. If images can't be viewed directly, read them with a Swift Vision (`VNRecognizeTextRequest`) OCR snippet, or sample per-tile colours. The Classic arena is 17×13 tiles of 56 px below a 32 px title bar, ×2 on Retina displays.

The server logs `Round over: …` for every outcome, which is a good capture trigger.

## Git

Personal repo: commit as `drspx <76571284+drspx@users.noreply.github.com>` (repo-local identity), never a work email. Work on a feature branch and open a PR into `master`; pushing a `v*` tag publishes a release.
