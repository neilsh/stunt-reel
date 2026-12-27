---
title: "Can the ground patches be ranked without visiting the whole scenery walk each frame?"
started: 2026-12-27
issue: 3747
outcome: "GroundOrder keeps only the steps its patches use: ranks fell from 0.76-1.16 to 0.008-0.026 ms a frame with the same ranks; nearly all the rest of scene_frame on SZ3 5548-5599 is impact dust, filed as #3759."
---

# Can the ground patches be ranked without visiting the whole scenery walk each frame?

The plan is on the issue; [`journal.md`](journal.md) holds the measurement.

| File | What it is |
|---|---|
| [`probe.patch`](probe.patch) | Scratch timers in `scene_frame`, and the old `GroundOrder` beside the new one, each tick's ranks asserted equal. Applies on `599809e`. Never merged. |
| [`ranks.py`](ranks.py) | Runs the probe build over the spans and prints the table. |
| [`ranks-rounds.csv`](ranks-rounds.csv) | Each part's time on each tick of the five rounds. |
| `intro-1350`, `intro-2500`, `location-3680` | `mise run icount -- --suite`'s counts and summaries. |
