#!/bin/bash
# trace.sh <film> <tick> [before] [after]: plan aircraft-flat-spans armed at <tick> - before (default 40)
# and stopped at <tick> + after (default 15), on the film's pinned archive (Patch #3), the JSONL landing
# under <data root>/debug/<FILM>/. The film is staged beside its .ALL under build/scratch/1628/films/.
set -e
cd "$(git rev-parse --show-toplevel)"
F=$1; T=$2; B=${3:-40}; A=${4:-15}; U=$(echo "$F" | tr a-z A-Z)
R=$(mise exec -- printenv STUNT_DATA_ROOT)
D=build/scratch/1628/films/$F; mkdir -p "$D"
[ -f "$D/$U.FLM" ] || cp "$R/corpus/stuntisl/VAULT/$U.FLM" "$R/captures/vault-$F/archives/$U.ALL" "$D/"
P=build/scratch/1628/plan-$F-$T.toml
sed -e "s/^stop_tick = .*/stop_tick = $((T + A))/" -e "s/arm = { tick = [0-9]* }/arm = { tick = $(( T > B ? T - B : 0 )) }/" \
  tools/dosbox-x/plans/aircraft-flat-spans.toml > "$P"
mise run debug-x -- --plan "$P" --film "$PWD/$D/$U.FLM" --build patch3
