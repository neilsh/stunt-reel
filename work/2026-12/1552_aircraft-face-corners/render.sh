#!/bin/bash
# render.sh <tag> [films]: with switches/DBG_CORNER.diff applied, render the ten frames' default
# render (base), face ordinals (face) and corners 0 to 7's column low byte, row and column high
# byte (c<k><x|y|h>), each store moved to build/scratch/1552/<tag>/<film>/<panel>.
set -e
cd "$(git rev-parse --show-toplevel)"
TAG=$1; FILMS=${2:-bomb,location,land,intro}
declare -A TICKS=([bomb]=958,1277,1585,1904,2850,3158 [location]=134,1233 [land]=12 [intro]=1002)
CS=$(for k in 0 1 2 3 4 5 6 7; do printf '%s,' ${k}x ${k}y ${k}h; done); CS=${CS%,}
for F in ${FILMS//,/ }; do
  O=build/scratch/1552/$TAG/$F; mkdir -p "$O"
  mise run frame -- --film "$F" --ticks "${TICKS[$F]}" --software-only --var DBG_VWEIGHT=base,face > "$O/log-vw.txt" 2>&1 || { tail -30 "$O/log-vw.txt"; exit 1; }
  i=0; for v in base face; do rm -rf "$O/$v"; mv build/scratch/frame/$F/store_${i}_$v "$O/$v"; i=$((i+1)); done
  mise run frame -- --film "$F" --ticks "${TICKS[$F]}" --software-only --var DBG_CORNER=$CS > "$O/log-c.txt" 2>&1 || { tail -30 "$O/log-c.txt"; exit 1; }
  i=0; for v in ${CS//,/ }; do rm -rf "$O/c$v"; mv build/scratch/frame/$F/store_${i}_$v "$O/c$v"; i=$((i+1)); done
  echo "done $TAG $F"
done
