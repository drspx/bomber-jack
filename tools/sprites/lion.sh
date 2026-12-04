# shellcheck shell=bash
# Lion hazard sheet: lion_sheet.png. Sourced by placeholder_sprites.sh.

# Lion: golden cat with a big shaggy mane. Same layout as dog_sheet.png (4 cols x 6 rows of
# 64x64): rows walk down / up / left / right, eat (facing camera, jaws open), death.
L_FUR='#dda544'; L_FUR_D='#a8722a'; L_MANE='#8c4a1a'; L_MANE_D='#6a3410'; L_CREAM='#f6e4bc'; L_NOSE='#3a2020'

# shaggy CX CY R: MVG for a ring of tufts around a circle (the mane outline).
shaggy() {
  local cx=$1 cy=$2 r=$3 a out="" x y
  for a in 0 30 60 90 120 150 180 210 240 270 300 330; do
    x=$(awk "BEGIN { printf \"%d\", $cx + $r * cos($a * 3.14159 / 180) }")
    y=$(awk "BEGIN { printf \"%d\", $cy + $r * sin($a * 3.14159 / 180) }")
    out+="circle $x,$y $x,$((y - r / 3)) "
  done
  echo "$out circle $cx,$cy $cx,$((cy - r))"
}

# lion VIEW OUT BOB L R TAIL MOUTH(0/1) EYES(o/x)
lion() {
  local view=$1 out=$2 b=$3 l=$4 r=$5 t=$6 mouth=$7 eyes=$8
  local d
  d=$(mktemp -d "$W/lion.XXXXXX")
  flat "PNG32:$d/00.png" -fill 'rgba(0,0,0,0.38)' -draw "ellipse 128,236 74,12 0,360" -blur 0x5
  if [[ $view == side ]]; then
    part "$d/01.png" "$L_FUR_D" "roundrectangle $((92 + r)),$((172 + b)) $((114 + r)),228 9,9" 5
    part "$d/02.png" "$L_FUR_D" "roundrectangle $((178 - r)),$((172 + b)) $((200 - r)),228 9,9" 5
    flat "$d/03.png" -fill none -stroke "$L_FUR" -strokewidth 9 \
      -draw "bezier 214,$((150 + b)) 238,$((140 + b)) 236,$((110 + b + t)) 242,$((96 + b + t))"
    part "$d/04.png" "$L_MANE" "circle 244,$((92 + b + t)) 244,$((80 + b + t))" 4
    part "$d/05.png" "$L_FUR" "ellipse 150,$((158 + b)) 72,38 0,360"
    part "$d/06.png" "$L_CREAM" "ellipse 150,$((184 + b)) 50,12 0,360" 6
    part "$d/07.png" "$L_FUR" "roundrectangle $((100 + l)),$((176 + b)) $((124 + l)),230 10,10" 5
    part "$d/08.png" "$L_FUR" "roundrectangle $((186 - l)),$((176 + b)) $((210 - l)),230 10,10" 5
    part "$d/09.png" "$L_MANE" "$(shaggy 82 $((118 + b)) 54)" 8
    part "$d/10.png" "$L_FUR" "circle 62,$((124 + b)) 62,$((86 + b))"
    part "$d/11.png" "$L_CREAM" "ellipse 34,$((140 + b)) 24,18 0,360" 6
    part "$d/12.png" "$L_NOSE" "ellipse 14,$((130 + b)) 9,7 0,360" 3
    part "$d/13.png" "$L_FUR_D" "circle 78,$((86 + b)) 78,$((74 + b))" 4
    part "$d/14.png" "$L_NOSE" "circle 52,$((114 + b)) 52,$((106 + b))" 3
    flat "$d/15.png" -fill '#f0c020' -draw "circle 50,$((112 + b)) 50,$((109 + b))"
  elif [[ $view == back ]]; then
    part "$d/01.png" "$L_FUR_D" "ellipse 96,$((222 - l)) 17,12 0,360" 5
    part "$d/02.png" "$L_FUR_D" "ellipse 160,$((222 - r)) 17,12 0,360" 5
    part "$d/03.png" "$L_FUR" "ellipse 128,$((164 + b)) 62,54 0,360"
    flat "$d/04.png" -fill none -stroke "$L_FUR" -strokewidth 9 \
      -draw "bezier 128,$((200 + b)) $((128 + t)),$((226 + b)) $((140 + t)),$((236 + b)) $((150 + t)),$((222 + b))"
    part "$d/05.png" "$L_MANE" "circle $((154 + t)),$((220 + b)) $((154 + t)),$((208 + b))" 4
    part "$d/06.png" "$L_MANE" "$(shaggy 128 $((96 + b)) 58)" 8
    part "$d/07.png" "$L_MANE_D" "ellipse 128,$((96 + b)) 40,38 0,360" 10
    part "$d/08.png" "$L_FUR_D" "circle 92,$((52 + b)) 92,$((40 + b))" 4
    part "$d/09.png" "$L_FUR_D" "circle 164,$((52 + b)) 164,$((40 + b))" 4
  else
    part "$d/01.png" "$L_FUR_D" "ellipse 96,$((214 - l)) 16,16 0,360" 5
    part "$d/02.png" "$L_FUR_D" "ellipse 160,$((214 - r)) 16,16 0,360" 5
    part "$d/03.png" "$L_FUR" "ellipse 128,$((174 + b)) 58,46 0,360"
    part "$d/04.png" "$L_FUR" "roundrectangle 92,$((180 + b)) 118,$((228 - r)) 10,10" 5
    part "$d/05.png" "$L_FUR" "roundrectangle 138,$((180 + b)) 164,$((228 - l)) 10,10" 5
    part "$d/06.png" "$L_CREAM" "ellipse 105,$((228 - r)) 15,7 0,360" 4
    part "$d/07.png" "$L_CREAM" "ellipse 151,$((228 - l)) 15,7 0,360" 4
    part "$d/08.png" "$L_MANE" "$(shaggy 128 $((104 + b)) 60)" 8
    part "$d/09.png" "$L_FUR" "circle 94,$((62 + b)) 94,$((48 + b))" 4
    part "$d/10.png" "$L_FUR" "circle 162,$((62 + b)) 162,$((48 + b))" 4
    part "$d/11.png" "$L_FUR" "circle 128,$((108 + b)) 128,$((64 + b))"
    part "$d/12.png" "$L_CREAM" "ellipse 128,$((134 + b)) 30,22 0,360" 6
    if [[ $mouth -eq 1 ]]; then
      part "$d/13.png" '#9a1420' "ellipse 128,$((150 + b)) 24,18 0,360" 4
      flat "$d/14.png" -fill white -draw "polygon 108,$((136 + b)) 116,$((136 + b)) 112,$((150 + b))" \
        -draw "polygon 140,$((136 + b)) 148,$((136 + b)) 144,$((150 + b))" \
        -draw "polygon 110,$((166 + b)) 118,$((166 + b)) 114,$((154 + b))" \
        -draw "polygon 138,$((166 + b)) 146,$((166 + b)) 142,$((154 + b))"
    fi
    part "$d/15.png" "$L_NOSE" "polygon 116,$((118 + b)) 140,$((118 + b)) 128,$((132 + b))" 4
    if [[ $eyes == x ]]; then
      flat "$d/16.png" -stroke "$L_NOSE" -strokewidth 6 \
        -draw "line 98,$((90 + b)) 114,$((106 + b))" -draw "line 114,$((90 + b)) 98,$((106 + b))" \
        -draw "line 142,$((90 + b)) 158,$((106 + b))" -draw "line 158,$((90 + b)) 142,$((106 + b))"
    else
      part "$d/16.png" '#f0c020' "ellipse 106,$((98 + b)) 10,8 0,360" 3
      part "$d/17.png" '#f0c020' "ellipse 150,$((98 + b)) 10,8 0,360" 3
      flat "$d/18.png" -fill "$L_NOSE" -draw "ellipse 106,$((98 + b)) 3,7 0,360" \
        -draw "ellipse 150,$((98 + b)) 3,7 0,360"
    fi
  fi
  stack "$d/raw.png" "$d"/[0-9]*.png
  outline "$d/raw.png" "$out"
}

