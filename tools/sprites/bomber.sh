# shellcheck shell=bash
# Bomber sheet: bomber_base.png. Sourced by placeholder_sprites.sh.

# Bomber: an original demolition worker (hard hat + headlamp, goggles, respirator,
# padded suit). Neutral light greys so Sprite.color tints it per player.
SUIT='#e6e6ec'; MID='#b4b4c0'; DARK='#55555f'; FAR='#3e3e48'; HAT='#f4f4f4'; GLASS='#d4ecf8'

# bomber VIEW OUT BOB L R AL AR
#   front/back: L/R = left/right boot lift; side (facing left): L/R = near/far boot x-offset
bomber() {
  local view=$1 out=$2 b=$3 l=$4 r=$5 al=$6 ar=$7
  local d
  d=$W/bf_$(basename "$out" .png)
  mkdir -p "$d"
  flat "$d/00.png" -fill 'rgba(0,0,0,0.38)' -draw "ellipse 128,238 56,11 0,360" -blur 0x5
  if [[ $view == side ]]; then
    # Passing frames (both offsets 0) lift the near foot; l=1 marks "lift the far foot".
    local nl=0 fl=0
    if [[ $l -eq 0 && $r -eq 0 ]]; then nl=10; fi
    if [[ $l -eq 1 ]]; then l=0; fl=10; fi
    part "$d/01.png" "$FAR" "ellipse $((120 + r)),$((222 - fl)) 26,14 0,360" 6
    part "$d/02.png" "$MID" "roundrectangle $((112 + r)),$((186 + b)) $((136 + r)),$((220 - fl)) 10,10" 6
    part "$d/03.png" "$MID" "roundrectangle $((118 + l)),$((186 + b)) $((142 + l)),$((220 - nl)) 10,10" 6
    part "$d/04.png" "$DARK" "ellipse $((126 + l)),$((224 - nl)) 28,15 0,360" 6
    part "$d/05.png" "$MID" "roundrectangle 150,$((132 + b)) 186,$((196 + b)) 12,12" 8
    part "$d/06.png" "$SUIT" "roundrectangle 86,$((128 + b)) 170,$((212 + b)) 30,30"
    part "$d/07.png" "$DARK" "rectangle 88,$((190 + b)) 168,$((202 + b))" 4
    part "$d/08.png" "$SUIT" "ellipse $((126 + al)),$((166 + b)) 15,30 0,360" 8
    part "$d/09.png" "$DARK" "circle $((126 + al)),$((198 + b)) $((126 + al)),$((184 + b))" 6
    part "$d/10.png" "$SUIT" "ellipse 124,$((100 + b)) 52,48 0,360"
    part "$d/11.png" "$DARK" "rectangle 96,$((98 + b)) 176,$((110 + b))" 4
    part "$d/12.png" "$DARK" "ellipse 86,$((104 + b)) 14,21 0,360" 5
    part "$d/13.png" "$GLASS" "ellipse 82,$((104 + b)) 8,15 0,360" 4
    part "$d/14.png" "$MID" "roundrectangle 64,$((124 + b)) 104,$((148 + b)) 10,10" 6
    part "$d/15.png" "$DARK" "circle 64,$((136 + b)) 64,$((126 + b))" 5
    part "$d/16.png" "$HAT" "ellipse 124,$((80 + b)) 58,44 180,360" 12
    part "$d/17.png" "$HAT" "ellipse 112,$((82 + b)) 78,13 0,360" 6
    part "$d/18.png" '#fff1b8' "circle 70,$((66 + b)) 70,$((55 + b))" 5
    flat "$d/19.png" -fill 'rgba(255,255,255,0.85)' -draw "ellipse 78,$((96 + b)) 3,5 0,360"
  else
    part "$d/01.png" "$DARK" "ellipse 100,$((222 - l)) 24,15 0,360" 6
    part "$d/02.png" "$DARK" "ellipse 156,$((222 - r)) 24,15 0,360" 6
    part "$d/03.png" "$MID" "roundrectangle 88,$((188 + b)) 114,$((218 - l)) 10,10" 6
    part "$d/04.png" "$MID" "roundrectangle 142,$((188 + b)) 168,$((218 - r)) 10,10" 6
    part "$d/05.png" "$SUIT" "roundrectangle 76,$((128 + b)) 180,$((212 + b)) 30,30"
    part "$d/06.png" "$DARK" "rectangle 78,$((190 + b)) 178,$((202 + b))" 4
    part "$d/07.png" "$SUIT" "ellipse 66,$((166 + b + al)) 15,28 0,360" 8
    part "$d/08.png" "$SUIT" "ellipse 190,$((166 + b + ar)) 15,28 0,360" 8
    part "$d/09.png" "$DARK" "circle 64,$((196 + b + al)) 64,$((182 + b + al))" 6
    part "$d/10.png" "$DARK" "circle 192,$((196 + b + ar)) 192,$((182 + b + ar))" 6
    part "$d/11.png" "$SUIT" "ellipse 128,$((100 + b)) 56,48 0,360"
    part "$d/12.png" "$DARK" "rectangle 72,$((98 + b)) 184,$((110 + b))" 4
    if [[ $view == front ]]; then
      part "$d/13.png" '#c8c8d0' "roundrectangle 118,$((188 + b)) 138,$((204 + b)) 3,3" 3
      part "$d/14.png" "$DARK" "circle 104,$((104 + b)) 104,$((84 + b))" 5
      part "$d/15.png" "$DARK" "circle 152,$((104 + b)) 152,$((84 + b))" 5
      part "$d/16.png" "$GLASS" "circle 104,$((104 + b)) 104,$((90 + b))" 4
      part "$d/17.png" "$GLASS" "circle 152,$((104 + b)) 152,$((90 + b))" 4
      part "$d/18.png" "$MID" "roundrectangle 108,$((124 + b)) 148,$((150 + b)) 10,10" 6
      part "$d/19.png" "$DARK" "circle 128,$((138 + b)) 128,$((128 + b))" 5
      flat "$d/1a.png" -fill 'rgba(255,255,255,0.85)' \
        -draw "ellipse 98,$((98 + b)) 4,6 0,360" -draw "ellipse 146,$((98 + b)) 4,6 0,360"
      part "$d/20.png" "$HAT" "ellipse 128,$((80 + b)) 60,44 180,360" 12
      part "$d/21.png" "$HAT" "ellipse 128,$((82 + b)) 74,14 0,360" 6
      part "$d/22.png" '#fff1b8' "circle 128,$((60 + b)) 128,$((48 + b))" 5
      flat "$d/23.png" -fill 'rgba(255,255,255,0.9)' -draw "ellipse 124,$((56 + b)) 4,3 0,360"
    else
      part "$d/13.png" "$MID" "roundrectangle 94,$((132 + b)) 162,$((198 + b)) 18,18" 8
      part "$d/14.png" "$DARK" "rectangle 100,$((150 + b)) 156,$((158 + b))" 3
      part "$d/20.png" "$HAT" "ellipse 128,$((80 + b)) 60,44 180,360" 12
      part "$d/21.png" "$HAT" "ellipse 128,$((82 + b)) 74,14 0,360" 6
      part "$d/22.png" "$HAT" "roundrectangle 120,$((38 + b)) 136,$((80 + b)) 6,6" 4
    fi
  fi
  stack "$d/raw.png" "$d"/[0-9]*.png
  cp "$d/raw.png" "${out%.png}_raw.png"
  outline "$d/raw.png" "$out"
}

