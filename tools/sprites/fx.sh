# shellcheck shell=bash
# Bomb and explosion sheet: fx_sheet.png. Sourced by placeholder_sprites.sh.

# FX: bomb pulse, explosion center / beam / end-cap (4 frames each)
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
