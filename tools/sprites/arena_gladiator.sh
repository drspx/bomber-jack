# shellcheck shell=bash
# Gladiator arena tileset (raked sand, travertine masonry, iron-bound supply crate): arena_gladiator.png. Sourced by placeholder_sprites.sh.

arena_gladiator() {
  local d=$W/gladiator
  mkdir -p "$d"
  # Floor: packed arena sand with old scorch stains; raked lines and pebbles on top.
  magick -size ${S}x${S} xc:'#c9a961' -attenuate 0.9 +noise Gaussian -blur 0x1 \
    -fill 'rgba(140,86,52,0.4)' -draw "ellipse 186,72 30,16 0,360" -draw "ellipse 64,196 22,12 0,360" \
    -blur 0x5 -fill none -stroke 'rgba(96,70,32,0.55)' -strokewidth 6 -draw "rectangle 0,0 255,255" "$d/floor_base.png"
  flat "$d/rake.png" -fill none -stroke 'rgba(158,126,66,0.55)' -strokewidth 5 \
    -draw "bezier 0,44 80,30 170,56 255,38" -draw "bezier 0,124 90,108 160,136 255,120" \
    -draw "bezier 0,204 70,220 180,194 255,212" \
    -stroke 'rgba(120,92,46,0.5)' -strokewidth 4 \
    -draw "bezier 0,84 100,96 160,76 255,92" -draw "bezier 0,168 80,154 190,180 255,162" \
    -stroke none -fill '#a8895a' -draw "circle 40,60 40,54" -draw "circle 214,150 214,145" \
    -draw "circle 118,224 118,219" -draw "circle 238,42 238,38" \
    -fill '#8a6f46' -draw "circle 92,132 92,128" -draw "circle 178,244 178,240"
  stack "$d/floor.png" "$d/floor_base.png" "$d/rake.png"
  # Hard: weathered travertine masonry with carved joints and worn patches.
  magick -size ${S}x${S} xc:'#bfae8c' -attenuate 0.6 +noise Gaussian -blur 0x1 \
    -fill 'rgba(148,128,96,0.45)' -stroke none \
    -draw "ellipse 44,100 20,11 0,360" -draw "ellipse 202,38 15,9 0,360" -draw "ellipse 150,168 12,7 0,360" \
    -fill none -stroke 'rgba(92,78,56,0.75)' -strokewidth 6 \
    -draw "line 0,66 255,66" -draw "line 0,134 255,134" \
    -draw "line 128,0 128,66" -draw "line 64,66 64,134" -draw "line 192,66 192,134" -draw "line 128,134 128,200" \
    "$d/stone_top.png"
  flat "$d/stone_deco.png" -fill none -stroke 'rgba(92,78,56,0.65)' -strokewidth 6 \
    -draw "line 0,226 255,226" -draw "line 84,200 84,226" -draw "line 172,226 172,255"
  block_tile "$d/hard.png" "$d/stone_top.png" '#8f7d5c' "$d/stone_deco.png"
  # Soft: iron-bound supply crate from the arena vaults.
  magick -size ${S}x${S} xc:'#9a6a3a' -attenuate 0.6 +noise Gaussian -motion-blur 0x14+0 \
    -fill none -stroke '#5c3516' -strokewidth 5 \
    -draw "line 42,0 42,255" -draw "line 86,0 86,255" -draw "line 128,0 128,255" \
    -draw "line 170,0 170,255" -draw "line 214,0 214,255" "$d/crate_top.png"
  flat "$d/bands.png" -fill none -stroke '#43434c' -strokewidth 14 \
    -draw "line 0,58 255,58" -draw "line 0,198 255,198" \
    -stroke 'rgba(255,255,255,0.22)' -strokewidth 3 \
    -draw "line 0,52 255,52" -draw "line 0,192 255,192" \
    -stroke none -fill '#2c2c33' \
    -draw "circle 30,58 30,51" -draw "circle 128,58 128,51" -draw "circle 226,58 226,51" \
    -draw "circle 30,198 30,191" -draw "circle 128,198 128,191" -draw "circle 226,198 226,191"
  block_tile "$d/soft.png" "$d/crate_top.png" '#6e4220' "$d/bands.png"
  arena_sheet "$d" arena_gladiator
}