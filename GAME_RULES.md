
# Atomic Bomberman — Exact Gameplay Rules & Mechanics Spec

## 1. Arena & Grid Rules

- **Playable Inner Grid:** set by the map; Classic is `15 columns x 11 rows` (resulting in `17 columns x 13 rows` total when including the 1-tile outer border walls).
- **Layout Pattern:** Outer border is all Hard Blocks (`HardBlock`). Interior even coordinates `(2,2), (4,2)...` are Hard Blocks.
- **Spawn Protection:** The 3 tiles forming an L-shape around every player spawn point (`0..9`) MUST remain empty floor at match start so players cannot trap themselves on frame 1.
- **Soft Blocks:** Randomly fill ~70% of remaining non-protected floor tiles (or load exact layouts from map files, see `MAPS.md`).

## 2. Movement & Collision ("Game Feel")

- **Tile Size:** `64.0 x 64.0` pixels.
- **Base Speed:** `4.5` tiles/second (`288 px/s`). Each Skate power-up adds `+0.75` tiles/second (capped at `9.0` tiles/second). *Note: Tunable in `shared.rs` to match original 1997 PC speed.*
- **Hitbox:** Player collision box is smaller than a full tile (`44x44 px` inside a `64x64 px` grid) to prevent snagging.
- **Corner-Clipping:** If moving into a Hard Block or Bomb while offset by `<= 22 px` from the open lane center, slide the player smoothly into the open lane at full movement speed.
- **Bomb Passability:** When a player drops a bomb on their current tile, they can walk out of that tile freely. Once they fully leave the tile, the bomb becomes solid to them.

## 3. Bombs & Explosions

- **Fuse Time:** `2.0` seconds from placement to detonation.
- **Flame Duration:** `0.45` seconds active hitbox.
- **Propagation:** Expands outward in 4 cardinal directions up to `flame_range` tiles:
  - **Stops immediately** upon hitting a Hard Block (`HardBlock`).
  - **Destroys and stops** upon hitting a Soft Block (`SoftBlock`) — does NOT pierce through to blocks behind it.
  - **Explosive blocks** (Bomber Jack extension, maps with `explosive_chance`): soft blocks that explode with range `2` when destroyed, which can chain into other explosive blocks.
  - **Destroys** uncollected power-ups lying on the floor (unless configured as indestructible in match rules).
  - **Triggers** any other bomb hit by the flame after a `0.05s` chain-reaction delay.
- **Sudden Death (Hurry Up):** At `60 seconds` remaining in a match, Hard Blocks drop from the sky in a spiral inward from the outer edges, crushing anything in their path.

## 4. Power-Ups (Dropped from Destroyed Soft Blocks)

When a Soft Block is destroyed, it has a `35%` chance to spawn an item based on weighted probabilities:

1. **Extra Bomb (`+1` max active bombs):** Stackable up to `10`.
2. **Extended Flame (`+1` tile explosion radius):** Stackable up to `10`.
3. **Golden Boy (Full Fire):** Sets explosion radius to `10` immediately (overrides the *Short Flame* disease).
4. **Skate (`+Speed`):** Increases movement speed up to max cap.
5. **Kick:** Walking into a stationary bomb slides it across the grid at `8.0` tiles/sec until it hits a wall, block, player, or another bomb. Pressing `Action` stops a kicked bomb mid-slide.
6. **Punch (Boxing Glove):** Pressing `Action` while facing an adjacent bomb punches it `3` tiles forward, bouncing over blocks/players until it lands on an empty floor tile (if landing tile is occupied, bounces `+1` tile further).
7. **Blue Hand (Grab & Throw):** Pressing `Action` while standing on a bomb picks it up over the player's head (pausing its fuse); pressing `Action` again throws it `4` tiles forward, bouncing across obstacles until landing on an empty tile.
8. **Jelly (Rubber Bomb):** Bombs placed by this player bounce unpredictably off walls, blocks, and players when kicked, punched, or thrown instead of stopping.
9. **Spooge (Line Bomb):** Double-tapping `Bomb` (or pressing `Action` while standing on a bomb) deploys all remaining bombs in the player's inventory in a straight line in the direction they are facing.
10. **Trigger (Remote Control):** Bombs do not explode on a timer; pressing `Action` detonates the oldest active bomb manually. *(Overrides Jelly/Spooge if picked up).*
11. **Random (`?`):** Grants one random power-up or disease from the active pool upon pickup.
12. **Jackpot (golden star, rare):** `1%` of item drops (about one every 4 rounds on Classic). Grants `10` random power-ups from the active pool, never diseases, and cures any active disease.

