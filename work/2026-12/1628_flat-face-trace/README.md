---
title: "Trace PLAYONE's flat aircraft faces to explain the over and under pixels off our walked faces"
started: 2026-12-02
issue: 1628
outcome: "with flat faces traced, PLAYONE's actor paint gives the capture on 97.7% to 100% of its pixels on seven paired frames and covers 1 of the 299 over pixels, the rest our walked faces' fragments (245), outline quads (49) and fill of faces not walked (5); it paints 148 of the 210 under pixels, flat and Gouraud about equally"
---

# Trace PLAYONE's flat aircraft faces to explain the over and under pixels off our walked faces

The finding is [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1 and its open questions; the plan is [`plan.md`](plan.md), the measurements are in [`journal.md`](journal.md), their raw output in `raw/`.

`PLAYONE`'s side is plan [`aircraft-flat-spans.toml`](../../../tools/dosbox-x/plans/aircraft-flat-spans.toml), run per frame by [`trace.sh`](trace.sh) `<film> <tick> <before> <after>` (after `mise run dosbox-x-build` in a cloud session; arming takes about 60 ticks of the film clock, and a run 15 to 20 minutes) into `<data root>/debug/<FILM>/plan-<film>-<tick>-patch3-*.jsonl`.
Our side is [`render.sh`](render.sh) `<tag>` with #1552's `switches/DBG_CORNER.diff` and this folder's [`switches/DBG_NOOUTLINE.diff`](switches/DBG_NOOUTLINE.diff) applied (never committed), into `build/scratch/1628/<tag>/`.
Then [`each.sh`](each.sh) `<tag>` writes `raw/attribute-<tag>.txt` and `summary.py raw/attribute-<tag>.txt [floor]` sums it, under `mise exec -- uv run python -I` from this folder.

Handoff: open question 3, why our walked faces' fragments and outline quads cover pixels `PLAYONE` leaves unpainted, is a renderer question for its own issue.
