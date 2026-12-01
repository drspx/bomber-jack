
# Artcraft Sprite Sheet Manifest (64x64 Grid Standard)

All sprites must use a **1997 pre-rendered 3D CGI clay/plastic aesthetic**, top-down 3/4 orthographic angle, studio rim lighting, and a transparent PNG background.

## 1. `assets/sprites/arena_classic.png` (192 x 64 px — 3 columns x 1 row of 64x64 tiles)
- **Index 0 (`0,0`):** Dark metallic riveted floor plate
- **Index 1 (`64,0`):** Beveled steel indestructible pillar (`HardBlock`) with subtle hazard stripes
- **Index 2 (`128,0`):** Cracked wooden crate / soft brick block (`SoftBlock`)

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

## 4. `assets/sprites/items_sheet.png` (624 x 48 px — 13 columns x 1 row of 48x48 icons)
*Indices 0..12 match `powerup_id` in `SCH_PARSER_SPEC.md`:*
- `0`: Extra Bomb | `1`: Extended Flame | `2`: Skull (Disease) | `3`: Kick (Boot) | `4`: Skate | `5`: Punch (Boxing Glove) | `6`: Blue Hand (Grab) | `7`: Spooge (Line Bomb) | `8`: Golden Boy (Gold Flame) | `9`: Trigger (Remote) | `10`: Jelly (Blue Blob) | `11`: Super Bad Disease (Purple/Green Skull) | `12`: Random (`?`)
