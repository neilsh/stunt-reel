#!/bin/bash
# trace.sh <film> <tick> [before] [after]: #1552's plan aircraft-face-corners armed at <tick> - before
# (default 40) and stopped at <tick> + after (default 15), on the film's pinned archive (Patch #3),
# the JSONL landing under <data root>/debug/<FILM>/. #1552's trace.sh stopped at <tick> + 3.
set -e
cd "$(git rev-parse --show-toplevel)"
F=$1; T=$2; B=${3:-40}; A=${4:-15}; U=$(echo "$F" | tr a-z A-Z)
P=build/scratch/1594/plan-$F-$T.toml; mkdir -p build/scratch/1594
sed -e "s/^stop_tick = .*/stop_tick = $((T + A))/" -e "s/arm = { tick = [0-9]* }/arm = { tick = $(( T > B ? T - B : 0 )) }/" \
  tools/dosbox-x/plans/aircraft-face-corners.toml > "$P"
mise run debug-x -- --plan "$P" --film "$PWD/build/scratch/1552/films/$F/$U.FLM" --build patch3
