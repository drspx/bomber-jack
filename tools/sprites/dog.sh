# shellcheck shell=bash
# Dog hazard sheet: dog_sheet.png. Sourced by placeholder_sprites.sh.

# Dog: a scruffy brown terrier with a red collar (map hazard). 4 cols x 6 rows of 64x64:
# rows walk down / up / left / right, bite (facing camera), death.
FUR='#a8683a'; FUR_D='#6a3c1e'; CREAM='#f0dcb8'; NOSE='#1a1214'; COLLAR='#d8282e'

# dog VIEW OUT BOB L R TAIL MOUTH(0/1) EYES(o/x)
dog() {
  local view=$1 out=$2 b=$3 l=$4 r=$5 t=$6 mouth=$7 eyes=$8
  local d
  d=$(mktemp -d "$W/dog.XXXXXX")
  # PNG32: a greyscale first layer would make the flattened dog greyscale too.
  flat "PNG32:$d/00.png" -fill 'rgba(0,0,0,0.38)' -draw "ellipse 128,236 64,11 0,360" -blur 0x5
  if [[ $view == side ]]; then
    part "$d/01.png" "$FUR_D" "roundrectangle $((92 + r)),$((176 + b)) $((112 + r)),226 8,8" 5
    part "$d/02.png" "$FUR_D" "roundrectangle $((170 - r)),$((176 + b)) $((190 - r)),226 8,8" 5
    part "$d/03.png" "$FUR" "ellipse $((214 + t / 2)),$((126 + b)) 10,30 0,360" 6
    part "$d/04.png" "$FUR" "ellipse 144,$((158 + b)) 70,40 0,360"
    part "$d/05.png" "$CREAM" "ellipse 140,$((182 + b)) 44,14 0,360" 6
    part "$d/06.png" "$FUR" "roundrectangle $((100 + l)),$((180 + b)) $((122 + l)),228 9,9" 5
    part "$d/07.png" "$FUR" "roundrectangle $((176 - l)),$((180 + b)) $((198 - l)),228 9,9" 5
    part "$d/08.png" "$CREAM" "ellipse $((111 + l)),226 14,7 0,360" 4
    part "$d/09.png" "$CREAM" "ellipse $((187 - l)),226 14,7 0,360" 4
    part "$d/10.png" "$COLLAR" "roundrectangle 92,$((126 + b)) 112,$((178 + b)) 6,6" 4
    part "$d/11.png" "$FUR" "circle 74,$((116 + b)) 74,$((72 + b))"
    part "$d/12.png" "$CREAM" "ellipse 40,$((132 + b)) 30,19 0,360" 6
    part "$d/13.png" "$NOSE" "circle 16,$((124 + b)) 16,$((114 + b))" 4
    part "$d/14.png" "$FUR_D" "ellipse 96,$((116 + b)) 16,34 0,360" 6
    part "$d/15.png" "$NOSE" "circle 60,$((104 + b)) 60,$((96 + b))" 3
    flat "$d/16.png" -fill 'rgba(255,255,255,0.9)' -draw "circle 57,$((101 + b)) 57,$((98 + b))"
  elif [[ $view == back ]]; then
    part "$d/01.png" "$FUR_D" "ellipse 96,$((222 - l)) 16,12 0,360" 5
    part "$d/02.png" "$FUR_D" "ellipse 160,$((222 - r)) 16,12 0,360" 5
    part "$d/03.png" "$FUR" "ellipse 128,$((160 + b)) 58,54 0,360"
    part "$d/04.png" "$FUR" "ellipse $((128 + t)),$((206 + b)) 11,26 0,360" 6
    part "$d/05.png" "$COLLAR" "roundrectangle 90,$((124 + b)) 166,$((138 + b)) 6,6" 4
    part "$d/06.png" "$FUR" "circle 128,$((92 + b)) 128,$((44 + b))"
    part "$d/07.png" "$FUR_D" "ellipse 82,$((100 + b)) 17,34 0,360" 6
    part "$d/08.png" "$FUR_D" "ellipse 174,$((100 + b)) 17,34 0,360" 6
  else
    part "$d/01.png" "$FUR_D" "ellipse 96,$((214 - l)) 15,16 0,360" 5
    part "$d/02.png" "$FUR_D" "ellipse 160,$((214 - r)) 15,16 0,360" 5
    part "$d/03.png" "$FUR" "ellipse 128,$((170 + b)) 58,48 0,360"
    part "$d/04.png" "$FUR" "roundrectangle 94,$((180 + b)) 116,$((226 - r)) 9,9" 5
    part "$d/05.png" "$FUR" "roundrectangle 140,$((180 + b)) 162,$((226 - l)) 9,9" 5
    part "$d/06.png" "$CREAM" "ellipse 105,$((226 - r)) 14,7 0,360" 4
    part "$d/07.png" "$CREAM" "ellipse 151,$((226 - l)) 14,7 0,360" 4
    part "$d/08.png" "$COLLAR" "roundrectangle 90,$((150 + b)) 166,$((164 + b)) 6,6" 4
    part "$d/09.png" '#ffd23c' "circle 128,$((170 + b)) 128,$((162 + b))" 3
    part "$d/10.png" "$FUR" "circle 128,$((106 + b)) 128,$((54 + b))"
    part "$d/11.png" "$FUR_D" "ellipse 78,$((112 + b)) 18,38 0,360" 6
    part "$d/12.png" "$FUR_D" "ellipse 178,$((112 + b)) 18,38 0,360" 6
    part "$d/13.png" "$CREAM" "ellipse 128,$((134 + b)) 32,24 0,360" 6
    if [[ $mouth -eq 1 ]]; then
      part "$d/14.png" '#a01a24' "ellipse 128,$((150 + b)) 22,16 0,360" 4
      flat "$d/15.png" -fill white -draw "polygon 110,$((138 + b)) 118,$((138 + b)) 114,$((148 + b))" \
        -draw "polygon 138,$((138 + b)) 146,$((138 + b)) 142,$((148 + b))" \
        -draw "polygon 112,$((164 + b)) 120,$((164 + b)) 116,$((156 + b))" \
        -draw "polygon 136,$((164 + b)) 144,$((164 + b)) 140,$((156 + b))"
    fi
    part "$d/16.png" "$NOSE" "ellipse 128,$((122 + b)) 13,9 0,360" 4
    if [[ $eyes == x ]]; then
      flat "$d/17.png" -stroke "$NOSE" -strokewidth 6 \
        -draw "line 98,$((90 + b)) 114,$((106 + b))" -draw "line 114,$((90 + b)) 98,$((106 + b))" \
        -draw "line 142,$((90 + b)) 158,$((106 + b))" -draw "line 158,$((90 + b)) 142,$((106 + b))"
    else
      part "$d/17.png" "$NOSE" "circle 106,$((98 + b)) 106,$((89 + b))" 3
      part "$d/18.png" "$NOSE" "circle 150,$((98 + b)) 150,$((89 + b))" 3
      flat "$d/19.png" -fill 'rgba(255,255,255,0.9)' \
        -draw "circle 103,$((95 + b)) 103,$((92 + b))" -draw "circle 147,$((95 + b)) 147,$((92 + b))"
    fi
  fi
  stack "$d/raw.png" "$d"/[0-9]*.png
  outline "$d/raw.png" "$out"
}

