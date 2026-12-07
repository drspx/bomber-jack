# shellcheck shell=bash
# Ghost hazard sheet: ghost_sheet.png. Sourced by placeholder_sprites.sh.

# Ghost: a glossy red arcade ghost with a scalloped skirt. Same layout as dog_sheet.png (4 cols x
# 6 rows of 64x64): rows walk down / up / left / right, gobble (jaws open wide), death (scared blue fade).
G_BODY='#e8281e'

# ghost VIEW OUT BOB WAVE MOUTH(0/1) BODYCOLOR LOOK(-1 left,0 centre,1 right)
# The skirt scallops shift by WAVE px so the hem ripples while it glides.
ghost() {
  local view=$1 out=$2 b=$3 w=$4 mouth=$5 col=$6 look=$7
  local d x
  d=$(mktemp -d "$W/ghost.XXXXXX")
  flat "PNG32:$d/00.png" -fill 'rgba(0,0,0,0.38)' -draw "ellipse 128,236 70,12 0,360" -blur 0x5
  local skirt="circle 128,$((112 + b)) 128,$((44 + b)) rectangle 58,$((112 + b)) 198,$((196 + b))"
  local hem=""
  for x in 74 102 128 154 182; do
    hem+="circle $((x + w)),$((196 + b)) $((x + w)),$((176 + b)) "
  done
  part "$d/01.png" "$col" "$skirt $hem" 10
  flat "$d/02.png" -fill 'rgba(255,255,255,0.35)' -draw "ellipse 98,$((70 + b)) 22,12 -30,330" -blur 0x2
  if [[ $view == back ]]; then
    :
  else
    local ex=$((look * 10))
    flat "$d/03.png" -fill white -draw "ellipse $((96 + ex / 2)),$((100 + b)) 20,26 0,360" \
      -draw "ellipse $((160 + ex / 2)),$((100 + b)) 20,26 0,360"
    flat "$d/04.png" -fill '#1a2cc8' -draw "circle $((100 + ex)),$((108 + b)) $((100 + ex)),$((94 + b))" \
      -draw "circle $((164 + ex)),$((108 + b)) $((164 + ex)),$((94 + b))"
    if [[ $mouth -eq 1 ]]; then
      part "$d/05.png" '#3a0610' "ellipse 128,$((156 + b)) 40,26 0,360" 4
      flat "$d/06.png" -fill white \
        -draw "polygon 96,$((140 + b)) 112,$((140 + b)) 104,$((158 + b))" \
        -draw "polygon 120,$((140 + b)) 136,$((140 + b)) 128,$((158 + b))" \
        -draw "polygon 144,$((140 + b)) 160,$((140 + b)) 152,$((158 + b))"
    fi
  fi
  stack "$d/raw.png" "$d"/[0-9]*.png
  outline "$d/raw.png" "$out"
}

ghost_sheet() {
  local d=$W/ghost
  mkdir -p "$d"
  local i
  local -a B=(0 -6 0 -6) WV=(-8 0 8 0)
  for i in 0 1 2 3; do
    ghost front "$d/down$i.png" "${B[i]}" "${WV[i]}" 0 "$G_BODY" 0 &
    ghost back "$d/up$i.png" "${B[i]}" "${WV[i]}" 0 "$G_BODY" 0 &
    ghost front "$d/left$i.png" "${B[i]}" "${WV[i]}" 0 "$G_BODY" -1 &
    ghost front "$d/right$i.png" "${B[i]}" "${WV[i]}" 0 "$G_BODY" 1 &
  done
  ghost front "$d/bite0.png" 4 -8 1 "$G_BODY" 0 &
  ghost front "$d/bite1.png" 10 8 0 "$G_BODY" 0 &
  ghost front "$d/bite2.png" 4 -8 1 "$G_BODY" 0 &
  ghost front "$d/bite3.png" 0 8 0 "$G_BODY" 0 &
  ghost front "$d/die0.png" 0 0 0 '#2038e0' 0 &
  wait
  magick "$d/die0.png" -channel A -evaluate multiply 0.75 +channel "$d/die1.png"
  magick "$d/die0.png" -channel A -evaluate multiply 0.5 +channel "$d/die2.png"
  smoke "$d/die3.png" 128 150 70 0.6
  for f in "$d"/{down,up,left,right,bite,die}[0-3].png; do down "$f" 64 "${f%.png}_64.png"; done
  for v in down up left right bite die; do row "$d/row_$v.png" "$d/${v}"{0,1,2,3}_64.png; done
  magick "$d"/row_{down,up,left,right,bite,die}.png -append +repage "$OUT_DIR/ghost_sheet.png"
}
