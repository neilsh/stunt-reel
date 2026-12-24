#!/bin/bash
# render.sh <tag> [films]: with #1552's DBG_CORNER.diff, #1628's DBG_NOOUTLINE.diff and this
# folder's switches/DBG_WALK.diff applied (never committed), render the eight frames' default
# render (base), face ordinals (face), corner 0's column high byte (c0h), the render without
# outline quads (nol), walked-fragment span membership (span) and the clip variants (clip0..clip3),
# each store moved to build/scratch/1664/<tag>/<film>/<panel>.
set -e
cd "$(git rev-parse --show-toplevel)"
TAG=$1; FILMS=${2:-bomb,location,land}
declare -A TICKS=([bomb]=958,1277,1904,2850,3158 [location]=134,1233 [land]=12)
SH=crates/stunt-render/src/shaders/mode13h.wgsl
for F in ${FILMS//,/ }; do
  O=build/scratch/1664/$TAG/$F; mkdir -p "$O"
  run() { mise run frame -- --film "$F" --ticks "${TICKS[$F]}" --software-only --var "$1" > "$O/log.txt" 2>&1 || { tail -30 "$O/log.txt"; exit 1; }; }
  mv_store() { rm -rf "$O/$2"; mv "build/scratch/frame/$F/$1" "$O/$2"; }
  run DBG_VWEIGHT=base,face; mv_store store_0_base base; mv_store store_1_face face
  run DBG_CORNER=0h; mv_store store_0_0h c0h
  run DBG_WALK_SPAN=1; mv_store store_0_1 span
  run DBG_WALK_CLIP=0,1,2,3; for k in 0 1 2 3; do mv_store store_${k}_$k clip$k; done
  sed -i 's/^const DBG_NOOUTLINE: i32 = .*;/const DBG_NOOUTLINE: i32 = 1;/' $SH
  run DBG_VWEIGHT=base || { sed -i 's/^const DBG_NOOUTLINE: i32 = .*;/const DBG_NOOUTLINE: i32 = 0;/' $SH; exit 1; }
  sed -i 's/^const DBG_NOOUTLINE: i32 = .*;/const DBG_NOOUTLINE: i32 = 0;/' $SH
  mv_store store_0_base nol
  echo "done $TAG $F"
done
