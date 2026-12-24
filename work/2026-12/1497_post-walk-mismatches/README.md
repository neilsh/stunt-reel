---
title: "Break down the aircraft shading mismatches left after the edge walk"
started: 2026-12-01
issue: 1497
outcome: "After the edge walk, ramp phase leads (2,477 of 6,164, 78% of it one index), then other colour group (1,894, unchanged) and face shift (1,793); 70% of graded vertex levels agree with the capture's within half a level"
---

# Break down the aircraft shading mismatches left after the edge walk

The finding is [`aircraft-shading.md` § 1](../../../research/parity/aircraft/aircraft-shading.md#1-what-the-differing-pixels-are); the measurements are in [`journal.md`](journal.md), their raw output in `raw/`.

The scripts read render stores under `build/scratch/1497/`, all made with `switches/DBG_FACE_ID.diff` applied (never committed; it applies at `main` `d27cf3d`) by `mise run frame -- --film <film> --ticks <ticks> --software-only --var DBG_VWEIGHT=base,face,0,1,2,3,4,5`, each store moved to `<value>-<film>` (`w<k>-<film>` for corner `k`).
`base` is the default render (the switch changes nothing without the variable), `face` draws every polygon's display-list ordinal plus one, and corner `k` draws 120 where the others draw 0, through the triangle fan.
[`classify.py`](classify.py) and [`vfit.py`](vfit.py) are #1434's, changed as their docstrings say; #1434's [`summ.py`](../1434_aircraft-shading/summ.py) ran unchanged.

Handoff: the levels that still differ are [#1498](https://github.com/neilsh/stunt-reel/issues/1498); the other-group pixels at face edges are [#1499](https://github.com/neilsh/stunt-reel/issues/1499).
