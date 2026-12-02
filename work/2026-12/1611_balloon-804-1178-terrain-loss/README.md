---
title: "Find what balloon 804-1178's terrain loss is"
started: 2026-12-02
issue: 1611
outcome: "balloon 804-1178's terrain loss is half the borders between terrain polygons, mostly a row short on one side (by hypothesis the side the later-painted polygon owns), and a third the actors' edges; a terrain line pushed 0 or -1% does not reach that row and is rejected"
---

# Find what balloon 804-1178's terrain loss is

The finding is [`research/parity/drawing/terrain-loss.md` § 5](../../../research/parity/drawing/terrain-loss.md#5-balloon-804-1178-terrain-borders-a-row-short-on-one-side); the measurements are in [`journal.md`](journal.md), their raw output in `raw/`.

[`balloon_oracle.py`](balloon_oracle.py) and [`patch_offsets.py`](patch_offsets.py) take a render store holding its `report.json`, a tick range and the capture's `frames` directory (the oracle an optional tick that splits the range in two); [`mismatch_picture.py`](mismatch_picture.py) takes the store, the frames directory, a comma list of ticks and an output directory; [`run_share.py`](run_share.py) takes #1551's `terrain_split.py` CSV and `lo-hi` ranges.
Run them with `mise exec -- uv run python -I` from the repository root; all but `run_share.py` import #1551's [`terrain_split.py`](../1551_terrain-loss-split/terrain_split.py).
[`switches/DBG_TE_FARTHER.diff`](switches/DBG_TE_FARTHER.diff) sets the terrain line's push; it applies at `0a58eec` and is never committed to the code.

Handoff: done in one PR. What is open is the note's open question 1: placing a terrain line so that the later-painted polygon gains the row the capture gives it.
