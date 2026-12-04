#!/usr/bin/env bash
# Procedural placeholder sprite sheets built with ImageMagick only (no AI model needed).
# Renders every frame at 4x (256 px) with "clay" shading, then downsamples to the exact
# grid sizes in assets/sprites/MANIFEST.md. Intermediates live in a temp dir.
#
# Usage: tools/sprites/placeholder_sprites.sh [out_dir] [sheet...]   (default: assets/sprites, all)
#   sheets: arena_classic arena_park arena_ice arena_lava bomber_base fx_sheet items_sheet dog_sheet
set -euo pipefail

OUT_DIR=${1:-assets/sprites}
W=$(mktemp -d)
trap 'rm -rf "$W"' EXIT
S=256
FONT="/System/Library/Fonts/Supplemental/Arial Black.ttf"

# part OUT COLOR DRAW [BLUR]: filled shape with soft top-left lighting (pre-rendered CGI look).
part() {
  magick -size ${S}x${S} xc:none -fill "$2" -draw "$3" \
    \( +clone -alpha extract -blur 0x"${4:-10}" -shade 120x30 -sigmoidal-contrast 5,50% \) \
    \( -clone 0 -clone 1 -compose HardLight -composite \) -delete 1 \
    +swap -compose DstIn -composite "$1"
}
# flat OUT ARGS...: unshaded drawing on a transparent canvas.
flat() { local out=$1; shift; magick -size ${S}x${S} xc:none "$@" "$out"; }
# stack OUT LAYERS...: flatten layers bottom-to-top.
stack() { local out=$1; shift; magick "$@" -background none -layers flatten "$out"; }
# outline IN OUT: dark silhouette rim so sprites read on any floor.
outline() {
  magick "$1" \( +clone -alpha extract -morphology Dilate Disk:6 \
    -background '#16161d' -alpha shape \) +swap -background none -layers flatten "$2"
}
down() { magick "$1" -filter Lanczos -resize "$2x$2" "$3"; }
row() { local out=$1; shift; magick "$@" +append "$out"; }
blank() { magick -size "$1x$1" xc:none "$2"; }

########################################################################################
# Arena tiles
########################################################################################
rivet() { part "$1" "$2" "circle $3,$4 $3,$(($4 - 9))" 3; }

arena() {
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
  stack "$d/crate.png" "$d/c_front.png" "$d/c_top.png" "$d/c_lines.png"

  for n in floor hard crate; do down "$d/$n.png" 64 "$d/${n}64.png"; done
  row "$OUT_DIR/arena_classic.png" "$d/floor64.png" "$d/hard64.png" "$d/crate64.png"
}

########################################################################################
# Bomber: an original demolition worker (hard hat + headlamp, goggles, respirator,
# padded suit). Neutral light greys so Sprite.color tints it per player.
########################################################################################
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

smoke() { # out cx cy r alpha
  local q=$(($4 * 2 / 3)) h=$(($4 / 3))
  flat "$1" -fill "rgba(70,66,64,$5)" -draw "circle $2,$3 $2,$(($3 - $4))" \
    -draw "circle $(($2 - q)),$(($3 + h)) $(($2 - q)),$(($3 - h))" \
    -draw "circle $(($2 + q)),$(($3 + h)) $(($2 + q)),$(($3 - h))" -blur 0x5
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

########################################################################################
# FX: bomb pulse, explosion center / beam / end-cap (4 frames each)
########################################################################################
# Per-frame flame layer half-heights (outer mid inner), colours and opacity: plasma -> smoke.
FL_H=("92 64 34" "82 56 26" "66 40 14" "48 28 0")
FL_C=("#ff6a00 #ffc21e #fffbe6" "#ff5a00 #ffb01a #fff2b0" "#e04000 #ff8a10 #ffd060" "#6e625c #8a7c72 #000000")
FL_A=("1 1 1" "1 1 1" "0.95 0.95 0.9" "0.7 0.6 0")

flame_layers() { # out kind frame
  local out=$1 kind=$2 f=$3 d=$W/fx
  local hs cs as
  read -r -a hs <<<"${FL_H[$f]}"; read -r -a cs <<<"${FL_C[$f]}"; read -r -a as <<<"${FL_A[$f]}"
  local layers=() k
  for k in 0 1 2; do
    local h=${hs[$k]} c=${cs[$k]} a=${as[$k]} shape=()
    [[ $h -eq 0 ]] && continue
    case $kind in
      center) shape=(-draw "rectangle 0,$((128 - h)) 255,$((128 + h))"
                     -draw "rectangle $((128 - h)),0 $((128 + h)),255"
                     -draw "circle 128,128 128,$((128 - h * 3 / 2))") ;;
      beam) shape=(-draw "rectangle -20,$((128 - h)) 275,$((128 + h))") ;;
      tip) shape=(-draw "rectangle -20,$((128 - h)) 140,$((128 + h))"
                  -draw "ellipse 140,128 $((h * 13 / 10 + 20)),$h 0,360") ;;
    esac
    magick -size ${S}x${S} xc:none -virtual-pixel edge -fill "$c" "${shape[@]}" \
      -spread 5 -blur 0x7 -channel A -evaluate multiply "$a" +channel "$d/l_${kind}_${f}_$k.png"
    layers+=("$d/l_${kind}_${f}_$k.png")
  done
  if [[ $f -eq 0 && $kind == center ]]; then
    flat "$d/spark.png" -fill '#fffbe6' -draw "circle 40,40 40,46" -draw "circle 214,52 214,57" \
      -draw "circle 30,210 30,215" -draw "circle 220,220 220,226" -blur 0x2
    layers+=("$d/spark.png")
  fi
  stack "$out" "${layers[@]}"
}

