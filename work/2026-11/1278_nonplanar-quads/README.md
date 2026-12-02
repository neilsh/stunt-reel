---
title: "LOCATION 7097 draws canyon rock 1167's non-planar quad 0x0204 across the lower left where PLAYONE draws none"
started: 2026-11-28
issue: 1278
outcome: "Round 1 sweep did not adopt the vertex-1 fan and the owner declined Round 2 (no per-vertex polygon index; comment dated 2026-11-28/29), so the world path keeps the vertex-0 fan and rock 1167 keeps its location 7097 wedge; the census and the clipper read are recorded (prop-shape-loss.md section 2.3, sod-vm-lines-spans.md section 8.12); crates/ unchanged."
---

# LOCATION 7097 draws canyon rock 1167's non-planar quad 0x0204 across the lower left where PLAYONE draws none

Attribution: not shown (see the journal); the title is the issue's own claim, and the bulk of the capture's index-77 patch (`2,251` of `2,485` px) does not need `0x0204`.

## Decision

Owner decision, 2026-11-28 (posted on [#1278](https://github.com/neilsh/stunt-reel/issues/1278), the plan's open question 1): stop at per-frame shapes and do not add a per-vertex polygon index.
Round 1 (`DBG_NONPLANAR_QUAD`, a vertex-1 fan of non-planar 4+ vertex polygons) did not adopt ([journal](journal.md#2026-11-28-round-1-triangulation-sweep-on-non-planar-polygons)); Round 2 is not built; `crates/` is unchanged.
The world path (the baked remainder and the un-baked props' shared meshes) keeps the vertex-0 fan that `tessellate.rs` gives both, so rock `1167` keeps its wedge at `location` `7097`; a change to the tessellation fan would be a separate decision ([journal](journal.md#2026-11-28-the-owner-stops-round-2-at-per-frame-shapes)).

The two options, kept as the record of what was weighed:

- **Add the index (world stream, shared meshes and per-frame shapes): declined.**
  A storage buffer of polygon corners would have let a fragment test fill each non-planar polygon by the row test of § 8.12 instead of by a fan (`[Hypothesis]` that it matches; not traced live), including `1167`: rock `1167` is a `SCENERY.scn` `SP_LEAF` prop whose quad `0x0204` sits in an `IFVIS` (`FacesEye`) section, so on `main` (`assemble.rs` `build_world` is `Bake::Shared` since #1291, and the world streams per frame since #1093) `mesh.rs` `push_gated_props` makes it a `WORLD_GATED` node that `Sharing::share` likely turns into an empty-window node over a shape-local `SharedMesh` (likely, not dumped: it needs no per-placement `OP_TAP` decode, no ground snap and no triangle on the ground plane).
  It would have cost: `SodVertex` (`size_of` 32, gated by `G03`) would grow in the `SharedMesh`es (once per shape mesh, not per placement), in the baked remainder (ground-split, snapped and `OP_TAP` placements) and in each frame's streamed vertices (up to about `4.61` MiB a frame today, ADR 0060), so the corner buffer must reach the streamed draw; it also needs a render-time measurement on lavapipe and an outline (§ 8.11) that follows the same test; the census puts non-planar polygons on `195` stock shapes (`61` in reference `.ALL`s).
- **Per-frame shapes only: the stopping point.**
  The world path keeps the vertex-0 fan, so `1167` keeps its wedge at `location` `7097` unless a tessellation fan change is adopted separately; this avoids the `SodVertex` change.
  The evidence for a tessellation route: Round 1 applied the vertex-1 fan in `tessellate.rs` to all `195` shapes and lifted `location:7097` by `+0.0298` SSIM (`0.9128` to `0.9426`) but did not adopt (`winner: none adopts (best DBG_NONPLANAR_QUAD=1: film means short of +0.002 each or +0.004 on one; target branch needs 3 scored target frames, has 2)`), with `intro:1387` (`-0.0144`) and `intro:2619` (`-0.0072`) the guard-frame cost; it was measured at `bbab7d2a`, before #1291, with every prop baked, and since the fan is set before the bake no change is expected under `Bake::Shared`, but it was not re-measured; the winding test's own effect on `7097` is untested.

The census, clipper reading and span model are recorded in [`prop-shape-loss.md` § 2.3](../../../research/parity/drawing/prop-shape-loss.md) and [`sod-vm-lines-spans.md` § 8.12](../../../research/playone-exe/sod-vm-lines-spans.md).
