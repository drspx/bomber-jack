
# Atomic Bomberman Rust Remake — Phased Execution Prompts

Use these prompts sequentially. Complete and test each phase before moving to the next.

---

## Phase 1: Core Grid, Corner-Clipping & Chain-Reaction Prototype

> **Status: Done** (merged, PR #1).

**Command:** *"Read `INIT.md`, `ARCHITECTURE.md`, `GAME_RULES.md`, and `Cargo.toml`. Execute **Phase 1**:"*

- Initialize a Bevy `0.20.1` 2D project with a `17x13` total grid (`15x11` playable interior surrounded by 1-tile `HardBlock` outer walls, `64x64 px` tiles) and a centered orthographic camera.
- Generate a classic arena layout with interior `HardBlock` pillars on even coordinates, spawn-protected L-shaped corners, and ~70% `SoftBlock` fill.
- Implement player movement inside `FixedUpdate` (60Hz) using the `44x44 px` hitbox, `4.5` tiles/sec base speed, and smooth `<= 22 px` corner-clipping lane nudging defined in `GAME_RULES.md`.
- Implement bomb placement (`Space`), bomb passability until the player exits the tile, `2.0s` fuse timers, `0.45s` cross-shaped flame propagation (blocked by `HardBlock`, stopping after destroying `SoftBlock`), and `0.05s` chain-reaction triggers when flames hit other bombs.
- Implement player death when touching active flames and round reset (`R` key).
- Use colored `Sprite::from_color` primitives for now so movement feel can be tested immediately.
- Run `cargo check` and fix all warnings before finishing.

---

## Phase 2: `.SCH` Scheme Loader & Sprite-Sheet Integration

> **Status: Done, with placeholder art.** The scheme loader, atlas rendering and animations are complete and playable. The 4 sheets in `assets/sprites/` are procedural placeholders from `tools/sprites/placeholder_sprites.sh`, because huggingface.co was unreachable when this phase was built. **Open item (deferred):** regenerate the sheets with the FLUX.2 pipeline in `MANIFEST.md` §5. The layout and indices must stay the same, so no code changes should be needed. Known weak spots in the placeholders are stiff walk cycles, flat side poses, faint death-frame smoke and a subtle bomb pulse.

**Command:** *"Read `INIT.md`, `SCH_PARSER_SPEC.md`, `assets/maps/classic.sch`, and `assets/sprites/MANIFEST.md`. Execute **Phase 2**:"*

- **`.SCH` Scheme Loader (`src/gameplay/scheme.rs`):** Implement `SchemeData::from_str` per `SCH_PARSER_SPEC.md`. Load `assets/maps/classic.sch` at startup to build the `17x13` grid, apply `-B` soft-block density, enforce `-S` spawn protection for players `0..9`, and store `-P` power-up weights.
- **Local Asset Generation:** Generate the 4 PNG sprite sheets defined in `assets/sprites/MANIFEST.md` (`arena_classic.png`, `bomber_base.png`, `fx_sheet.png`, `items_sheet.png`) with the local pipeline described there: `mflux-generate-flux2` (FLUX.2, image-edit/reference mode to keep the bomber consistent across frames) in the `AESTHETIC.md` style, `rembg` for transparent backgrounds, and `magick` to crop/resize/stitch frames onto exact `64x64` / `48x48` grid boundaries. Save final sheets as 8-bit RGBA PNGs in `assets/sprites/`; keep intermediates out of git. `tools/sprites/placeholder_sprites.sh` builds ImageMagick-only placeholder sheets with the same layout if the model is unavailable.
- **Bevy Atlas Rendering:** Replace Phase 1's colored rectangles with Bevy `Sprite` + `TextureAtlas` components, adding animation systems for player idle/4-dir walk/death frames, pulsing bombs, and rotated explosion beams/end-caps.
- Run `cargo check` and verify `classic.sch` renders cleanly.

---

## Phase 3: Power-Ups, Bomb Physics & Skull Diseases

> **Status: Done** (branch `phase-3-powerups`). All 13 item kinds drop, render and apply. Bombs have `Stationary`/`Sliding`/`Airborne`/`Carried` states, and all 7 curses work with contagion and curing. There are 2 shared-keyboard players (P1: Arrows + Space bomb + Enter action; P2: WASD + Left Shift bomb + Tab action) plus 2 bots. Interpretations: Jelly, Spooge and Trigger are mutually exclusive (picking one drops the others). Spooge fires when Bomb is pressed again while standing on a bomb. Thrown and punched bombs wrap around the arena edges, and Jelly bombs bounce back when kicked or in a random direction when landing on an occupied tile. Airborne bombs keep their fuse running but only explode once landed. **Open items:** `-P` `override_value` is parsed but not applied. Bots are basic and still die to chain reactions fairly often. There is no HUD for a player's current power-ups.

**Command:** *"Read `INIT.md`, `GAME_RULES.md`, and `SCH_PARSER_SPEC.md`. Execute **Phase 3**:"*

- **Item Drops (`src/gameplay/items.rs`):** Roll a `35%` item drop chance when a `SoftBlock` is destroyed using weighted `-P` probabilities from `SchemeData`. Render with `items_sheet.png`. Give newly spawned items a `0.45s` grace period so the explosion that broke their block doesn't destroy them.
- **All 11 Power-Ups (`GAME_RULES.md` Section 4):**
  - Stackables: **Extra Bomb** (`+1` up to `10`), **Extended Flame** (`+1` up to `10`), **Golden Boy** (flame = `10`), **Skate** (`+0.75` tiles/s up to `9.0`).
  - Bomb Physics States (`Stationary`, `Sliding`, `Airborne`, `Carried`):
    - **Kick:** Walking into a stationary bomb slides it at `8.0` tiles/s; `Action` stops it.
    - **Punch:** Pressing `Action` facing an adjacent bomb launches it `3` tiles forward (`Airborne`, bouncing `+1` tile over occupied tiles).
    - **Blue Hand (Grab):** Pressing `Action` while standing on a bomb picks it up (`Carried`, pausing fuse); pressing `Action` again throws it `4` tiles (`Airborne`).
    - **Jelly:** Sliding/Airborne bombs placed by a Jelly player bounce/deflect off obstacles instead of stopping.
    - **Spooge:** Double-tapping `Bomb` (or `Action` on a bomb) places all remaining bombs in a line ahead.
    - **Trigger:** Bombs wait until `Action` detonates the oldest bomb (overrides Jelly/Spooge).
    - **Random (`?`):** Grants a random power-up or disease.
- **Skull & Super Bad Diseases (`GAME_RULES.md` Section 5):** Implement `12.0s` curses (`1` for Skull, up to `3` for Super Bad Disease): **Poops**, **Constipation**, **Hyper-Speed** (`11.0` tiles/s), **Sloth** (`2.0` tiles/s), **Reverse Controls**, **Short Fuse** (`1.0s`), and **Short Flame** (`1` tile, ignored with Golden Boy). Implement player-to-player **contagion** on overlap and curing on standard power-up pickup.
- **Local Testing:** Add a 2nd local keyboard player (WASD + Left Shift vs Arrows + Space/Enter) and basic AI bots to test chaotic interactions locally.
- Run `cargo check` and fix all warnings.

---

## Phase 4: 10-Player Online Multiplayer (`bevy_renet` + `postcard`)

> **Status: Done** (branch `phase-4-multiplayer`). Modes:
> - `cargo run`: local mode, unchanged.
> - `cargo run -- --server [port]`: authoritative server (default port 5000).
> - `cargo run -- --client <ip[:port]> [--autopilot]`: client.
>
> **Interpretations:**
> - The server window is a spectator with no local player, so all 10 slots can go to clients.
> - The server starts with 4 bot seats. A joining client takes over the first bot seat, or adds a new seat up to 10. A disconnect hands the seat back to a bot.
> - Clients send `ClientInput { dir, bomb_presses, action_presses }` on the unreliable channel. Button presses are wrapping counters, so a lost packet only delays a press.
> - The server sends `Snapshot`s (players + bomb motion) on the unreliable channel. Everything else goes on ReliableOrdered: round start with the full tile/item/bomb state, bomb placed/removed, explosion, block destroyed, item spawned/removed, player died. Late joiners get the full round state.
> - Clients keep a 3-snapshot jitter buffer and interpolate from it.
> - `--autopilot` is a test aid: bot AI drives the client's input over the network.
>
> **Open items:**
> - ~~`shortcut:` there's no lobby or win screen yet.~~ Fixed in Phase 5 (round loop + lobby).
> - There is no client-side prediction, so your own player lags by about 1–3 ticks plus the buffer.
> - The autopilot sees default stats for mirrored players, so it plays worse than server bots. In testing, P1 (an autopilot client) died early in both observed rounds.
> - Snapshots don't carry player stats or power-ups, so clients can't show a power-up HUD yet. Mirrored bombs may have a placeholder owner.
> - ~~The server is a spectator only.~~ Fixed in Phase 5: the host plays as P1 (`--server` keeps that behaviour; 9 seats remain for clients).
> - A client that's killed instead of quitting keeps its seat until the netcode timeout runs out. Late clients take a new seat until then.
> - A keyboard client uses only the P1 bindings (Arrows/Space/Enter), and there's one keyboard player per client.
> - Keyboard play over the network was never driven by real keystrokes (the terminal lacks Accessibility permission). It was only checked by launching it. All networked gameplay checks used `--autopilot`.
> - There's no automated end-to-end network test. Unit tests cover the protocol round-trip, seat assignment, input latching, the jitter buffer and snapshot apply.
> - ~~Clients get no dedicated events for kicks, punches, item pickups or disease infections.~~ Fixed in Phase 5 (`ServerMessage::Sfx`).
> - Encryption is off (renet `Unsecure` auth), which is fine for LAN/localhost only.

**Command:** *"Read `INIT.md`, `ARCHITECTURE.md`, and `Cargo.toml`. Execute **Phase 4**:"*

- Add CLI argument parsing (`--server [port]`, `--client <ip:port>`, or default local/host mode) in `src/main.rs`.
- Define `ClientInput` and `ServerMessage` protocol enums in `src/shared.rs`, serialized with `postcard::to_allocvec` and `postcard::from_bytes`.
- **Authoritative Server (`src/network/server.rs`):** Run the 60Hz `FixedUpdate` simulation using `bevy_renet` (`renet` `2.0.1` + `renet_netcode` `2.0.1`) supporting up to **10 connected players** (`player_id` `0..9`, tinted with 10 distinct colors). Broadcast compact snapshots on `DefaultChannel::Unreliable` and discrete events (bomb placed, block destroyed, item spawned/picked up, explosion, player died) on `DefaultChannel::ReliableOrdered`.
- **Client (`src/network/client.rs`):** Send local movement/bomb/action inputs each tick, interpolate remote player positions smoothly, and trigger local sprite animations and particle effects from server events.
- Run `cargo check` and verify a server + multiple client windows connect and play together over localhost (`127.0.0.1`).

---

## Phase 5: 10-Player Lobby UI, Sudden Death & Audio Polish

> **Status: Done** (branch `phase-5-lobby-polish`). Running:
> - `cargo run`: main menu (Local game / Host a game on a port / Join an `ip[:port]` / Quit).
> - CLI shortcuts skip the menu: `--local`, `--server [port]` or `--client <ip[:port]>`.
> - Test and tuning flags: `--autopilot` (bot AI drives P1 and auto-readies after 5 s in the lobby), `--round-secs N` (N ≥ 10) and `--wins N` (local/server only).
>
> **What was built:**
> - Runtime `AppState { Menu, Lobby, Match }` and `Role { Local, Host, Client }` replace the compile-time `authoritative` flag. Renet server/client resources are inserted and removed at runtime, so Leave returns to the menu.
> - **Lobby** (`src/gameplay/lobby.rs`, `src/ui/lobby.rs`):
>   - Shows up to 10 seats, each with a tinted bomber preview, kind (host/local/network/bot) and ready flag.
>   - The host (or local player) cycles map (every `.sch` in `assets/maps/`), round time (1:00/1:30/2:00/3:00/4:00/5:00), Sudden Death on/off, wins needed (1/2/3/5) and seat count (2–10). Bots fill the empty seats.
>   - Ready with the button or Enter. Once every human is ready, a 3 s countdown starts the match.
>   - The server publishes `ServerMessage::Lobby(LobbyInfo)` whenever the roster or settings change.
> - **Host plays:** "Host a game" / `--server` seats the host as P1 with the P1 keyboard bindings. Clients take the remaining seats.
> - **Round loop** (`src/gameplay/round.rs`), authoritative only:
>   - Owns the round clock, Sudden Death and the outcome.
>   - When everyone remaining dies within 0.15 s of the last death, the round is a draw (no point awarded). Otherwise the last bomber standing wins once that window has passed.
>   - First to N wins takes the match. Next round after 3 s; back to the lobby 6 s after the match is decided.
>   - Replaces the Phase 4 `auto_restart`. Local mode uses the same loop.
> - **Sudden Death:**
>   - At 60 s left, hard walls drop in an inward clockwise spiral starting at the top-left interior cell, one every 0.4 s. Existing pillars are skipped without using a step.
>   - Each drop crushes players, bombs and items on its tile. Clients get `ServerMessage::WallDropped(cell)` and play a falling-wall animation.
>   - Interpretation: Sudden Death never starts in the first 15 s of a round (`SUDDEN_DEATH_GRACE_SECS`), so with 1:00 rounds it starts at 0:45. Without this, the first wall landed on the P1 spawn at t=0 and P1 never won a round in testing.
>   - A HURRY UP banner and the "SUDDEN DEATH" HUD label announce it.
>   - When the clock hits 0:00 with two or more bombers alive, the round is a draw.
> - **HUD and overlay:** Score chips, "first to N" and the round clock on the top bar (the clock comes from `Snapshot.time_left`). Win/draw overlay with the ranked scoreboard, from `ServerMessage::Score(ScoreInfo)`.
> - **Audio** (`src/gameplay/audio.rs`):
>   - `tools/audio/make_sfx.sh` synthesizes 15 placeholder WAVs into `assets/audio/` with ffmpeg `aevalsrc`. No sampled or ripped audio.
>   - The sim pushes `Sfx` events (kick, punch, throw, grab, pickup, disease, wall drop, hurry up) that the server forwards as `ServerMessage::Sfx`. Bomb drop, fuse hiss (a quiet loop per bomb), explosion, death and the round jingle are inferred locally from the existing replicated events.
> - **Camera shake:** Trauma-based and client-side only. Single explosions don't shake; several in quick succession (a chain) add trauma that decays.
> - **Protocol:** `PROTOCOL_ID` bumped to `0xA70B_0005`. New `ClientMessage::Ready` and the `ServerMessage::{Lobby, Score, WallDropped, Sfx}` variants, all with postcard round-trip tests.
>
> **Verification:**
> - The menu was checked by launching `cargo run` and OCR-reading a window screenshot (synthetic clicks and keys are blocked: no Accessibility permission). The menu/lobby flow was driven with CLI shortcuts plus `--autopilot`.
> - Networked run: `cargo run -- --server --autopilot --round-secs 60 --wins 2` plus 2× `cargo run -- --client 127.0.0.1 --autopilot`.
> - Windows were captured with `screencapture -l<id>` every ~2 s through several full lobby → match → round win → match win → lobby cycles. Lobby rosters, ready flags, HUD clocks and overlays matched across all three windows.
> - Per-tile sampling of the screenshots showed identical Sudden Death wall spirals on all windows (±1 wall from the ~0.3 s capture offset). A draw occurred and showed "DRAW!" on every window.
>
> **Open items:**
> - Mouse clicks, text entry and keyboard play in the menu and lobby were never driven by real input (no Accessibility permission). They're only covered by the CLI/autopilot paths above and by unit tests of the setting/roster logic.
> - Long default-length (3:00) matches weren't soak-tested; all networked runs used `--round-secs 60` to reach Sudden Death quickly.
> - The fuse hiss is a fixed-volume loop per bomb. With many bombs it gets louder; there's no mixer or volume setting, and no music or announcer lines.
> - Lobby slots aren't compacted. A client that leaves frees its seat for a bot, and the next joiner reuses the lowest free slot, so colours can shuffle between matches.
> - A client joining mid-match takes over a bot seat (or a new seat) in the running round straight away. This path wasn't exercised in the Phase 5 test runs (clients joined in the lobby).
> - Kicking players from the lobby and changing the host's name or colour aren't supported. Players are named P1–P10.
> - There's no in-match menu or "leave" key. To leave a running match, close the window. Clients that lose the server return to the menu, or exit when they were launched with `--client`.
> - The Phase 1 debug key `R` (restart round, local/host only) is still active in matches. It doesn't award points, but it can interrupt a round in a networked match.
> - The sound effects are deliberately crude placeholders, like the sprites.
> - The Phase 4 open items not marked fixed above still apply (no client-side prediction, no power-up HUD on clients, unencrypted transport, killed clients keep their seat until timeout).

**Command:** *"Read `INIT.md`, `ARCHITECTURE.md`, and `GAME_RULES.md`. Execute **Phase 5**:"*

- **Main Menu & 10-Player Lobby:** Build a clean Bevy UI screen to Host a game, Join by IP:Port, select a `.SCH` map from `assets/maps/`, view connected players (`1..10`) with their Bomber color previews, toggle match rules (round timer, Sudden Death toggle), and ready up.
- **Sudden Death (Hurry Up):** At `60s` remaining in a round, drop `HardBlock` walls in an inward spiral from the outer border every `0.4s`, crushing players/bombs/items in those tiles.
- **Round Loop & Win/Draw Screen:** Track round wins across a best-of-N match, detect the `0.15s` simultaneous-death Draw window, display a scoreboard overlay, and reset cleanly for the next round.
- **Audio & Juice:** Add sound effects (bomb drop, fuse hiss, explosion boom, power-up chime, disease cough, kick/punch thud, death scream) and subtle camera shake on multi-bomb chain explosions.
- Run `cargo check` and `cargo build --release` to verify a clean final build.
