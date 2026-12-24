#!/bin/bash
# usage: rounds.sh BIN ROUNDS ; prints "film variant loop_ms" lines
BIN=$1; N=$2
S=$(dirname "$0")
for r in $(seq "$N"); do
  for film in intro ctry; do
    if [ $film = intro ]; then span=2500..=2559; else span=840..=899; fi
    for v in nobloom base first4 rows64 both; do
      case $v in
        nobloom) extra="--fps 50 --no-bloom"; envs="X=1";;
        base) extra="--fps 50"; envs="X=1";;
        first4) extra="--fps 50"; envs="DBG_BLOOM_FIRST=4";;
        rows64) extra="--fps 50"; envs="DBG_BLOOM_ROWS=64";;
        both) extra="--fps 50"; envs="DBG_BLOOM_FIRST=4 DBG_BLOOM_ROWS=64";;
      esac
      ms=$(EXTRA="$extra" bash "$S/t.sh" "$BIN" $film $span "$S/rr" $envs | awk '/timing loop/{print $4}')
      echo "$film $v $ms"
    done
  done
done
