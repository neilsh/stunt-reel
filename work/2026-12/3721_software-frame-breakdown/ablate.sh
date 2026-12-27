#!/bin/bash
cd /home/user/stunt-reel
P=../stunt-reel.data/corpus/siarchive/Films/FLMOnly/POLICE.FLM; V=../stunt-reel.data/builds/patch3/VAULT
export FPS
for rep in 1 2; do
for set in base sky ground_fill ground_edge world_fill,inst_fill world_edge,inst_edge decal_fill,decal_edge shape_fill post world_edge,inst_edge,ground_edge,decal_edge base; do
  for w in "police $P 0..=475 2" "location $V/LOCATION.FLM 3680..=3979 4" "balloon $V/BALLOON.FLM 0..=299 4"; do
    read n f r fps <<< "$w"
    s=$set; [ $s = base ] && s=
    STUNT_SKIP=$s FPS=$fps /tmp/prof/run.sh abl-$n sys time $f $r modern
    echo "$rep $n $set $(grep 'timing loop' /tmp/prof/out/abl-$n/log | awk '{print $4}')"
  done
done; done
