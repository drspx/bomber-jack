# shellcheck shell=bash
# Classic arena tileset (floor, steel pillar, wooden crate): arena_classic.png. Sourced by placeholder_sprites.sh.

rivet() { part "$1" "$2" "circle $3,$4 $3,$(($4 - 9))" 3; }

arena_classic() {
  local d=$W/arena
  mkdir -p "$d"

  # Floor: dark riveted steel plate with bevelled seams.
  magick -size ${S}x${S} xc:'#3d4450' -attenuate 0.35 +noise Gaussian -blur 0x0.8 \
    -fill none -stroke '#262b33' -strokewidth 8 -draw "rectangle 0,0 255,255" \
    -stroke '#59616e' -strokewidth 3 -draw "line 8,9 247,9" -draw "line 9,8 9,247" \
    -stroke '#2f353e' -strokewidth 2 -draw "line 40,128 216,128" "$d/floor_base.png"
  rivet "$d/fr1.png" '#7c8594' 28 28; rivet "$d/fr2.png" '#7c8594' 228 28
  rivet "$d/fr3.png" '#7c8594' 28 228; rivet "$d/fr4.png" '#7c8594' 228 228
  stack "$d/floor.png" "$d/floor_base.png" "$d"/fr?.png

  # Hard pillar: bevelled steel top face, darker front face with hazard stripes.
  part "$d/p_top.png" '#98a2b0' "rectangle 0,0 255,200" 14
  part "$d/p_panel.png" '#b3bcc8' "roundrectangle 44,36 212,164 16,16" 8
  local stripes="" x
  for x in -56 0 56 112 168 224; do
    stripes+=" -draw \"polygon $((x + 56)),200 $((x + 84)),200 $((x + 28)),256 $x,256\""
  done
  eval magick -size ${S}x${S} xc:none -fill "'#4d535e'" -draw "'rectangle 0,196 255,255'" \
    -fill "'#f2c11c'" -draw "'rectangle 0,206 255,246'" -fill "'#1c1c22'" "$stripes" \
    -fill "'#4d535e'" -draw "'rectangle 0,196 255,205'" -draw "'rectangle 0,247 255,255'" \
    "'$d/p_front.png'"
  rivet "$d/pr1.png" '#d0d6de' 22 22; rivet "$d/pr2.png" '#d0d6de' 234 22
  rivet "$d/pr3.png" '#d0d6de' 22 178; rivet "$d/pr4.png" '#d0d6de' 234 178
  stack "$d/hard.png" "$d/p_front.png" "$d/p_top.png" "$d/p_panel.png" "$d"/pr?.png

  # Soft block: cracked wooden crate (top + front face).
  magick -size ${S}x${S} xc:'#b07338' -attenuate 0.6 +noise Gaussian -motion-blur 0x14+0 \
    \( +clone -fill white -colorize 100 -fill black -draw "rectangle 0,204 255,255" \) \
    -alpha off -compose CopyOpacity -composite "$d/c_top_tex.png"
  part "$d/c_top_sh.png" '#808080' "rectangle 0,0 255,204" 12
  magick "$d/c_top_tex.png" "$d/c_top_sh.png" -compose Overlay -composite "$d/c_top.png"
  magick -size ${S}x${S} xc:none -fill '#6e4220' -draw "rectangle 0,200 255,255" \
    -stroke '#4a2a12' -strokewidth 4 -draw "line 64,204 64,255" -draw "line 128,204 128,255" \
    -draw "line 192,204 192,255" "$d/c_front.png"
  flat "$d/c_lines.png" -fill none -stroke '#5c3516' -strokewidth 16 -draw "rectangle 10,10 245,194" \
    -strokewidth 5 -draw "line 18,72 238,72" -draw "line 18,134 238,134" \
    -strokewidth 18 -draw "line 26,186 230,20" \
    -stroke '#2e1a0a' -strokewidth 4 -draw "polyline 150,74 166,96 158,112 178,132" \
    -draw "polyline 60,140 76,158 70,176" \
    -stroke none -fill '#d6d0c0' -draw "circle 26,26 26,20" -draw "circle 230,26 230,20" \
    -draw "circle 26,178 26,172" -draw "circle 230,178 230,172"
  stack "$d/soft.png" "$d/c_front.png" "$d/c_top.png" "$d/c_lines.png"

  arena_sheet "$d" arena_classic
}
