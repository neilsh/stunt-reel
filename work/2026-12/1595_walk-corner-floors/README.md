---
title: "66 traced aircraft corners sit a row or column off PLAYONE's on the paired shading frames"
started: 2026-12-02
issue: 1595
outcome: "Adopted: the Gouraud walk's corners take #1587's expected floors; on the six paired frames corners off PLAYONE's fall from 63 to 45, the below-and-right lean is gone, and ramp-phase pixels fall from 691 to 548."
---

# 66 traced aircraft corners sit a row or column off PLAYONE's on the paired shading frames

The finding is [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1 and its open question 2; the measurements are in [`journal.md`](journal.md), their raw output in `raw/`.

`PLAYONE`'s side is [`trace.sh`](trace.sh) `<film> <tick>` (after `mise run dosbox-x-build` in a cloud session; 2 minutes a BOMB or LOCATION frame, LAND stopped by hand) into `<data root>/debug/<FILM>/`.
Our side is [`render.sh`](render.sh) `<tag>` with [`switches/DBG_CORNER.diff`](switches/DBG_CORNER.diff) applied (never committed); `base` was rendered with `DBG_WALK_FLOOR=0` and [`switches/DBG_WALK_FLOOR.diff`](switches/DBG_WALK_FLOOR.diff) applied.
Then `each.sh <tag> > raw/compare-<tag>.txt` and #1552's `summary.py raw/compare-<tag>.txt` under `mise exec -- uv run python`.

## Handoff

Of the 45 corners still off, the columns lean neither way and the rows lean up (18 above, 4 below); telling whether each is its own registers' floors against the expected quarter unit needs a trace of the hero's registers per corner (#1537's `bomb-hero-projection.toml` reads them for one shape).