dog_sheet() {
  local d=$W/dog
  mkdir -p "$d"
  local i v
  local -a L=(0 0 12 0) R=(12 0 0 0) B=(0 -4 0 -4) T=(-14 0 14 0) SL=(-10 0 10 0)
  for i in 0 1 2 3; do
    dog front "$d/down$i.png" "${B[i]}" "${L[i]}" "${R[i]}" 0 0 o &
    dog back "$d/up$i.png" "${B[i]}" "${L[i]}" "${R[i]}" "${T[i]}" 0 o &
    dog side "$d/left$i.png" "${B[i]}" "${SL[i]}" "${SL[i]}" "${T[i]}" 0 o &
  done
  dog front "$d/bite0.png" 0 0 0 0 1 o &
  dog front "$d/bite1.png" 8 6 6 0 1 o &
  dog front "$d/bite2.png" 4 0 0 0 0 o &
  dog front "$d/die0.png" 0 0 0 0 1 x &
  wait
  for i in 0 1 2 3; do magick "$d/left$i.png" -flop "$d/right$i.png"; done
  cp "$d/bite0.png" "$d/bite3.png"
  magick "$d/die0.png" -background none -rotate 90 -gravity center -extent ${S}x${S} "$d/die1.png"
  magick "$d/die1.png" -channel A -evaluate multiply 0.55 +channel "$d/die2.png"
  smoke "$d/die3.png" 128 150 60 0.6
  for f in "$d"/{down,up,left,right,bite,die}[0-3].png; do down "$f" 64 "${f%.png}_64.png"; done
  for v in down up left right bite die; do row "$d/row_$v.png" "$d/${v}"{0,1,2,3}_64.png; done
  magick "$d"/row_{down,up,left,right,bite,die}.png -append +repage "$OUT_DIR/dog_sheet.png"
}
