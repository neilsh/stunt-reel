#!/bin/bash
# usage: t.sh BIN FILM SPAN OUT [VAR=VAL...] ; prints the timing report
D=/home/user/stunt-reel.data
BIN=$1; F=$2; SPAN=$3; OUT=$4; shift 4
case $F in
  intro) FLM=INTRO.FLM; ALL=$D/captures/vault-intro/archives/INTRO.ALL;;
  ctry) FLM=CTRY.FLM; ALL=$D/captures/vault-ctry/archives/CTRY.ALL;;
esac
rm -f "$OUT.mkv"
env VK_DRIVER_FILES=/opt/lavapipe/lvp_icd.json "$@" "$BIN" --headless "$D/builds/patch3/VAULT/$FLM" --all "$ALL" \
  --tick-range "$SPAN" --sidata "$D/corpus/siarchive/Developer/FreeFlight/SIDATA" --video "$OUT.mkv" \
  --width 320 --height 200 --viewport-rows 185 --look modern --report-timing --software-only ${EXTRA} 2>&1 | tail -12
