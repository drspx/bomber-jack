
# Sprite Sheet Manifest (64x64 Grid Standard)

All sprites must use a **1997 pre-rendered 3D CGI clay/plastic aesthetic** (see `AESTHETIC.md`), top-down 3/4 orthographic angle, studio rim lighting, and a transparent PNG background. Final sheets must be **8-bit RGBA PNGs** (`PNG32`): Bevy loads 16-bit PNGs as linear textures, which washes colours out.

The bomber is an original character (a demolition worker with hard hat, headlamp, goggles and respirator), not a copy of any existing game's mascot.

## 1. `assets/sprites/arena_classic.png` (256 x 64 px — 4 columns x 1 row of 64x64 tiles)
- **Index 0 (`0,0`):** Dark metallic riveted floor plate
- **Index 1 (`64,0`):** Beveled steel indestructible pillar (`HardBlock`) with subtle hazard stripes
- **Index 2 (`128,0`):** Cracked wooden crate / soft brick block (`SoftBlock`)
- **Index 3 (`192,0`):** Explosive soft block (`ExplosiveBlock`, maps with `explosive_chance`). The placeholders default to the soft block reddened, with a yellow hazard sign and a bomb on it

## 2. `assets/sprites/bomber_base.png` (384 x 384 px — 6 columns x 6 rows of 64x64 frames)
*Render character in neutral white/light-grey suit so Bevy can color-tint `Sprite.color` for all 10 players.*
- **Row 0 (`0..3`):** Idle bounce (4 frames)
- **Row 1 (`6..9`):** Walk Down (4 frames)
- **Row 2 (`12..15`):** Walk Up (4 frames)
- **Row 3 (`18..21`):** Walk Left (4 frames)
- **Row 4 (`24..27`):** Walk Right (4 frames)
- **Row 5 (`30..35`):** Comical electrocution/explosion death animation (6 frames)

## 3. `assets/sprites/fx_sheet.png` (256 x 256 px — 4 columns x 4 rows of 64x64 frames)
- **Row 0 (`0..3`):** Black glossy iron bomb with sizzling spark fuse (4-frame pulse)
- **Row 1 (`4..7`):** Explosion Center burst (4 frames, bright plasma to smoke)
- **Row 2 (`8..11`):** Explosion Horizontal Beam (4 frames; rotate 90° in Bevy for Vertical)
- **Row 3 (`12..15`):** Explosion End-Cap pointing Right (4 frames; rotate 90°/180°/270° in Bevy for Down/Left/Up)

## 4. `assets/sprites/items_sheet.png` (672 x 48 px — 14 columns x 1 row of 48x48 icons)
*Indices 0..13 match the `Powerup` order in `src/gameplay/items.rs` (names in `MAPS.md`):*
- `0`: Extra Bomb | `1`: Extended Flame | `2`: Skull (Disease) | `3`: Kick (Boot) | `4`: Skate | `5`: Punch (Boxing Glove) | `6`: Blue Hand (Grab) | `7`: Spooge (Line Bomb) | `8`: Golden Boy (Gold Flame) | `9`: Trigger (Remote) | `10`: Jelly (Blue Blob) | `11`: Super Bad Disease (Purple/Green Skull) | `12`: Random (`?`) | `13`: Jackpot (gold star, `x10`)

## 5. Themed arenas: `arena_park.png`, `arena_ice.png`, `arena_lava.png`, `arena_keg.png`, `arena_track.png`, `arena_jungle.png`, `arena_gladiator.png`, `arena_pacman.png`
Same layout as `arena_classic.png` (floor, `HardBlock`, `SoftBlock`, `ExplosiveBlock`), selected per map with its `theme` field:
- **park:** mown grass / hedge block / hay bale
- **ice:** cracked ice / ice block / snow drift
- **lava:** cracked basalt with glowing seams / obsidian block / smouldering rock
- **keg:** warehouse planks with spilled powder / stone-brick pillar / wooden keg / red TNT keg
- **track:** asphalt with lane markings / tyre stack / orange-white striped barrier
- **jungle:** leafy jungle soil / mossy vine-covered temple stone / rope-lashed bamboo crate
- **gladiator:** raked arena sand / weathered travertine masonry / iron-bound supply crate
- **pacman:** black arcade floor with a pellet / neon-blue maze wall / yellow power-pellet crate

## 6. `assets/sprites/dog_sheet.png` (256 x 384 px — 4 columns x 6 rows of 64x64 frames)
- **Row 0:** Walk Down (front) · **Row 1:** Walk Up (back) · **Row 2:** Walk Left · **Row 3:** Walk Right
- **Row 4:** Bite (front, mouth open)
- **Row 5:** Death (X eyes, keeling over, fading, smoke puff)

`lion_sheet.png` (golden lion with a shaggy mane) `gorilla_sheet.png` (dark silverback) and `ghost_sheet.png` (red arcade ghost; its death row is the scared-blue fade) use the same layout. Row 4 is the attack: the lion chomps (jaws open/shut) and the gorilla raises both fists then slams them down. Both are drawn at 1.2x tile size in game.

## 7. Generation Pipeline (local, Apple Silicon)

Tools live in `~/.local/bin` (`export PATH=$HOME/.local/bin:$PATH`). Put intermediates in `assets/sprites/_work/` (git-ignored); commit only the final sheets.

1. **Generate** with FLUX.2 via `mflux` (first run downloads several GB from huggingface.co). Prefix every prompt with the `AESTHETIC.md` style string and render at 512x512:
   ```sh
   mflux-generate-flux2 --model flux2-klein-4b --steps 4 --width 512 --height 512 --seed 7 \
     --prompt "<AESTHETIC>, full-body original demolition worker character, neutral white suit, facing camera" \
     --output _work/bomber_ref.png
   ```
2. **Keep the bomber consistent** by deriving every pose from the reference image in edit/reference mode, changing only the pose:
   ```sh
   mflux-generate-flux2-edit --model flux2-klein-4b --image-paths _work/bomber_ref.png --steps 4 \
     --prompt "same character, same colours and proportions, walking away from camera, left foot forward" \
     --output _work/up1.png
   ```
   Generate only what is needed and derive the rest: mirror Walk Left into Walk Right, mirror a front/back stride for the opposite foot, and build Idle from one front frame with squash/stretch.
3. **Remove backgrounds** (tiles stay opaque): `rembg i _work/up1.png _work/up1_cut.png`.
4. **Fit and stitch** with ImageMagick on exact grid boundaries, feet aligned to the frame bottom:
   ```sh
   magick _work/up1_cut.png -trim +repage -resize 60x60 -background none -gravity south -extent 64x64 _work/up1_64.png
   magick _work/up{0,1,2,3}_64.png _work/blank64.png _work/blank64.png +append _work/row2.png
   magick _work/row{0,1,2,3,4,5}.png -append -depth 8 PNG32:bomber_base.png
   ```

**Current sheets** are procedural ImageMagick placeholders from `tools/sprites/placeholder_sprites.sh` (same layout and indices, reproducible, ~20 s). Pass sheet names to regenerate only some of them, e.g. `tools/sprites/placeholder_sprites.sh assets/sprites arena_park dog_sheet`. They were used because huggingface.co was unreachable from the dev machine when Phase 2 was built; regenerate with the steps above to replace them.
