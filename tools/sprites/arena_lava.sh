# shellcheck shell=bash
# Lava arena tileset (basalt, obsidian, magma rock): arena_lava.png. Sourced by placeholder_sprites.sh.

arena_lava() {
  local d=$W/lava
  mkdir -p "$d"
  # Floor: dark, flat basalt slabs with only a faint dim-red seam, so blocks stand out clearly.
  magick -size ${S}x${S} xc:'#26202a' -attenuate 0.3 +noise Gaussian -blur 0x1 \
    -fill none -stroke '#14101a' -strokewidth 8 -draw "rectangle 0,0 255,255" "$d/floor_base.png"
  flat "$d/seam.png" -fill none -stroke '#5a2418' -strokewidth 4 \
    -draw "polyline 0,180 70,160 110,196 170,170 256,190" -draw "polyline 90,0 100,60 70,110"
  stack "$d/floor.png" "$d/floor_base.png" "$d/seam.png"
  # Hard: obsidian pillar with a molten band along the front.
  magick -size ${S}x${S} xc:'#0e0c14' -attenuate 0.2 +noise Gaussian \
    -fill 'rgba(140,150,255,0.3)' -draw "polygon 20,20 120,20 20,120" \
    -fill none -stroke '#6a6a9a' -strokewidth 8 -draw "rectangle 6,6 249,249" "$d/obs_top.png"
  flat "$d/obs_deco.png" -fill '#ff7a1c' -draw "rectangle 0,214 255,232" -fill '#ffe070' -draw "rectangle 0,220 255,226"
  block_tile "$d/hard.png" "$d/obs_top.png" '#1a1620' "$d/obs_deco.png"
  # Soft: bright orange-brown cracked rock crate with a thick dark frame and bright rim, clearly lighter than the floor.
  magick -size ${S}x${S} xc:'#c4682c' -attenuate 0.4 +noise Multiplicative -blur 0x1.2 \
    -fill none -stroke '#ffc070' -strokewidth 8 -draw "rectangle 4,4 251,251" \
    -stroke '#4a1c0c' -strokewidth 12 -draw "rectangle 20,20 235,235" \
    -strokewidth 8 -draw "line 20,20 235,235" -draw "line 235,20 20,235" "$d/rock_top.png"
  block_tile "$d/soft.png" "$d/rock_top.png" '#5a2410' ""
  arena_sheet "$d" arena_lava
}
