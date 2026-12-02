#!/bin/bash
# each.sh <tag>: #1552's compare.py on the six paired shading frames against every trace of each,
# pooled, from build/scratch/1595/<tag> (render.sh), into stdout.
cd "$(dirname "$0")/../1552_aircraft-face-corners"; TAG=$1
R=$(mise exec -- printenv STUNT_DATA_ROOT)
for spec in "bomb 958" "bomb 1904" "bomb 2850" "bomb 3158" "location 134" "land 12"; do
  set -- $spec; U=$(echo "$1" | tr a-z A-Z)
  f=$(ls "$R/debug/$U/plan-$1-$2-patch3-"*.jsonl | paste -sd,)
  echo "== $1 $2 $(basename -a ${f//,/ } | paste -sd" ")"
  mise exec -- uv run python compare.py "../../../build/scratch/1595/$TAG" "$R/captures" "$1" "$2" "$f" --frames 2>&1 | grep -v UV_NATIVE
done
