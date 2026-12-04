# shellcheck shell=bash
# Shared ImageMagick helpers for the placeholder sprite sheets; expects $W (temp dir). Sourced by placeholder_sprites.sh.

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

smoke() { # out cx cy r alpha
  local q=$(($4 * 2 / 3)) h=$(($4 / 3))
  flat "$1" -fill "rgba(70,66,64,$5)" -draw "circle $2,$3 $2,$(($3 - $4))" \
    -draw "circle $(($2 - q)),$(($3 + h)) $(($2 - q)),$(($3 - h))" \
    -draw "circle $(($2 + q)),$(($3 + h)) $(($2 + q)),$(($3 - h))" -blur 0x5
}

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

# explosive_tile SOFT OUT: the theme's soft block, reddened, with a yellow hazard sign and bomb.
explosive_tile() {
  local d
  d=$(mktemp -d "$W/exp.XXXXXX")
  magick "$1" -fill '#ff3018' -colorize 38 "$d/base.png"
  part "$d/sign.png" '#ffcc1a' "polygon 128,22 206,100 128,178 50,100" 8
  flat "$d/sign_rim.png" -fill none -stroke '#1c1c22' -strokewidth 8 \
    -draw "polygon 128,30 198,100 128,170 58,100"
  part "$d/bomb.png" '#1c1c22' "circle 124,110 124,80" 8
  flat "$d/fuse.png" -fill none -stroke '#1c1c22' -strokewidth 7 -draw "line 140,86 154,64" \
    -stroke none -fill '#ff5a10' -draw "circle 156,60 156,52"
  stack "$2" "$d/base.png" "$d/sign.png" "$d/sign_rim.png" "$d/bomb.png" "$d/fuse.png"
}

# arena_sheet DIR NAME: downsample DIR/{floor,hard,soft,explosive}.png into OUT_DIR/NAME.png
# (explosive.png defaults to explosive_tile of soft.png).
arena_sheet() {
  local d=$1 n
  [[ -f $d/explosive.png ]] || explosive_tile "$d/soft.png" "$d/explosive.png"
  for n in floor hard soft explosive; do down "$d/$n.png" 64 "$d/${n}64.png"; done
  row "$OUT_DIR/$2.png" "$d"/{floor,hard,soft,explosive}64.png
}
