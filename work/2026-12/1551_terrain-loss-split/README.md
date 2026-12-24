---
title: "Split the terrain loss on TRAINTNL, LAND and BALLOON"
started: 2026-12-02
issue: 1551
outcome: "Terrain loss on the three films is all at edges (props, actors, patch edges), none in flat ground; PLAYONE's 12-bit angle lookup (#1553) cuts it 9-18% and fixes LAND 540/606's row; LAND 166-375 is #1560"
---

# Split the terrain loss on TRAINTNL, LAND and BALLOON

The finding is [`research/parity/terrain-loss.md`](../../../research/parity/drawing/terrain-loss.md); the measurements are in [`journal.md`](journal.md), their raw output in `raw/`.

[`terrain_split.py`](terrain_split.py) takes a `report.json`, the capture's `frames` directory, the render store and an output CSV (and optionally a `dx,dy` page shift); [`shift_oracle.py`](shift_oracle.py), [`runs_tab.py`](runs_tab.py) and [`edges_tab.py`](edges_tab.py) read its CSVs and the edge probe's output from `build/scratch/` (`ts-<film>.csv`, `ts12-<film>.csv`, `ts-<film>-<dx,dy>.csv`, `edges-<film>.txt`).
Run each with `mise exec -- uv run python -I`.
[`switches/DBG_BAM12.diff`](switches/DBG_BAM12.diff) is the 12-bit angle switch; it applies at `main` `87f76b8` and is never committed to the code.

Handoff: done in one PR. The fix is #1553's; the open runs are #1560 (`land` 166-375), #1547 (`traintnl` 210-276) and the note's open questions.
