---
title: "LOCATION 7097 draws canyon rock 1167's non-planar quad 0x0204 across the lower left where PLAYONE draws none"
started: 2026-11-28
issue: 1278
outcome: ""
---

# LOCATION 7097 draws canyon rock 1167's non-planar quad 0x0204 across the lower left where PLAYONE draws none

Attribution: not shown (see the journal); the title is the issue's own claim, and the capture's index-77 patch does not need `0x0204`.

## Handoff

Round 1 (`DBG_NONPLANAR_QUAD`, a vertex-1 fan of non-planar 4+ vertex polygons) did not adopt; `crates/` is unchanged and Round 2 is not built ([journal](journal.md#2026-11-28-round-1-triangulation-sweep-on-non-planar-polygons)).
Round 2 waits on the owner's answer on [#1278](https://github.com/neilsh/stunt-reel/issues/1278) (the plan's open question 1).
The question: should Round 2 add a per-vertex polygon index (a storage buffer of polygon corners on the world mesh and on per-frame shapes, changing `SodVertex` and the `[I2]` flat-arena layout) so a fragment test fills each non-planar polygon by § 8.12's per-row rule, or should it apply that test only to per-frame shapes, leaving the world mesh on its tessellation fan?

- **Add the index (world mesh and per-frame shapes).**
  Every non-planar polygon, including rock `1167` (a `SCENERY.scn` `SP_LEAF` prop that production bakes into the world mesh), would be filled by a test meant to reproduce the per-row rule instead of by a fan (`[Hypothesis]` that it does; not traced live).
  It costs a vertex-layout change on `LOCATION`'s 6.7 M-vertex world mesh, a render-time measurement on lavapipe, and an outline (§ 8.11) that follows the same test; the census puts non-planar polygons on `195` stock shapes (`61` in reference `.ALL`s).
- **Per-frame shapes only.**
  The winding test would apply only where shapes are drawn per frame, and the world mesh would keep the default vertex-0 fan, so baked `1167` keeps its wedge at `location` `7097` unless a tessellation fan change is adopted separately.
  It avoids the world-mesh layout change.
  The evidence for a tessellation route: Round 1 applied the vertex-1 fan at tessellation to all `195` shapes and lifted `location:7097` by `+0.0298` SSIM (`0.9128` to `0.9426`), but did not adopt (the target had `2` scored frames against the `3`-frame bar, and `intro:1387` and `intro:2619` fell); the winding test's own effect on `7097` is untested.

Either way, the census, clipper reading and span model are recorded in [`prop-shape-loss.md` § 2.3](../../../research/parity/prop-shape-loss.md) and [`sod-vm-lines-spans.md` § 8.12](../../../research/playone-exe/sod-vm-lines-spans.md).
