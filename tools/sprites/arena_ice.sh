# shellcheck shell=bash
# Ice arena tileset (ice, ice pillar, snow block): arena_ice.png. Sourced by placeholder_sprites.sh.

arena_ice() {
  local d=$W/ice
  mkdir -p "$d"
  # Floor: polished ice with cracks and a diagonal shine.
  magick -size ${S}x${S} xc:'#bfe4f4' -attenuate 0.25 +noise Gaussian -blur 0x2 \
    -fill 'rgba(255,255,255,0.35)' -draw "polygon 0,60 60,0 110,0 0,110" \
    -fill none -stroke 'rgba(70,140,190,0.7)' -strokewidth 3 \
    -draw "polyline 140,0 150,60 128,96 160,150 150,256" -draw "polyline 150,60 220,80 256,70" \
    -stroke 'rgba(120,180,220,0.8)' -strokewidth 6 -draw "rectangle 0,0 255,255" "$d/floor.png"
  # Hard: faceted ice pillar.
  magick -size ${S}x${S} xc:'#7cc6ea' -attenuate 0.3 +noise Gaussian -blur 0x1 \
    -fill 'rgba(255,255,255,0.45)' -draw "polygon 0,0 128,100 0,200" \
    -fill 'rgba(20,80,140,0.25)' -draw "polygon 255,0 128,100 255,200" "$d/ice_top.png"
  flat "$d/ice_deco.png" -fill none -stroke 'rgba(255,255,255,0.8)' -strokewidth 4 \
    -draw "line 0,0 128,100" -draw "line 255,0 128,100" -draw "line 128,100 128,200" \
    -draw "line 0,200 128,100" -draw "line 255,200 128,100"
  block_tile "$d/hard.png" "$d/ice_top.png" '#3a82b4' "$d/ice_deco.png"
  # Soft: packed snow block with a snowflake.
  magick -size ${S}x${S} xc:'#f2f7fc' -attenuate 0.4 +noise Gaussian -blur 0x3 \
    -fill 'rgba(150,190,225,0.35)' -draw "ellipse 200,170 90,50 0,360" "$d/snow_top.png"
  flat "$d/snow_deco.png" -fill none -stroke '#8fc0e4' -strokewidth 8 -draw "line 128,40 128,160" \
    -draw "line 76,70 180,130" -draw "line 76,130 180,70" -stroke none -fill '#8fc0e4' -draw "circle 128,100 128,88"
  block_tile "$d/soft.png" "$d/snow_top.png" '#b4cee2' "$d/snow_deco.png"
  arena_sheet "$d" arena_ice
}
