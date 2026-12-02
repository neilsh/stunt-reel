---
title: "Find what LAND 166-375's terrain loss is"
started: 2026-12-02
issue: 1560
outcome: "LAND 166-375's terrain loss is the borders of terrain polygons (the hills' feet, the shore and the skyline, 37%), about a row narrower than PLAYONE's inclusive spans draw them, plus the jet's and props' edges (21% each); #1553's lookup leaves it, and a line-list terrain outline is rejected"
---

# Find what LAND 166-375's terrain loss is

The finding is [`research/parity/terrain-loss.md` § 4](../../../research/parity/drawing/terrain-loss.md#4-land-166-375-terrain-polygons-a-row-narrower-than-playones-spans); the measurements are in [`journal.md`](journal.md), their raw output in `raw/` and the sweep's figures in `sweeps/`.

[`edge_rows.py`](edge_rows.py), [`ground_top.py`](ground_top.py) and [`edge_oracle.py`](edge_oracle.py) each take a render store holding its `report.json`, a tick range and the capture's `frames` directory; run them with `mise exec -- uv run python -I` from the repository root (`edge_oracle.py` imports #1551's `terrain_split.py`); [`edge_row_range.py`](edge_row_range.py) takes the store and the frames directory alone.
[`switches/`](switches/) holds the two probe switches, `DBG_BAM16` (undo #1553's lookup) and `DBG_TERRAIN_OUTLINE`; they apply at `83e580e` and are never committed to the code.

Handoff: done in one PR. What is open is the note's open question 1: drawing terrain's borders as `PLAYONE`'s spans do without a line outline's faults.
