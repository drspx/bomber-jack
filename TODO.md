# TODO

Known gaps and planned work. Remove an item once it's fixed.

## Art and audio

- Replace the placeholder sprite sheets with the FLUX.2 pipeline in `assets/sprites/MANIFEST.md` §5. Keep the layout and indices, so no code changes are needed. Weak spots in the placeholders: stiff walk cycles, flat side poses, faint death-frame smoke and a subtle bomb pulse.
- Replace the crude placeholder sound effects. There's no music and there are no announcer lines.
- The fuse hiss is a fixed-volume loop per bomb, so many bombs get loud. There's no mixer or volume setting.

## Networking

- No client-side prediction: your own Bomber lags 1–3 ticks plus the jitter buffer (deliberate for now, see `ARCHITECTURE.md`).
- Snapshots don't carry Bomber stats or Power-ups, so Clients can't show a power-up HUD, Autopilot on a Client sees default stats for mirrored Bombers (and plays worse than Host bots), and mirrored bombs may have a placeholder owner.
- A Client that's killed instead of quitting keeps its Seat until the netcode timeout. Late joiners take a new Seat until then.
- Each Client supports one keyboard player, using the P1 bindings only.
- Joining mid-match (taking over a Bot Seat in a running Round) is untested.
- No automated end-to-end network test. Unit tests cover protocol round-trips, seat assignment, input latching, the jitter buffer and snapshot apply.
- Encryption is off (renet `Unsecure` auth): LAN/localhost only.

## Lobby and match flow

- Seats aren't compacted: a leaving Client frees its Seat for a Bot and the next joiner reuses the lowest free slot, so colours can shuffle between Matches.
- No kicking players from the Lobby, and no custom names or colours (players are P1–P10).
- No in-match menu or leave key; close the window to leave. Clients that lose the Host return to the menu (or exit if launched with `--client`).
- The pause-menu "Restart round" button (local/Host only) is still active and can interrupt a networked Round. It doesn't award points.

## Gameplay

- Bots are basic and still die to Chain Reactions fairly often.
- No local HUD for a Bomber's current Power-ups either.

## Testing

- Menu and Lobby mouse clicks, text entry and real keyboard play have never been driven by real input (no Accessibility permission); only the CLI/Autopilot paths and unit tests cover them.
- Default-length (3:00) Matches haven't been soak-tested; networked runs used `--round-secs 60`.
