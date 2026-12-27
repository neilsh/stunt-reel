#!/bin/bash
# usage: run.sh <name> <icd: own|sys> <perf|time> <film> <range> <mode: modern|m13>
name=$1; icd=$2; how=$3; film=$4; range=$5; mode=$6
R=/home/user/stunt-reel; D=$R/.claude/worktrees/probe; O=/tmp/prof/out/$name; mkdir -p $O
[ $icd = own ] && export VK_DRIVER_FILES=/tmp/mesasrc/inst/share/vulkan/icd.d/lvp_icd.x86_64.json
case $mode in
 modern) args="--look modern --width 1280 --height 960 --video $O/v.mp4 --fps $FPS --no-sound";;
 m13) args="--width 320 --height 200 --viewport-rows 185 --out-dir $O/store";;
esac
cmd="$D/target/release/stuntreel $R/$film --headless --software-only --tick-range $range $args --report-timing"
cd $R
if [ $how = perf ]; then /usr/lib/linux-tools/6.8.0-163-generic/perf record -q -k boottime -e cpu-clock -F 997 -o $O/perf.data -- $cmd > $O/log 2>&1; else $cmd > $O/log 2>&1; fi