fx_sheet() {
  local d=$W/fx
  mkdir -p "$d"
  # Bomb: glossy black iron sphere, steel cap, rope fuse, flickering spark, reddening glow.
  local f r sp kind GLOW=(0 0.1 0.2 0.32)
  for f in 0 1 2 3; do
    r=$((72 + (f == 2 ? 6 : f % 2 * 3)))
    sp=$(( (f * 7 + 12) % 22 + 10 ))
    flat "$d/b_sh$f.png" -fill 'rgba(0,0,0,0.4)' -draw "ellipse 124,232 62,11 0,360" -blur 0x5
    part "$d/b_body$f.png" '#2b2b36' "circle 124,150 124,$((150 - r))" 22
    flat "$d/b_glow$f.png" -fill "rgba(255,40,20,${GLOW[$f]})" -draw "circle 124,150 124,$((150 - r))" -blur 0x8
    flat "$d/b_hi$f.png" -fill 'rgba(255,255,255,0.75)' -draw "ellipse 98,118 18,11 0,360" -blur 0x3
    part "$d/b_cap$f.png" '#8e8e9a' "roundrectangle 150,66 186,94 6,6" 5
    flat "$d/b_fuse$f.png" -fill none -stroke '#c9a066' -strokewidth 8 -draw "path 'M 170,70 C 176,44 196,40 204,28'"
    flat "$d/b_spark$f.png" -fill '#ff9a1a' -draw "circle 206,26 206,$((26 - sp))" \
      -fill '#fff6c0' -draw "circle 206,26 206,$((26 - sp / 2))" -blur 0x3
    stack "$d/bomb$f.png" "$d/b_sh$f.png" "$d/b_body$f.png" "$d/b_glow$f.png" "$d/b_hi$f.png" \
      "$d/b_cap$f.png" "$d/b_fuse$f.png"
    outline "$d/bomb$f.png" "$d/bomb_o$f.png"
    stack "$d/bomb_s$f.png" "$d/bomb_o$f.png" "$d/b_spark$f.png"
    down "$d/bomb_s$f.png" 64 "$d/bomb${f}_64.png"
    for kind in center beam tip; do
      flame_layers "$d/$kind$f.png" "$kind" "$f"
      down "$d/$kind$f.png" 64 "$d/${kind}${f}_64.png"
    done
  done
  row "$d/r0.png" "$d"/bomb{0,1,2,3}_64.png
  row "$d/r1.png" "$d"/center{0,1,2,3}_64.png
  row "$d/r2.png" "$d"/beam{0,1,2,3}_64.png
  row "$d/r3.png" "$d"/tip{0,1,2,3}_64.png
  magick "$d"/r{0,1,2,3}.png -append "$OUT_DIR/fx_sheet.png"
}

