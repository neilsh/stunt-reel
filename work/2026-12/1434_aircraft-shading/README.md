---
title: "Aircraft shading differs from PLAYONE where shape and place match"
started: 2026-12-01
issue: 1434
outcome: "No dither; Gouraud vertex levels differ by one to several steps, cause open; floored fraction (-2.9%) and edge walk (-15% of BOMB polygon mismatches, simulated) left to #1465"
---

# Aircraft shading differs from PLAYONE where shape and place match

The finding is [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md); the measurements are in [`journal.md`](journal.md), their raw output in `raw/`.

The scripts here read render stores under `build/scratch/1434/` made with `mise run frame -- --software-only`: the default render as `base-<film>`, then with a switch applied (`git apply switches/<name>.diff`, never committed) and an environment variable set: `DBG_SHADE_FRAC.diff` as `frac-<film>`; `DBG_FACE_ID.diff` with `STUNT_DBG_FACE_ID=1` as `face-<film>`, with `STUNT_DBG_VWEIGHT=<k>` for `k` 0 to 5 as `w<k>-<film>`, and with `STUNT_DBG_FACE_DUMP=1` through `dump.py` for the decode dumps.
Each script takes its stores and the capture's `frames` folder as arguments; its docstring says what it measures.

Handoff: the edge walk and the floored fraction as a render switch and sweep are [#1465](https://github.com/neilsh/stunt-reel/issues/1465); why Gouraud vertex levels differ is the note's open question 1.
