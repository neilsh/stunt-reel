#!/bin/bash
# trace.sh <film> <tick>: run plan aircraft-face-corners from <tick> - 50 (or 0) to <tick> + 3 on the film's
# pinned archive (Patch #3), the JSONL landing under <data root>/debug/<FILM>/.
set -e
cd "$(git rev-parse --show-toplevel)"
F=$1; T=$2; U=$(echo "$F" | tr a-z A-Z)
P=build/scratch/1552/plan-$F-$T.toml
sed -e "s/^stop_tick = .*/stop_tick = $((T + 3))/" -e "s/arm = { tick = [0-9]* }/arm = { tick = $(( T > 50 ? T - 50 : 0 )) }/" \
  tools/dosbox-x/plans/aircraft-face-corners.toml > "$P"
mise run debug-x -- --plan "$P" --film "$PWD/build/scratch/1552/films/$F/$U.FLM" --build patch3
