# shellcheck shell=bash
# Power-up icon sheet: items_sheet.png. Sourced by placeholder_sprites.sh.

# Items: 14 icons, 48x48, indices match SCH powerup ids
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

  # Jackpot: gold star with "x10" on a gold tile.
  part "$d/e13a.png" '#ffd030' "polygon 128,34 152,98 220,100 166,140 186,206 128,168 70,206 90,140 36,100 104,98" 12
  flat "$d/e13b.png" -fill 'rgba(255,255,255,0.75)' -draw "ellipse 108,100 18,10 -30,330"
  magick -size ${S}x${S} xc:none -font "$FONT" -pointsize 74 -gravity center \
    -fill '#fff8d0' -stroke '#5a3a00' -strokewidth 5 -annotate +0+78 'x10' "$d/e13c.png"
  item 13 '#a01820' "$d/e13a.png" "$d/e13b.png" "$d/e13c.png"

  row "$OUT_DIR/items_sheet.png" "$d"/i{0,1,2,3,4,5,6,7,8,9,10,11,12,13}_48.png
}