bomber_sheet() {
  local d=$W/bomber
  mkdir -p "$d"
  blank 64 "$d/empty.png"

  bomber front "$d/front0.png" 0 0 0 0 0
  # Idle bounce: squash and stretch anchored at the feet.
  local i=0 hw
  for hw in "100 100" "101.5 97" "103 94" "101.5 97"; do
    set -- $hw
    magick "$d/front0.png" -resize "$1%x$2%!" -background none -gravity south \
      -extent ${S}x${S} "$d/idle$i.png"
    down "$d/idle$i.png" 64 "$d/idle${i}_64.png"
    i=$((i + 1))
  done

  # Walk cycles: contact, step, contact, other step (body rises on the step frames).
  bomber front "$d/down1.png" -6 14 0 10 -10
  bomber front "$d/down3.png" -6 0 14 -10 10
  bomber back "$d/up0.png" 0 0 0 0 0
  bomber back "$d/up1.png" -6 14 0 -10 10
  bomber back "$d/up3.png" -6 0 14 10 -10
  bomber side "$d/left0.png" 0 -22 22 14 0
  bomber side "$d/left1.png" -6 0 0 0 0
  bomber side "$d/left2.png" 0 22 -22 -14 0
  bomber side "$d/left3.png" -6 1 0 0 0
  cp "$d/front0.png" "$d/down0.png"; cp "$d/front0.png" "$d/down2.png"
  cp "$d/up0.png" "$d/up2.png"
  local f dir
  for f in 0 1 2 3; do
    magick "$d/left$f.png" -flop "$d/right$f.png"
    for dir in down up left right; do down "$d/$dir$f.png" 64 "$d/${dir}${f}_64.png"; done
  done

  # Death: electrocuted flash, x-ray, charred, collapse, ash pile with smoke, fading smoke.
  local raw=$d/front0_raw.png
  flat "$d/bolts.png" -fill none -stroke '#fff6a0' -strokewidth 7 \
    -draw "polyline 40,60 62,92 48,104 74,140" -draw "polyline 214,50 192,86 210,98 184,136" \
    -draw "polyline 30,170 58,176 44,196 70,204" -draw "polyline 226,164 198,176 214,192 188,208" \
    \( +clone -blur 0x6 \) -compose Screen -composite
  magick "$raw" -fill '#d8f0ff' -colorize 55 -modulate 130 "$d/d0a.png"
  outline "$d/d0a.png" "$d/d0b.png"; stack "$d/death0.png" "$d/d0b.png" "$d/bolts.png"
  magick "$raw" -channel RGB -negate +channel -fill '#203040' -colorize 30 "$d/d1a.png"
  outline "$d/d1a.png" "$d/d1b.png"; magick "$d/bolts.png" -flop "$d/bolts2.png"
  stack "$d/death1.png" "$d/d1b.png" "$d/bolts2.png"
  magick "$raw" -modulate 32,20 "$d/d2a.png"; outline "$d/d2a.png" "$d/d2b.png"
  smoke "$d/s2.png" 128 40 22 0.55; stack "$d/death2.png" "$d/d2b.png" "$d/s2.png"
  magick "$d/d2a.png" -resize 118%x62%! -background none -gravity south -extent ${S}x${S} "$d/d3a.png"
  outline "$d/d3a.png" "$d/d3b.png"; smoke "$d/s3.png" 128 90 34 0.6
  stack "$d/death3.png" "$d/d3b.png" "$d/s3.png"
  part "$d/ash.png" '#3a3634' "ellipse 128,226 62,20 0,360" 6
  smoke "$d/s4.png" 128 150 52 0.7; stack "$d/death4.png" "$d/ash.png" "$d/s4.png"
  smoke "$d/s5.png" 128 120 60 0.35
  magick "$d/ash.png" -channel A -evaluate multiply 0.4 +channel "$d/ash5.png"
  stack "$d/death5.png" "$d/ash5.png" "$d/s5.png"
  for f in 0 1 2 3 4 5; do down "$d/death$f.png" 64 "$d/death${f}_64.png"; done

  local e=$d/empty.png
  row "$d/r0.png" "$d"/idle{0,1,2,3}_64.png "$e" "$e"
  row "$d/r1.png" "$d"/down{0,1,2,3}_64.png "$e" "$e"
  row "$d/r2.png" "$d"/up{0,1,2,3}_64.png "$e" "$e"
  row "$d/r3.png" "$d"/left{0,1,2,3}_64.png "$e" "$e"
  row "$d/r4.png" "$d"/right{0,1,2,3}_64.png "$e" "$e"
  row "$d/r5.png" "$d"/death{0,1,2,3,4,5}_64.png
  magick "$d"/r{0,1,2,3,4,5}.png -append "$OUT_DIR/bomber_base.png"
}
