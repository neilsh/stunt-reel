#!/bin/bash
# trace.sh <film> <tick>: #1552's trace.sh on the film's corpus .FLM beside its reference capture's
# pinned .ALL (build/scratch/1595/films/, not committed); LAND runs with no stop tick, its clock
# reading past it at boot, and ends by the hits budget.
set -e
cd "$(git rev-parse --show-toplevel)"
F=$1; T=$2; U=$(echo "$F" | tr a-z A-Z); R=$(mise exec -- printenv STUNT_DATA_ROOT)
D=build/scratch/1595/films/$F; mkdir -p "$D"
cp "$R/corpus/stuntisl/VAULT/$U.FLM" "$R/captures/vault-$F/archives/$U.ALL" "$D/"
P=build/scratch/1595/plan-$F-$T.toml
sed -e "s/^stop_tick = .*/stop_tick = $((T + 3))/" -e "s/arm = { tick = [0-9]* }/arm = { tick = $(( T > 50 ? T - 50 : 0 )) }/" \
  tools/dosbox-x/plans/aircraft-face-corners.toml > "$P"
[ "$F" = land ] && sed -i '/^stop_tick = /d' "$P"
mise run debug-x -- --plan "$P" --film "$PWD/$D/$U.FLM" --build patch3
