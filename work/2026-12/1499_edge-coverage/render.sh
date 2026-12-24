#!/bin/bash
# render.sh <DBG_SPAN value> <tag> [vars]: set the const, render the ten frames, store each panel as build/scratch/1499/<panel>-<tag>-<film>
set -e
export DBG_SPAN_FLAT=1
cd "$(git rev-parse --show-toplevel)"
M=$1; TAG=$2; VARS=${3:-base,face}
sed -i "s/^const DBG_SPAN: i32 = .*;/const DBG_SPAN: i32 = $M;/" crates/stunt-render/src/shaders/mode13h.wgsl
S=build/scratch/1499
for spec in "bomb 958,1277,1585,1904,2850,3158" "location 134,1233" "land 12" "intro 1002"; do
  set -- $spec
  mise run frame -- --film $1 --ticks $2 --software-only --var DBG_VWEIGHT=$VARS > $S/log-$TAG-$1.txt 2>&1 || { tail -30 $S/log-$TAG-$1.txt; exit 1; }
  i=0; for v in ${VARS//,/ }; do rm -rf $S/$v-$TAG-$1; mv build/scratch/frame/$1/store_${i}_$v $S/$v-$TAG-$1; i=$((i+1)); done
done
echo done $TAG
