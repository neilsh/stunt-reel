#!/bin/bash
# each.sh: CMD=<command> [ARGS=<tags>] each.sh runs coverage.py on the ten frames of the four films
cd "$(git rev-parse --show-toplevel)"
ROOT=$(mise exec -- printenv STUNT_DATA_ROOT)
for spec in "bomb 958,1277,1585,1904,2850,3158" "location 134,1233" "land 12" "intro 1002"; do set -- $spec; F=$1; T=$2; set -- "${@:3}"
  echo "== $F"; mise exec -- uv run python work/2026-12/1499_edge-coverage/coverage.py $CMD build/scratch/1499 $F "$ROOT"/captures/vault-$F/frames $T $ARGS 2>&1 | grep -v UV_NATIVE
done
