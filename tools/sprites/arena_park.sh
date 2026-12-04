# shellcheck shell=bash
# Park arena tileset (grass, hedge, hay bale): arena_park.png. Sourced by placeholder_sprites.sh.

arena_park() {
  local d=$W/park
  mkdir -p "$d"
  # Floor: mown grass with stripes, blades and a few flowers.
  magick -size ${S}x${S} xc:'#4f9a3c' -attenuate 0.8 +noise Gaussian -motion-blur 0x10+90 \
    -fill 'rgba(255,255,255,0.06)' -draw "rectangle 0,0 127,255" \
    -fill none -stroke 'rgba(20,60,20,0.5)' -strokewidth 6 -draw "rectangle 0,0 255,255" "$d/floor_base.png"
  flat "$d/flowers.png" -fill '#fff6d8' -draw "circle 52,70 52,64" -draw "circle 196,182 196,176" \
    -draw "circle 170,48 170,43" -fill '#ffd23c' -draw "circle 52,70 52,68" -draw "circle 196,182 196,180" \
    -fill '#ff7ab0' -draw "circle 88,200 88,195" -draw "circle 214,98 214,94"
  stack "$d/floor.png" "$d/floor_base.png" "$d/flowers.png"
  # Hard: clipped hedge cube.
  magick -size ${S}x${S} xc:'#2e7a2c' -attenuate 1.2 +noise Multiplicative -blur 0x1.5 \
    -fill 'rgba(160,230,120,0.25)' -draw "circle 70,60 70,20" "$d/hedge_top.png"
  flat "$d/hedge_deco.png" -fill 'rgba(200,255,170,0.5)' -draw "circle 40,40 40,34" \
    -draw "circle 150,90 150,84" -draw "circle 210,150 210,144" -draw "circle 90,160 90,154"
  block_tile "$d/hard.png" "$d/hedge_top.png" '#1d4d1c' "$d/hedge_deco.png"
  # Soft: hay bale with twine bands.
  magick -size ${S}x${S} xc:'#dcb44c' -attenuate 0.9 +noise Gaussian -motion-blur 0x18+0 "$d/hay_top.png"
  flat "$d/hay_deco.png" -fill none -stroke '#7a4a1c' -strokewidth 10 \
    -draw "line 76,0 76,255" -draw "line 180,0 180,255" \
    -stroke 'rgba(255,240,180,0.6)' -strokewidth 3 -draw "line 20,40 110,46" -draw "line 140,120 236,114"
  block_tile "$d/soft.png" "$d/hay_top.png" '#a07c2c' "$d/hay_deco.png"
  arena_sheet "$d" arena_park
}
