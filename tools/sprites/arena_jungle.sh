# shellcheck shell=bash
# Jungle arena tileset (leafy soil, mossy temple stone, bamboo crate): arena_jungle.png. Sourced by placeholder_sprites.sh.

arena_jungle() {
  local d=$W/jungle
  mkdir -p "$d"
  # Floor: dark jungle soil with moss patches and fallen leaves.
  magick -size ${S}x${S} xc:'#4b4a24' -attenuate 1.0 +noise Gaussian -blur 0x1 \
    -fill 'rgba(70,120,40,0.55)' -draw "ellipse 70,80 60,40 0,360" -draw "ellipse 190,190 56,44 0,360" \
    -blur 0x6 -fill none -stroke 'rgba(30,30,10,0.5)' -strokewidth 6 -draw "rectangle 0,0 255,255" "$d/floor_base.png"
  flat "$d/leaves.png" -fill '#5f9a2c' -draw "ellipse 180,60 22,9 30,330" -draw "ellipse 60,190 20,8 0,360" \
    -fill '#7ab83a' -draw "ellipse 120,140 16,7 0,360" -draw "ellipse 214,124 14,6 0,360" \
    -fill '#a0862c' -draw "ellipse 40,48 14,6 0,360" -draw "ellipse 150,224 16,6 0,360" \
    -stroke 'rgba(40,60,20,0.8)' -strokewidth 2 -draw "line 160,60 200,60" -draw "line 42,190 78,190"
  stack "$d/floor.png" "$d/floor_base.png" "$d/leaves.png"
  # Hard: mossy carved temple stone with hanging vines.
  magick -size ${S}x${S} xc:'#85836c' -attenuate 1.1 +noise Multiplicative -blur 0x1.2 \
    -fill none -stroke 'rgba(50,48,36,0.7)' -strokewidth 6 -draw "rectangle 40,36 216,164" \
    -draw "rectangle 84,70 172,130" -fill 'rgba(60,120,40,0.7)' -stroke none \
    -draw "ellipse 30,30 40,24 0,360" -draw "ellipse 220,170 36,26 0,360" "$d/stone_top.png"
  flat "$d/vines.png" -fill none -stroke '#3c8a2a' -strokewidth 8 \
    -draw "bezier 60,0 40,60 80,120 60,250" -draw "bezier 196,0 220,70 180,140 204,240" \
    -stroke none -fill '#5cb83a' -draw "ellipse 48,70 14,8 0,360" -draw "ellipse 72,150 14,8 0,360" \
    -draw "ellipse 210,80 14,8 0,360" -draw "ellipse 190,180 14,8 0,360"
  block_tile "$d/hard.png" "$d/stone_top.png" '#4c4a3a' "$d/vines.png"
  # Soft: bamboo crate lashed with rope.
  magick -size ${S}x${S} xc:'#c9a24e' -attenuate 0.6 +noise Gaussian -motion-blur 0x14+90 \
    -fill none -stroke '#86662a' -strokewidth 5 \
    -draw "line 42,0 42,255" -draw "line 86,0 86,255" -draw "line 128,0 128,255" \
    -draw "line 170,0 170,255" -draw "line 214,0 214,255" \
    -stroke '#7a5a22' -strokewidth 4 -draw "line 0,60 255,64" -draw "line 0,150 255,146" "$d/bamboo_top.png"
  flat "$d/rope.png" -fill none -stroke '#5a3a1a' -strokewidth 10 \
    -draw "line 20,20 236,190" -draw "line 236,20 20,190" \
    -stroke 'rgba(255,230,170,0.5)' -strokewidth 3 -draw "line 24,22 232,186"
  block_tile "$d/soft.png" "$d/bamboo_top.png" '#8a6a2c' "$d/rope.png"
  arena_sheet "$d" arena_jungle
}