########################################################################################
# Items: 13 icons, 48x48, indices match SCH powerup ids
########################################################################################
item() { # idx bg layers...
  local i=$1 bg=$2 d=$W/items
  shift 2
  part "$d/bg$i.png" "$bg" "roundrectangle 10,10 246,246 36,36" 16
  flat "$d/bgl$i.png" -fill none -stroke 'rgba(255,255,255,0.55)' -strokewidth 6 \
    -draw "roundrectangle 20,20 236,236 28,28"
  stack "$d/i$i.png" "$d/bg$i.png" "$d/bgl$i.png" "$@"
  outline "$d/i$i.png" "$d/io$i.png"
  down "$d/io$i.png" 48 "$d/i${i}_48.png"
}

skull() { # out bone eye
  local d=$W/items t
  t=$(basename "$1" .png)
  part "$d/${t}_a.png" "$2" "circle 128,112 128,48" 10
  part "$d/${t}_b.png" "$2" "roundrectangle 86,140 170,200 16,16" 8
  flat "$d/${t}_c.png" -fill "$3" -draw "ellipse 102,116 20,22 0,360" -draw "ellipse 154,116 20,22 0,360" \
    -draw "polygon 128,140 118,160 138,160" -stroke "$3" -strokewidth 5 \
    -draw "line 108,178 108,200" -draw "line 128,178 128,200" -draw "line 148,178 148,200"
  stack "$1" "$d/${t}_a.png" "$d/${t}_b.png" "$d/${t}_c.png"
}

mini_bomb() { # out cx cy r
  local d=$W/items t
  t=$(basename "$1" .png)
  local fx=$(($2 + $4 * 3 / 4)) fy=$(($3 - $4 * 5 / 4))
  part "$d/${t}_a.png" '#26262e' "circle $2,$3 $2,$(($3 - $4))" 14
  flat "$d/${t}_b.png" -fill 'rgba(255,255,255,0.8)' \
    -draw "ellipse $(($2 - $4 / 3)),$(($3 - $4 / 3)) $(($4 / 4)),$(($4 / 6)) 0,360" \
    -fill none -stroke '#c9a066' -strokewidth 6 -draw "line $(($2 + $4 / 2)),$(($3 - $4 * 3 / 4)) $fx,$fy" \
    -stroke none -fill '#ffb020' -draw "circle $fx,$fy $fx,$((fy - 9))"
  stack "$1" "$d/${t}_a.png" "$d/${t}_b.png"
}

