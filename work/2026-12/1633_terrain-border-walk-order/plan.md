# Plan: give the patch PLAYONE's walk paints later the terrain border row (#1633)

**Goal**: read from `PLAYONE.EXE` which Ground polygon the scenery walk paints later at each kind of terrain border, check that order against the capture's border rows, and, if it holds, give the later polygon's terrain line the shared row, judged on the evidence-backed track.

**Starts from**: `main` at `b7c2039` (#1625 merged): [`terrain-loss.md` § 5](../../../research/parity/drawing/terrain-loss.md#5-balloon-804-1178-terrain-borders-a-row-short-on-one-side) and open question 1, [`world-scene-ground-pass.md` § 6.10](../../../research/playone-exe/world-scene-ground-pass.md#610-flat-sea-level-patches-first-then-hills-and-props-in-walk-order), #1602's walk replay (`work/2026-12/1602_shore-hill-paint-order/scripts/`), #1613's page-side switch (`work/2026-12/1613_terrain-line-side/switches/DBG_SIDE.diff`).

## What is already known

* The root `SP_2NODE` paints the 56 flat sea-level polygons before everything else (`[Established]`).
* Below that, a plane or slope node visits its far side first and the eye's side last; `SP_2NODE` visits `ptr` then `next` with no eye test (`0x1EC0`); a `SP_GLEAF` chain is drawn in chain order, each polygon only when `n · floor(eye) − d < 0` (`0x23C5..0x23EC`).
* So every pair of Ground polygons has a walk order at a given eye: the node where their tree paths part decides it.
* #1613's page side (the patch below a shallow edge wins) raised every film by +0.0009 mean but put `location` 4995-5149 down to −0.0105 (heuristic track, ruled out).

## Phase 1: read the order (research, Python on the image)

1. **Where faces of one hill part.**
   For each pair of Ground polygons that share an edge in `MAP.BIN` (two areas with two common anchor corners), find the tree node where their paths part (#1602's `paths.py` generalised): `SP_2NODE` (eye-free), plane or slope (eye-dependent), or the same `SP_GLEAF` chain (chain order).
   Tabulate the counts by border kind: hill against hill (different ramps), facets of one hill (one ramp), hill against a raised flat patch, hill against sea-level flat ground.
   Confirm the `SP_GLEAF` chain handler's order and the `SP_GROUND` split from the disassembly (`mise run re-tool -- disasm`), citing offsets.
2. **The later polygon at the frames' borders.**
   A script that, for a frame's eye (`mise run scene-walk`) and the capture, samples columns, finds each terrain border in the capture and in our render, ray-casts the pixel on each side to its `MAP.BIN` area (#1602's `shore.py` method), and records which area the walk paints later and which area the capture gives the border row to.
   Frames: `balloon` 1090 and a spread over 804-1178 (looking down), `location` 5127 and two more in 4995-5149 (looking along), `land` 320, `intro` 1090.
   Answer the issue's second question here: whether the region above the flat ground's edges on `balloon` 804-1178 is a hill's foot or a farther flat patch.
3. **Verdict of Phase 1.**
   The order predicts the capture if the later area owns the row at most mismatched border pixels on both the looking-down and the looking-along frames, where the page side failed on the latter.
   If it does not, record the order and the mismatch, rule the rule out without a renderer change, and stop.

Tier: the tree reading `[Established]` where it is read at offsets; the per-frame order `[Hypothesis]` unless a DOSBox-X breakpoint confirms one frame (optional: `debug-x` runs in the cloud after `mise run dosbox-x-build`).

## Phase 2: the renderer rule (only if Phase 1 holds)

1. **Core (`stunt-core`, pure, `[I7]`).**
   Give each terrain patch (each `MAP.BIN` area the world draws) its tree path, as placements carry theirs (`PartitionStep`), and add a function returning, for an eye, each patch's walk rank (the order `slot_order.rs` already computes between two paths).
   Unit tests on a synthetic tree: an `SP_2NODE` pair keeps `ptr` first from any eye; a plane pair flips with the eye's side.
2. **Neighbours.**
   For each terrain outline edge, the patch on its other side (the area sharing both its corners), or none.
   It travels on the render-local per-corner data (`GpuCorner`), not on `SodVertex`, so no seam contract changes.
3. **Render (`stunt-render`).**
   Each frame, upload the patches' ranks to a small storage buffer.
   In `edge_depth`, a terrain line whose patch ranks after its neighbour's takes its plane's depth pulled nearer (as #1613's `DBG_SIDE`'s pull), every other terrain line as now; a sweep switch picks the pull (0.5%, 5%) and a control that inverts the comparison.
4. **Sweep and verdict.**
   `--track evidence`, citing the offsets of Phase 1, `--target balloon:804-1178`, recorded under `sweeps/`.
   Adopt by the winner line; on adoption, repin `expected/lavapipe.toml`, update the ADR 0059 context if the line depth rule changes, and write the rule into `terrain-loss.md` § 5.

## Records

* Journal entries in this folder for Phase 1 and Phase 2, scripts under `scripts/`.
* `world-scene-ground-pass.md` § 6.10 gains the border order with offsets; `terrain-loss.md` § 5 and open question 1 are rewritten.
* One PR; its body's Route line records the model and tier.

## Coordination

#1634 (a global pixel bias) may land first: merge `origin/main` before the sweep and rerun the baseline from it.