lion_sheet() {
  local d=$W/lion
  mkdir -p "$d"
  local i v
  local -a L=(0 0 12 0) R=(12 0 0 0) B=(0 -4 0 -4) T=(-14 0 14 0) SL=(-10 0 10 0)
  for i in 0 1 2 3; do
    lion front "$d/down$i.png" "${B[i]}" "${L[i]}" "${R[i]}" 0 0 o &
    lion back "$d/up$i.png" "${B[i]}" "${L[i]}" "${R[i]}" "${T[i]}" 0 o &
    lion side "$d/left$i.png" "${B[i]}" "${SL[i]}" "${SL[i]}" "${T[i]}" 0 o &
  done
  # Eating: jaws chomp open/shut while it bobs over its meal.
  lion front "$d/bite0.png" 6 0 0 0 1 o &
  lion front "$d/bite1.png" 10 4 4 0 0 o &
  lion front "$d/bite2.png" 6 0 0 0 1 o &
  lion front "$d/bite3.png" 2 0 0 0 0 o &
  lion front "$d/die0.png" 0 0 0 0 1 x &
  wait
  for i in 0 1 2 3; do magick "$d/left$i.png" -flop "$d/right$i.png"; done
  magick "$d/die0.png" -background none -rotate 90 -gravity center -extent ${S}x${S} "$d/die1.png"
  magick "$d/die1.png" -channel A -evaluate multiply 0.55 +channel "$d/die2.png"
  smoke "$d/die3.png" 128 150 70 0.6
  for f in "$d"/{down,up,left,right,bite,die}[0-3].png; do down "$f" 64 "${f%.png}_64.png"; done
  for v in down up left right bite die; do row "$d/row_$v.png" "$d/${v}"{0,1,2,3}_64.png; done
  magick "$d"/row_{down,up,left,right,bite,die}.png -append +repage "$OUT_DIR/lion_sheet.png"
}
