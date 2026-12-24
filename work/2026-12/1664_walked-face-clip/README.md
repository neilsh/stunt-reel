---
title: "Find why our aircraft faces and outline quads cover pixels PLAYONE leaves unpainted"
started: 2026-12-02
issue: 1664
outcome: "the walked faces' over pixels were their outline quads past PLAYONE's span (229 of 302 on seven frames); clipping walked fragments to the span adopts, mean SSIM 0.9599 to 0.9610 on lavapipe, every film up"
---

# Find why our aircraft faces and outline quads cover pixels PLAYONE leaves unpainted

The finding is [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1; the measurements are in [`journal.md`](journal.md), their raw output in `raw/`, the sweep's figures in `sweeps/`.
[`render.sh`](render.sh) `<tag>` renders the eight frames' stores into `build/scratch/1664/<tag>/`, with #1552's `switches/DBG_CORNER.diff`, #1628's `switches/DBG_NOOUTLINE.diff` and this folder's [`switches/DBG_WALK.diff`](switches/DBG_WALK.diff) applied at `761241c` (never committed); [`split.py`](split.py) `<stores>/<tag> <captures>` splits and scores them, under `mise exec -- uv run python -I` from this folder.

Handoff: the 50 over pixels of flat faces' outline quads, the 62 under pixels no actor primitive of `PLAYONE`'s covers and the crease pixels stay in the note's open question 3; ADR 0062's amendment for the clip is its own pull request.