items_sheet() {
  local d=$W/items
  mkdir -p "$d"
  local FLAME="path 'M 128,36 C 170,88 196,130 184,170 C 174,210 82,210 72,170 C 62,130 102,110 128,36 Z'"
  local FLAME_IN="path 'M 128,96 C 150,130 162,150 156,172 C 150,194 106,194 100,172 C 96,150 114,134 128,96 Z'"

  mini_bomb "$d/e0.png" 120 144 62; item 0 '#3a66d8' "$d/e0.png"

  part "$d/e1a.png" '#ff6a10' "$FLAME" 10; part "$d/e1b.png" '#ffe060' "$FLAME_IN" 6
  item 1 '#2a3a8a' "$d/e1a.png" "$d/e1b.png"

  skull "$d/e2.png" '#f2efe6' '#2a2a30'; item 2 '#6a6a78' "$d/e2.png"

  part "$d/e3.png" '#8a4a20' "path 'M 96,48 L 150,48 L 150,140 L 206,156 C 224,162 224,200 206,204 L 70,204 C 60,204 58,190 62,176 L 96,140 Z'" 10
  flat "$d/e3b.png" -fill '#2a1a10' -draw "rectangle 60,196 214,212"
  item 3 '#2e9a46' "$d/e3.png" "$d/e3b.png"

  part "$d/e4.png" '#e03a3a' "path 'M 92,40 L 146,40 L 146,124 L 196,138 C 214,144 214,178 196,180 L 70,180 C 60,180 60,166 64,154 L 92,124 Z'" 10
  part "$d/e4b.png" '#3a3a44' "rectangle 66,180 206,192" 4
  part "$d/e4c.png" '#e8e8f0' "circle 88,212 88,194" 6; part "$d/e4d.png" '#e8e8f0' "circle 182,212 182,194" 6
  item 4 '#20a8c8' "$d/e4.png" "$d/e4b.png" "$d/e4c.png" "$d/e4d.png"

  part "$d/e5a.png" '#d82020' "ellipse 140,112 66,60 0,360" 12
  part "$d/e5b.png" '#d82020' "ellipse 82,132 26,34 0,360" 8
  part "$d/e5c.png" '#f4f4f4' "roundrectangle 98,168 170,214 10,10" 8
  item 5 '#f0c020' "$d/e5a.png" "$d/e5b.png" "$d/e5c.png"

  part "$d/e6.png" '#2e66e8' "roundrectangle 78,104 174,210 30,30" 10
  local fx fingers=()
  for fx in 84 110 136 162; do
    part "$d/e6f$fx.png" '#2e66e8' "roundrectangle $fx,46 $((fx + 22)),130 11,11" 6
    fingers+=("$d/e6f$fx.png")
  done
  part "$d/e6t.png" '#2e66e8' "ellipse 184,154 18,38 0,360" 6
  item 6 '#f0f0f4' "$d/e6.png" "${fingers[@]}" "$d/e6t.png"

  mini_bomb "$d/e7a.png" 66 162 32; mini_bomb "$d/e7b.png" 124 162 32; mini_bomb "$d/e7c.png" 182 162 32
  item 7 '#f08a20' "$d/e7a.png" "$d/e7b.png" "$d/e7c.png"

  part "$d/e8a.png" '#f0b000' "$FLAME" 10; part "$d/e8b.png" '#fff6b0' "$FLAME_IN" 6
  item 8 '#1e1e26' "$d/e8a.png" "$d/e8b.png"

  part "$d/e9a.png" '#3c3c48' "roundrectangle 82,92 174,222 18,18" 10
  flat "$d/e9b.png" -stroke '#9a9aa8' -strokewidth 6 -draw "line 150,92 176,34"
  part "$d/e9c.png" '#e02020' "circle 176,34 176,24" 4
  part "$d/e9d.png" '#e02020' "circle 128,138 128,114" 6
  part "$d/e9e.png" '#d0d0d8' "roundrectangle 100,176 156,196 6,6" 4
  item 9 '#5a7ab0' "$d/e9b.png" "$d/e9a.png" "$d/e9c.png" "$d/e9d.png" "$d/e9e.png"

  part "$d/e10.png" '#2f8cff' "path 'M 60,190 C 40,150 70,70 128,64 C 186,58 214,140 196,190 C 186,214 70,214 60,190 Z'" 16
  flat "$d/e10b.png" -fill 'rgba(255,255,255,0.8)' -draw "ellipse 104,104 18,11 0,360"
  item 10 '#f07ab8' "$d/e10.png" "$d/e10b.png"

  skull "$d/e11.png" '#a050e0' '#40ff60'; item 11 '#1a1a22' "$d/e11.png"

  magick -size ${S}x${S} xc:none -font "$FONT" -pointsize 190 -gravity center \
    -fill '#fff4c0' -stroke '#3a2a00' -strokewidth 6 -annotate +0+8 '?' "$d/e12.png"
  item 12 '#b040c0' "$d/e12.png"

  row "$OUT_DIR/items_sheet.png" "$d"/i{0,1,2,3,4,5,6,7,8,9,10,11,12}_48.png
}


########################################################################################
# Themed arena tilesets (same 3-tile layout as arena_classic): park, ice, lava
########################################################################################
# block_tile OUT TOP_TEX FRONT_COLOR [DECO]: a 3/4-view block from a textured top face and a front face.
block_tile() {
  local out=$1 top=$2 front=$3 deco=${4:-}
  local d
  d=$(mktemp -d "$W/blk.XXXXXX")
  magick "$top" \( +clone -fill white -colorize 100 -fill black -draw "rectangle 0,200 255,255" \) \
    -alpha off -compose CopyOpacity -composite "$d/top_tex.png"
  part "$d/top_sh.png" '#808080' "rectangle 0,0 255,200" 14
  magick "$d/top_tex.png" "$d/top_sh.png" -compose Overlay -composite "$d/top.png"
  flat "$d/front.png" -fill "$front" -draw "rectangle 0,196 255,255" \
    -fill 'rgba(0,0,0,0.35)' -draw "rectangle 0,244 255,255"
  stack "$out" "$d/front.png" "$d/top.png" ${deco:+"$deco"}
}

