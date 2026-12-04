# shellcheck shell=bash
# Powder-keg warehouse tileset (planks, stone pillar, wooden keg, red TNT keg): arena_keg.png. Sourced by placeholder_sprites.sh.

# keg OUT BODY BAND [LABEL_COLOR LABEL]: a 3/4-view barrel with two iron bands and an optional label.
keg() {
  local out=$1 body=$2 band=$3 d
  d=$(mktemp -d "$W/keg.XXXXXX")
  # PNG32: a greyscale first layer would make the flattened keg greyscale too.
  flat "PNG32:$d/sh.png" -fill 'rgba(0,0,0,0.4)' -draw "ellipse 128,238 92,14 0,360" -blur 0x5
  part "$d/body.png" "$body" "roundrectangle 40,60 216,240 40,40" 14
  flat "$d/staves.png" -fill none -stroke 'rgba(0,0,0,0.3)' -strokewidth 4 \
    -draw "line 84,74 80,232" -draw "line 128,76 128,236" -draw "line 172,74 176,232"
  part "$d/band1.png" "$band" "rectangle 40,96 216,112" 4
  part "$d/band2.png" "$band" "rectangle 40,196 216,212" 4
  part "$d/lid.png" "$body" "ellipse 128,62 88,34 0,360" 10
  flat "$d/lid_rim.png" -fill none -stroke "$band" -strokewidth 8 -draw "ellipse 128,62 84,30 0,360" \
    -stroke 'rgba(0,0,0,0.35)' -strokewidth 3 -draw "line 70,60 186,60"
  local layers=("$d/sh.png" "$d/body.png" "$d/staves.png" "$d/band1.png" "$d/band2.png")
  if [[ -n ${4:-} ]]; then
    magick -size ${S}x${S} xc:none -font "$FONT" -pointsize 56 -fill "$4" -stroke '#1c1c22' \
      -strokewidth 3 -gravity center -annotate +0+26 "$5" "$d/label.png"
    layers+=("$d/label.png")
  fi
  layers+=("$d/lid.png" "$d/lid_rim.png")
  stack "$d/keg.png" "${layers[@]}"
  outline "$d/keg.png" "$out"
}

arena_keg() {
  local d=$W/keg
  mkdir -p "$d"
  # Floor: worn warehouse planks with nails and spilled black powder.
  magick -size ${S}x${S} xc:'#7a5434' -attenuate 0.7 +noise Gaussian -motion-blur 0x20+0 \
    -fill none -stroke '#3e2814' -strokewidth 5 \
    -draw "line 0,64 255,64" -draw "line 0,128 255,128" -draw "line 0,192 255,192" \
    -draw "line 90,0 90,64" -draw "line 200,64 200,128" -draw "line 60,128 60,192" -draw "line 170,192 170,255" \
    -stroke '#2a1a0c' -strokewidth 8 -draw "rectangle 0,0 255,255" "$d/floor_base.png"
  flat "$d/powder.png" -fill 'rgba(20,16,14,0.7)' -draw "ellipse 170,160 30,12 0,360" \
    -draw "circle 140,150 140,146" -draw "circle 206,172 206,169" -draw "circle 190,140 190,138" -blur 0x1.5 \
    -fill '#b8b0a0' -draw "circle 20,32 20,28" -draw "circle 236,32 236,28" \
    -draw "circle 20,96 20,92" -draw "circle 236,96 236,92" -draw "circle 20,224 20,220" -draw "circle 236,224 236,220"
  stack "$d/floor.png" "$d/floor_base.png" "$d/powder.png"
  # Hard: grey stone-brick pillar.
  magick -size ${S}x${S} xc:'#8a8682' -attenuate 0.5 +noise Gaussian -blur 0x0.8 \
    -fill none -stroke '#4a4644' -strokewidth 6 \
    -draw "line 0,66 255,66" -draw "line 0,134 255,134" \
    -draw "line 128,0 128,66" -draw "line 64,66 64,134" -draw "line 192,66 192,134" -draw "line 128,134 128,200" \
    "$d/stone_top.png"
  flat "$d/stone_deco.png" -fill none -stroke '#5a5652' -strokewidth 6 -draw "line 0,226 255,226" \
    -draw "line 84,200 84,226" -draw "line 172,226 172,255"
  block_tile "$d/hard.png" "$d/stone_top.png" '#5e5a56' "$d/stone_deco.png"
  # Soft: plain wooden keg; explosive: red TNT keg.
  keg "$d/soft.png" '#9a6a3a' '#4a4a52'
  keg "$d/explosive.png" '#d0281c' '#1c1c22' '#ffd23c' 'TNT'
  arena_sheet "$d" arena_keg
}
