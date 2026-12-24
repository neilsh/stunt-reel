#!/bin/bash
# each.sh <tag>: attribute.py on the eight paired frames against every trace of each, pooled, into raw/attribute-<tag>.txt
cd "$(dirname "$0")"; TAG=$1; mkdir -p raw
R=$(mise exec -- printenv STUNT_DATA_ROOT)
for spec in "bomb 958" "bomb 1277" "bomb 1904" "bomb 2850" "bomb 3158" "location 134" "location 1233" "land 12"; do
  set -- $spec; U=$(echo "$1" | tr a-z A-Z)
  f=$(ls "$R/debug/$U/plan-$1-$2-patch3-"*.jsonl | paste -sd,)
  echo "== $1 $2 $(basename -a ${f//,/ } | paste -sd" ")"
  mise exec -- uv run python -I attribute.py "../../../build/scratch/1628/$TAG" "$R/captures" "$1" "$2" "$f" 2>&1 | grep -v UV_NATIVE
done > "raw/attribute-$TAG.txt"
