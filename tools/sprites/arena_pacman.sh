# shellcheck shell=bash
# Pac-Man maze arena tileset (black floor with pellets, neon blue maze wall, glowing dot-crate): arena_pacman.png. Sourced by placeholder_sprites.sh.

arena_pacman() {
  local d=$W/pacman
  mkdir -p "$d"
  # Floor: near-black arcade cabinet glass with a faint grid and a small pellet.
  magick -size ${S}x${S} xc:'#0a0a1c' -attenuate 0.4 +noise Gaussian -blur 0x1 \
    -fill none -stroke 'rgba(40,40,120,0.45)' -strokewidth 4 -draw "rectangle 0,0 255,255" "$d/floor_base.png"
  part "$d/pellet.png" '#ffd9a0' "circle 128,112 128,98" 4
  stack "$d/floor.png" "$d/floor_base.png" "$d/pellet.png"
  # Hard: glossy neon-blue maze wall with a double outline.
  magick -size ${S}x${S} xc:'#1a2cc8' -attenuate 0.5 +noise Gaussian -blur 0x1 \
    -fill none -stroke '#5a8cff' -strokewidth 10 -draw "roundrectangle 30,26 226,174 40,40" \
    -stroke '#0a1470' -strokewidth 6 -draw "roundrectangle 62,60 194,140 24,24" "$d/wall_top.png"
  flat "$d/glow.png" -fill none -stroke 'rgba(160,200,255,0.55)' -strokewidth 4 \
    -draw "line 60,40 190,40" -draw "line 44,60 44,130"
  block_tile "$d/hard.png" "$d/wall_top.png" '#0c1670' "$d/glow.png"
  # Soft: breakable yellow-orange fruit/power-pellet crate.
  magick -size ${S}x${S} xc:'#e0a020' -attenuate 0.5 +noise Gaussian -blur 0x1 \
    -fill none -stroke '#8a5a10' -strokewidth 8 -draw "rectangle 8,8 247,190" \
    -draw "line 8,100 247,100" -draw "line 128,8 128,190" "$d/crate_top.png"
  part "$d/dot.png" '#fff0b0' "circle 128,100 128,52" 8
  flat "$d/dot_rim.png" -fill none -stroke '#8a5a10' -strokewidth 6 -draw "circle 128,100 128,56"
  block_tile "$d/soft.png" "$d/crate_top.png" '#8a5a10' ""
  stack "$d/soft2.png" "$d/soft.png" "$d/dot.png" "$d/dot_rim.png"
  mv "$d/soft2.png" "$d/soft.png"
  arena_sheet "$d" arena_pacman
}