arena_park() {
  local d=$W/park
  mkdir -p "$d"
  # Floor: mown grass with stripes, blades and a few flowers.
  magick -size ${S}x${S} xc:'#4f9a3c' -attenuate 0.8 +noise Gaussian -motion-blur 0x10+90 \
    -fill 'rgba(255,255,255,0.06)' -draw "rectangle 0,0 127,255" \
    -fill none -stroke 'rgba(20,60,20,0.5)' -strokewidth 6 -draw "rectangle 0,0 255,255" "$d/floor_base.png"
  flat "$d/flowers.png" -fill '#fff6d8' -draw "circle 52,70 52,64" -draw "circle 196,182 196,176" \
    -draw "circle 170,48 170,43" -fill '#ffd23c' -draw "circle 52,70 52,68" -draw "circle 196,182 196,180" \
    -fill '#ff7ab0' -draw "circle 88,200 88,195" -draw "circle 214,98 214,94"
  stack "$d/floor.png" "$d/floor_base.png" "$d/flowers.png"
  # Hard: clipped hedge cube.
  magick -size ${S}x${S} xc:'#2e7a2c' -attenuate 1.2 +noise Multiplicative -blur 0x1.5 \
    -fill 'rgba(160,230,120,0.25)' -draw "circle 70,60 70,20" "$d/hedge_top.png"
  flat "$d/hedge_deco.png" -fill 'rgba(200,255,170,0.5)' -draw "circle 40,40 40,34" \
    -draw "circle 150,90 150,84" -draw "circle 210,150 210,144" -draw "circle 90,160 90,154"
  block_tile "$d/hard.png" "$d/hedge_top.png" '#1d4d1c' "$d/hedge_deco.png"
  # Soft: hay bale with twine bands.
  magick -size ${S}x${S} xc:'#dcb44c' -attenuate 0.9 +noise Gaussian -motion-blur 0x18+0 "$d/hay_top.png"
  flat "$d/hay_deco.png" -fill none -stroke '#7a4a1c' -strokewidth 10 \
    -draw "line 76,0 76,255" -draw "line 180,0 180,255" \
    -stroke 'rgba(255,240,180,0.6)' -strokewidth 3 -draw "line 20,40 110,46" -draw "line 140,120 236,114"
  block_tile "$d/soft.png" "$d/hay_top.png" '#a07c2c' "$d/hay_deco.png"
  for n in floor hard soft; do down "$d/$n.png" 64 "$d/${n}64.png"; done
  row "$OUT_DIR/arena_park.png" "$d/floor64.png" "$d/hard64.png" "$d/soft64.png"
}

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
  for n in floor hard soft; do down "$d/$n.png" 64 "$d/${n}64.png"; done
  row "$OUT_DIR/arena_ice.png" "$d/floor64.png" "$d/hard64.png" "$d/soft64.png"
}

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
  for n in floor hard soft; do down "$d/$n.png" 64 "$d/${n}64.png"; done
  row "$OUT_DIR/arena_lava.png" "$d/floor64.png" "$d/hard64.png" "$d/soft64.png"
}

########################################################################################
# Dog: a scruffy brown terrier with a red collar (map hazard). 4 cols x 6 rows of 64x64:
# rows walk down / up / left / right, bite (facing camera), death.
########################################################################################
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

mkdir -p "$OUT_DIR"
shift || true
SHEETS=("$@")
[[ ${#SHEETS[@]} -gt 0 ]] ||
  SHEETS=(arena_classic arena_park arena_ice arena_lava bomber_base fx_sheet items_sheet dog_sheet)
for f in "${SHEETS[@]}"; do
  case $f in
    arena_classic) arena & ;;
    arena_park | arena_ice | arena_lava | bomber_sheet | fx_sheet | items_sheet | dog_sheet) "$f" & ;;
    bomber_base) bomber_sheet & ;;
    *) echo "unknown sheet $f" >&2; exit 2 ;;
  esac
done
fail=0
for job in $(jobs -p); do wait "$job" || fail=1; done
[[ $fail -eq 0 ]] || { echo "sprite generation failed" >&2; exit 1; }
for f in "${SHEETS[@]}"; do
  # 8-bit RGBA: Bevy loads 16-bit PNGs as linear (non-sRGB) textures, washing colours out.
  magick "$OUT_DIR/$f.png" -depth 8 "PNG32:$OUT_DIR/$f.png"
  magick identify -format "%f %wx%h\n" "$OUT_DIR/$f.png"
done
