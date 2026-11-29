---
title: "LOCATION 7097 draws canyon rock 1167's non-planar quad 0x0204 across the lower left where PLAYONE draws none"
started: 2026-11-28
issue: 1278
outcome: ""
---

# LOCATION 7097 draws canyon rock 1167's non-planar quad 0x0204 across the lower left where PLAYONE draws none

## Handoff

Round 1 (`DBG_NONPLANAR_QUAD`, a vertex-1 fan of non-planar 4+ vertex polygons) did not adopt; `crates/` is unchanged and Round 2 is not built ([journal](journal.md#2026-11-28-round-1-triangulation-sweep-on-non-planar-polygons)).
It waits on the owner's answer to plan open question 1 on [#1278](https://github.com/neilsh/stunt-reel/issues/1278): add a per-vertex polygon index (a storage buffer of polygon corners on the world mesh and per-frame shapes, changing `SodVertex` and the `[I2]` flat-arena layout) for a per-fragment winding test, or stop at per-frame shapes?

- **Add the index.**
  It matches § 8.12's per-row rule for polygons monotone in y, but costs a vertex-layout change on `LOCATION`'s 6.7 M-vertex world mesh, a render-time measurement on lavapipe, and an outline (§ 8.11) that follows the same test; the census puts non-planar polygons on `195` stock shapes (`61` in reference `.ALL`s).
- **Stop at per-frame shapes.**
  It leaves the world mesh on the fan, so rock `1167` at `location` `7097` and every world-mesh shape stay unfixed; the sweep's Round 1 gain (`location:7097` `+0.0298` SSIM) is the most it can show for that frame.

Either way, the census, clipper reading and span model are recorded in [`prop-shape-loss.md` § 2.3](../../../research/parity/prop-shape-loss.md) and [`sod-vm-lines-spans.md` § 8.12](../../../research/playone-exe/sod-vm-lines-spans.md).
