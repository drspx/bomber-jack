#!/usr/bin/env bash
# Procedural placeholder sprite sheets built with ImageMagick only (no AI model needed).
# Renders every frame at 4x (256 px) with "clay" shading, then downsamples to the exact
# grid sizes in assets/sprites/MANIFEST.md. Intermediates live in a temp dir.
#
# Usage: tools/sprites/placeholder_sprites.sh [out_dir] [sheet...]   (default: assets/sprites, all)
#   sheets: arena_classic arena_park arena_ice arena_lava arena_keg arena_track arena_jungle arena_gladiator arena_pacman bomber_base fx_sheet items_sheet dog_sheet lion_sheet gorilla_sheet ghost_sheet
set -euo pipefail

OUT_DIR=${1:-assets/sprites}
W=$(mktemp -d)
trap 'rm -rf "$W"' EXIT
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=/dev/null
for f in "$HERE"/lib.sh "$HERE"/arena_*.sh "$HERE"/bomber.sh "$HERE"/fx.sh "$HERE"/items.sh "$HERE"/dog.sh "$HERE"/lion.sh "$HERE"/gorilla.sh "$HERE"/ghost.sh; do
  source "$f"
done

mkdir -p "$OUT_DIR"
shift || true
SHEETS=("$@")
[[ ${#SHEETS[@]} -gt 0 ]] ||
  SHEETS=(arena_classic arena_park arena_ice arena_lava arena_keg arena_track arena_jungle arena_gladiator arena_pacman bomber_base fx_sheet items_sheet dog_sheet lion_sheet gorilla_sheet ghost_sheet)
for f in "${SHEETS[@]}"; do
  case $f in
    arena_classic | arena_park | arena_ice | arena_lava | arena_keg | arena_track | arena_jungle | arena_gladiator | arena_pacman | fx_sheet | items_sheet | dog_sheet | lion_sheet | gorilla_sheet | ghost_sheet) "$f" & ;;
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
