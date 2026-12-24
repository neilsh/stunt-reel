#!/bin/bash
# render.sh <tag> [films]: with #1552's switches/DBG_CORNER.diff and this folder's
# switches/DBG_NOOUTLINE.diff applied (never committed), render the eight paired frames' default
# render (base), face ordinals (face), the default render without outline quads (nol) and corner 0's
# column high byte (c0h, 0 or 1 on a walked face), each store moved to build/scratch/1628/<tag>/<film>/<panel>.
set -e
cd "$(git rev-parse --show-toplevel)"
TAG=$1; FILMS=${2:-bomb,location,land}
declare -A TICKS=([bomb]=958,1277,1904,2850,3158 [location]=134,1233 [land]=12)
SH=crates/stunt-render/src/shaders/mode13h.wgsl
for F in ${FILMS//,/ }; do
  O=build/scratch/1628/$TAG/$F; mkdir -p "$O"
  run() { mise run frame -- --film "$F" --ticks "${TICKS[$F]}" --software-only --var "$1" > "$O/log.txt" 2>&1 || { tail -30 "$O/log.txt"; exit 1; }; }
  run DBG_VWEIGHT=base,face
  rm -rf "$O/base" "$O/face"; mv build/scratch/frame/$F/store_0_base "$O/base"; mv build/scratch/frame/$F/store_1_face "$O/face"
  run DBG_CORNER=0h
  rm -rf "$O/c0h"; mv build/scratch/frame/$F/store_0_0h "$O/c0h"
  sed -i 's/^const DBG_NOOUTLINE: i32 = .*;/const DBG_NOOUTLINE: i32 = 1;/' $SH
  run DBG_VWEIGHT=base || { sed -i 's/^const DBG_NOOUTLINE: i32 = .*;/const DBG_NOOUTLINE: i32 = 0;/' $SH; exit 1; }
  sed -i 's/^const DBG_NOOUTLINE: i32 = .*;/const DBG_NOOUTLINE: i32 = 0;/' $SH
  rm -rf "$O/nol"; mv build/scratch/frame/$F/store_0_base "$O/nol"
  echo "done $TAG $F"
done
