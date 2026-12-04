# shellcheck shell=bash
# Gorilla hazard sheet: gorilla_sheet.png. Sourced by placeholder_sprites.sh.

# Gorilla: hulking knuckle-walking silverback. Same layout as dog_sheet.png (4 cols x 6 rows of
# 64x64): rows walk down / up / left / right, punch (facing camera: fists up, then slam), death.
G_FUR='#3c3c46'; G_FUR_D='#25252c'; G_SKIN='#76707e'; G_SILVER='#a8a8b6'; G_EYE='#120e10'

# gorilla VIEW OUT BOB L R ARMS(down/up/slam) EYES(o/x)
gorilla() {
  local view=$1 out=$2 b=$3 l=$4 r=$5 arms=$6 eyes=$7
  local d
  d=$(mktemp -d "$W/gorilla.XXXXXX")
  flat "PNG32:$d/00.png" -fill 'rgba(0,0,0,0.4)' -draw "ellipse 128,236 84,12 0,360" -blur 0x5
  if [[ $view == side ]]; then
    part "$d/01.png" "$G_FUR_D" "roundrectangle $((60 + r)),$((120 + b)) $((90 + r)),228 14,14" 6
    part "$d/02.png" "$G_FUR_D" "roundrectangle $((170 - r)),$((168 + b)) $((198 - r)),228 12,12" 6
    part "$d/03.png" "$G_FUR" "ellipse 140,$((146 + b)) 74,54 0,360"
    part "$d/04.png" "$G_SILVER" "ellipse 160,$((122 + b)) 40,18 0,360" 10
    part "$d/05.png" "$G_FUR" "roundrectangle $((182 - l)),$((170 + b)) $((212 - l)),230 12,12" 6
    part "$d/06.png" "$G_FUR" "roundrectangle $((76 + l)),$((118 + b)) $((108 + l)),230 15,15" 6
    part "$d/07.png" "$G_SKIN" "ellipse $((92 + l)),228 20,9 0,360" 4
    part "$d/08.png" "$G_FUR" "circle 74,$((100 + b)) 74,$((64 + b))"
    part "$d/09.png" "$G_SKIN" "ellipse 52,$((112 + b)) 24,22 0,360" 6
    part "$d/10.png" "$G_FUR_D" "ellipse 60,$((88 + b)) 24,8 0,360" 4
    part "$d/11.png" "$G_EYE" "circle 52,$((96 + b)) 52,$((90 + b))" 3
    flat "$d/12.png" -fill "$G_EYE" -draw "circle 34,$((112 + b)) 34,$((108 + b))"
  elif [[ $view == back ]]; then
    part "$d/01.png" "$G_FUR_D" "ellipse 104,$((220 - l)) 20,14 0,360" 5
    part "$d/02.png" "$G_FUR_D" "ellipse 152,$((220 - r)) 20,14 0,360" 5
    part "$d/03.png" "$G_FUR" "roundrectangle 38,$((100 + b + l)) 76,$((228 - l)) 18,18" 6
    part "$d/04.png" "$G_FUR" "roundrectangle 180,$((100 + b + r)) 218,$((228 - r)) 18,18" 6
    part "$d/05.png" "$G_FUR" "ellipse 128,$((150 + b)) 72,64 0,360"
    part "$d/06.png" "$G_SILVER" "ellipse 128,$((150 + b)) 42,40 0,360" 12
    part "$d/07.png" "$G_FUR" "circle 128,$((80 + b)) 128,$((42 + b))"
  else
    part "$d/01.png" "$G_FUR_D" "ellipse 104,$((216 - l)) 18,16 0,360" 5
    part "$d/02.png" "$G_FUR_D" "ellipse 152,$((216 - r)) 18,16 0,360" 5
    part "$d/03.png" "$G_FUR" "ellipse 128,$((150 + b)) 70,64 0,360"
    part "$d/04.png" "$G_SKIN" "ellipse 128,$((160 + b)) 38,36 0,360" 10
    case $arms in
      up)
        part "$d/05.png" "$G_FUR" "roundrectangle 34,$((24 + b)) 72,$((130 + b)) 18,18" 6
        part "$d/06.png" "$G_FUR" "roundrectangle 184,$((24 + b)) 222,$((130 + b)) 18,18" 6
        part "$d/07.png" "$G_SKIN" "circle 53,$((26 + b)) 53,$((6 + b))" 5
        part "$d/08.png" "$G_SKIN" "circle 203,$((26 + b)) 203,$((6 + b))" 5
        ;;
      slam)
        part "$d/05.png" "$G_FUR" "roundrectangle 22,$((140 + b)) 76,$((226 + b)) 18,18" 6
        part "$d/06.png" "$G_FUR" "roundrectangle 180,$((140 + b)) 234,$((226 + b)) 18,18" 6
        part "$d/07.png" "$G_SKIN" "ellipse 46,228 26,12 0,360" 5
        part "$d/08.png" "$G_SKIN" "ellipse 210,228 26,12 0,360" 5
        flat "$d/09.png" -fill 'rgba(150,130,90,0.55)' -draw "ellipse 40,236 36,12 0,360" \
          -draw "ellipse 216,236 36,12 0,360" -blur 0x4
        ;;
      *)
        part "$d/05.png" "$G_FUR" "roundrectangle 42,$((106 + b + r)) 80,$((226 - r)) 18,18" 6
        part "$d/06.png" "$G_FUR" "roundrectangle 176,$((106 + b + l)) 214,$((226 - l)) 18,18" 6
        part "$d/07.png" "$G_SKIN" "ellipse 61,$((228 - r)) 21,9 0,360" 4
        part "$d/08.png" "$G_SKIN" "ellipse 195,$((228 - l)) 21,9 0,360" 4
        ;;
    esac
    part "$d/10.png" "$G_FUR" "circle 128,$((80 + b)) 128,$((38 + b))"
    part "$d/11.png" "$G_SKIN" "ellipse 128,$((94 + b)) 28,24 0,360" 6
    part "$d/12.png" "$G_FUR_D" "ellipse 128,$((70 + b)) 32,9 0,360" 4
    flat "$d/13.png" -fill "$G_EYE" -draw "ellipse 120,$((96 + b)) 4,3 0,360" \
      -draw "ellipse 136,$((96 + b)) 4,3 0,360" -stroke "$G_EYE" -strokewidth 3 -fill none \
      -draw "line 116,$((108 + b)) 140,$((108 + b))"
    if [[ $eyes == x ]]; then
      flat "$d/14.png" -stroke "$G_EYE" -strokewidth 5 \
        -draw "line 104,$((74 + b)) 118,$((88 + b))" -draw "line 118,$((74 + b)) 104,$((88 + b))" \
        -draw "line 138,$((74 + b)) 152,$((88 + b))" -draw "line 152,$((74 + b)) 138,$((88 + b))"
    else
      part "$d/14.png" "$G_EYE" "circle 112,$((80 + b)) 112,$((73 + b))" 3
      part "$d/15.png" "$G_EYE" "circle 144,$((80 + b)) 144,$((73 + b))" 3
    fi
  fi
  stack "$d/raw.png" "$d"/[0-9]*.png
  outline "$d/raw.png" "$out"
}

