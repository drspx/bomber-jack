# shellcheck shell=bash
# Race-track tileset (asphalt, tyre stack, striped barrier): arena_track.png. Sourced by placeholder_sprites.sh.

arena_track() {
  local d=$W/track
  mkdir -p "$d"
  # Floor: asphalt with a dashed lane line and a skid mark.
  magick -size ${S}x${S} xc:'#43454a' -attenuate 0.6 +noise Gaussian -blur 0x0.6 \
    -fill '#e8e4d0' -draw "rectangle 118,20 138,100" -draw "rectangle 118,156 138,236" \
    -fill none -stroke 'rgba(15,15,18,0.45)' -strokewidth 14 -draw "path 'M 20,250 C 40,180 60,150 70,90'" \
    -stroke '#2c2e32' -strokewidth 6 -draw "rectangle 0,0 255,255" "$d/floor.png"
  # Hard: stack of three tyres seen from the front, with the top tyre's hole on top.
  local f layers=()
  # PNG32 keeps the flattened stack in colour; hard tiles have no floor drawn beneath them.
  flat "PNG32:$d/t_sh.png" -fill 'rgba(0,0,0,0.4)' -draw "ellipse 128,240 110,14 0,360" -blur 0x5
  layers+=("$d/t_sh.png")
  for f in 186 126 66; do
    part "$d/t$f.png" '#26262a' "roundrectangle 16,$f 240,$((f + 64)) 30,30" 10
    flat "$d/tt$f.png" -fill none -stroke 'rgba(120,120,130,0.5)' -strokewidth 3 \
      -draw "line 40,$((f + 20)) 216,$((f + 20))" -draw "line 40,$((f + 44)) 216,$((f + 44))"
    layers+=("$d/t$f.png" "$d/tt$f.png")
  done
  part "$d/t_top.png" '#2e2e34' "ellipse 128,64 112,46 0,360" 10
  part "$d/t_hole.png" '#0e0e10' "ellipse 128,64 58,22 0,360" 6
  flat "$d/t_rim.png" -fill none -stroke '#d8282e' -strokewidth 6 -draw "ellipse 128,64 84,34 0,360"
  layers+=("$d/t_top.png" "$d/t_hole.png" "$d/t_rim.png")
  stack "$d/tyres.png" "${layers[@]}"
  outline "$d/tyres.png" "$d/tyres_o.png"
  stack "$d/hard.png" "$d/floor.png" "$d/tyres_o.png"
  # Soft: orange/white striped plastic barrier block.
  local stripes="" x
  for x in -128 -64 0 64 128 192; do
    stripes+=" -draw \"polygon $x,0 $((x + 32)),0 $((x + 96)),255 $((x + 64)),255\""
  done
  eval magick -size ${S}x${S} xc:"'#f07a1a'" -fill "'#f4f4f0'" "$stripes" \
    -attenuate 0.2 +noise Gaussian "'$d/barrier_top.png'"
  flat "$d/barrier_deco.png" -fill '#f4f4f0' -draw "rectangle 0,214 255,228" \
    -fill none -stroke 'rgba(0,0,0,0.35)' -strokewidth 6 -draw "rectangle 6,6 249,194"
  block_tile "$d/soft.png" "$d/barrier_top.png" '#b8560e' "$d/barrier_deco.png"
  arena_sheet "$d" arena_track
}
