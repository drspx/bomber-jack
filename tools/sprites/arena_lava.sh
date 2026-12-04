# shellcheck shell=bash
# Lava arena tileset (basalt, obsidian, magma rock): arena_lava.png. Sourced by placeholder_sprites.sh.

arena_lava() {
  local d=$W/lava
  mkdir -p "$d"
  # Floor: basalt slabs with glowing magma seams.
  magick -size ${S}x${S} xc:'#2c2426' -attenuate 0.5 +noise Gaussian -blur 0x0.8 \
    -fill none -stroke '#18121a' -strokewidth 8 -draw "rectangle 0,0 255,255" "$d/floor_base.png"
  flat "$d/glow.png" -fill none -stroke '#ff5a10' -strokewidth 14 \
    -draw "polyline 0,180 70,160 110,196 170,170 256,190" -draw "polyline 90,0 100,60 70,110" -blur 0x8
  flat "$d/seam.png" -fill none -stroke '#ffd040' -strokewidth 4 \
    -draw "polyline 0,180 70,160 110,196 170,170 256,190" -draw "polyline 90,0 100,60 70,110"
  stack "$d/floor.png" "$d/floor_base.png" "$d/glow.png" "$d/seam.png"
  # Hard: obsidian pillar with a molten band along the front.
  magick -size ${S}x${S} xc:'#3a3444' -attenuate 0.3 +noise Gaussian \
    -fill 'rgba(200,180,255,0.25)' -draw "polygon 20,20 120,20 20,120" "$d/obs_top.png"
  flat "$d/obs_deco.png" -fill '#ff7a1c' -draw "rectangle 0,214 255,232" -fill '#ffe070' -draw "rectangle 0,220 255,226"
  block_tile "$d/hard.png" "$d/obs_top.png" '#1a1620' "$d/obs_deco.png"
  # Soft: cracked magma rock.
  magick -size ${S}x${S} xc:'#5e3a2a' -attenuate 0.9 +noise Multiplicative -blur 0x1.2 "$d/rock_top.png"
  flat "$d/rock_glow.png" -fill none -stroke '#ff6a14' -strokewidth 12 \
    -draw "polyline 40,30 100,90 90,150 150,190" -draw "polyline 100,90 200,70 230,30" -blur 0x6
  flat "$d/rock_seam.png" -fill none -stroke '#ffcc40' -strokewidth 4 \
    -draw "polyline 40,30 100,90 90,150 150,190" -draw "polyline 100,90 200,70 230,30"
  stack "$d/rock_deco.png" "$d/rock_glow.png" "$d/rock_seam.png"
  block_tile "$d/soft.png" "$d/rock_top.png" '#3a2218' "$d/rock_deco.png"
  arena_sheet "$d" arena_lava
}