gorilla_sheet() {
  local d=$W/gorilla
  mkdir -p "$d"
  local i v
  local -a L=(0 0 12 0) R=(12 0 0 0) B=(0 -4 0 -4) SL=(-10 0 10 0)
  for i in 0 1 2 3; do
    gorilla front "$d/down$i.png" "${B[i]}" "${L[i]}" "${R[i]}" down o &
    gorilla back "$d/up$i.png" "${B[i]}" "${L[i]}" "${R[i]}" down o &
    gorilla side "$d/left$i.png" "${B[i]}" "${SL[i]}" "${SL[i]}" down o &
  done
  gorilla front "$d/bite0.png" -6 0 0 up o &
  gorilla front "$d/bite1.png" 8 0 0 slam o &
  gorilla front "$d/bite2.png" -6 0 0 up o &
  gorilla front "$d/bite3.png" 8 0 0 slam o &
  gorilla front "$d/die0.png" 0 0 0 up x &
  wait
  for i in 0 1 2 3; do magick "$d/left$i.png" -flop "$d/right$i.png"; done
  magick "$d/die0.png" -background none -rotate 90 -gravity center -extent ${S}x${S} "$d/die1.png"
  magick "$d/die1.png" -channel A -evaluate multiply 0.55 +channel "$d/die2.png"
  smoke "$d/die3.png" 128 150 70 0.6
  for f in "$d"/{down,up,left,right,bite,die}[0-3].png; do down "$f" 64 "${f%.png}_64.png"; done
  for v in down up left right bite die; do row "$d/row_$v.png" "$d/${v}"{0,1,2,3}_64.png; done
  magick "$d"/row_{down,up,left,right,bite,die}.png -append +repage "$OUT_DIR/gorilla_sheet.png"
}
