---
title: "Draw Gouraud polygons by PLAYONE's edge walk with the vertex fraction"
started: 2026-12-01
issue: 1465
outcome: "Adopted: per-frame shapes' Gouraud polygons filled by PLAYONE's edge walk with 8.8 shades (ADR 0062); 41% fewer actor mismatches on ten frames, mean SSIM 0.9298 -> 0.9306 on lavapipe; world unchanged"
---

# Draw Gouraud polygons by PLAYONE's edge walk with the vertex fraction

The rule is [`terrain-shade.md` § 6](../../../research/playone-exe/terrain-shade.md#6-the-filler-writes-an-index-ramp); the decision is [ADR 0062](../../../docs/adr/0062-per-frame-gouraud-polygons-are-filled-by-playones-edge-walk.md); what it did to the aircraft is [`aircraft-shading.md` § 2](../../../research/parity/aircraft/aircraft-shading.md#2-the-edge-walk-and-the-vertex-fraction).
The measurements are in [`journal.md`](journal.md), the sweep's figures in `sweeps/`, its pictures (capture, before, after) in `images/`, and the switch that drew the four variants in `switches/DBG_GOURAUD_WALK.diff` (the whole change with the switch, against `main` `c4f596b`).
[`summ.py`](summ.py) is #1434's actor-pixel count, unchanged.

Handoff: why Gouraud vertex levels differ from the capture is [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md)'s open question 1; the walk on world polygons is [`render-model.md`](../../../research/parity/drawing/render-model.md)'s open question 3.
