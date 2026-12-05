#!/bin/bash
# usage: ab.sh ROUNDS ; prints "film variant loop_ms": main/branch binaries, bloom on and off
N=$1
S=$(dirname "$0")
for r in $(seq "$N"); do
  for film in intro ctry; do
    if [ $film = intro ]; then span=2500..=2559; else span=840..=899; fi
    for v in main-off main-on branch-off branch-on; do
      case $v in main-*) bin=$S/main-bin;; *) bin=$S/../../target/release/stuntreel;; esac
      case $v in *-off) extra="--fps 50 --no-bloom";; *) extra="--fps 50";; esac
      ms=$(EXTRA="$extra" bash "$S/t.sh" "$bin" $film $span "$S/rr" X=1 | awk '/timing loop/{print $4}')
      echo "$film $v $ms"
    done
  done
done