## 5. Skull & Super Bad Diseases (Temporary Debuffs — Last `12.0` Seconds)

- **Standard Skull (Disease):** Applies **1** random curse for `12.0` seconds.
- **Super Bad Disease (Purple/Green Skull):** Applies up to **3** simultaneous curses for `12.0` seconds.
- **Contagion:** Physical contact with another player passes active curses to them and resets the `12.0s` timer. Picking up a non-skull power-up cures active diseases.

### Disease Effects

- **Poops (Diarrhea):** Automatically drops bombs nonstop whenever standing on an empty tile (and triggers held bomb-button items like Spooge or Grab).
- **Constipation:** Cannot drop any bombs.
- **Hyper-Speed:** Locks movement speed to `11.0` tiles/sec (hard to control).
- **Sloth:** Locks movement speed to `2.0` tiles/sec.
- **Reverse Controls:** Up/Down and Left/Right inputs are inverted.
- **Short Fuse:** Bombs detonate in `1.0` second instead of `2.0` seconds.
- **Short Flame:** Locks explosion radius to `1` tile (ignored if player has *Golden Boy*).

## 6. Dogs (Bomber Jack extension, `d` in a map layout)

- Dogs trot tile to tile at `3.0` tiles/sec. They chase the nearest player within `5` tiles (Manhattan) who isn't recovering from a bite; otherwise they wander.
- **Bite:** a dog within `36 px` of a player stuns them for `2.0` s (no moving, bombing or actions). The player then can't be bitten for another `1.0` s, and the dog waits `3.0` s before biting again.
- Grounded bombs and blocks stop dogs; a dog whose next tile gets blocked turns around, so bombs on both sides pen it in.
- Flames kill dogs (same hit box as players), and so does a Sudden Death wall landing on them. Dogs don't count toward the win.

## 6a. Lions, Gorillas and Ghosts (Bomber Jack extension, `l` / `g` / `h` in a map layout)

- Lions and gorillas follow the dog rules above (chase, wander, blocked by bombs, killed by flames or a Sudden Death wall, don't count toward the win), with these differences:
- **Lion**: trots at `3.25` tiles/sec and smells players within `6` tiles. A lion within `36 px` of a player **kills** them (it hunts stunned players too), then eats for `1.5` s and waits `4.0` s before its next kill.
- **Gorilla**: lumbers at `2.5` tiles/sec, chasing within `5` tiles. It can **jump onto soft blocks**, walk across them and jump back down (bombs, hard blocks and other soft blocks still stop it). A gorilla within `56 px` **punches** a player: a `2.0` s stun with the same `1.0` s grace as a dog bite, then a `3.0` s cooldown. A flame that destroys the block a gorilla stands on kills the gorilla.
- **Ghost** (`h`): glides at `3.0` tiles/sec and senses players within `7` tiles. A ghost within `36 px` of a player **kills** them (it hunts stunned players too), gobbles for `1.2` s and waits `3.5` s before its next kill. Used by the Ghost Maze map.

## 7. Win Conditions

- Last Bomber standing wins the round.
- If the last two players die within `0.15s` of each other, the round ends in a **Draw**.

## 8. Round Countdown

- Every Round starts with a `3.0` s countdown, including Round 1 and any Round restarted from the pause menu.
- During the countdown players are frozen: no movement, bombs, Animals or round clock.
- `Escape` pauses the countdown. The next `Escape` resumes it from where it stopped.
- The countdown runs on the local game and the Host. Clients see the same number on their HUD, from the Snapshot.
