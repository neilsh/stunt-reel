---
title: "Compare every aircraft face's screen corners with PLAYONE's on the ten shading frames"
started: 2026-12-02
issue: 1552
outcome: "after #1553's 12-bit camera (which took 2,046 of the 5,711 actor mismatches), 66 of 460 corners on six paired frames still sit a row or column off PLAYONE's traced ones, explaining 61% of their ramp-phase and 51% of their shade-choice pixels, the rest mostly 8.8 levels; the silhouette is not walked-face corners but our outline, rasteriser or flat-face coverage"
---

# Compare every aircraft face's screen corners with PLAYONE's on the ten shading frames

The finding is [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1 and its open questions; the measurements are in [`journal.md`](journal.md), their raw output in `raw/`.

`PLAYONE`'s side is plan [`aircraft-face-corners.toml`](../../../tools/dosbox-x/plans/aircraft-face-corners.toml), run per frame by [`trace.sh`](trace.sh) `<film> <tick>` (after `mise run dosbox-x-build` in a cloud session; 5 to 10 minutes a frame, one at a time) into `<data root>/debug/<FILM>/plan-<film>-<tick>-patch3-*.jsonl`.
Our side is [`render.sh`](render.sh) `<tag>` with [`switches/DBG_CORNER.diff`](switches/DBG_CORNER.diff) applied (never committed), into `build/scratch/1552/<tag>/` (not committed); `pre1553` was rendered with #1553's two source files reverted.
From this folder: `classes.py ../../../build/scratch/1552/<tag> <data root>/captures`, `each.sh <tag> > raw/compare-<tag>.txt`, then `summary.py raw/compare-<tag>.txt`, each under `mise exec -- uv run python` (`each.sh` runs it itself).

Handoff: the open questions the note lists; INTRO 1002, BOMB 1277 and 1585 and LOCATION 1233 need a trace that catches the frame the capture shows.
