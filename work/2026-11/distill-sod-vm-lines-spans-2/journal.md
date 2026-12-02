# Journal: distilling `sod-vm-lines-spans.md`, second pass

Text of [`sod-vm-lines-spans.md`](../../../research/playone-exe/sod-vm-lines-spans.md) as of commit `76d14299` that the second distillation condensed, moved here verbatim.
Only relative link paths changed.

## 2026-11-24: the summary before the second distillation

> summary: "The SOD VM's lines and polygon spans: `MOVETO`/`ZLINETO`/`LINECOL` lines, polygon spans that include both ends, and the span test that culls an anticlockwise polygon with its outline, the polygon clipper, which cuts at the view pyramid's sides and has no near plane, and the register projectors and anchor transform, which truncate an unclipped vertex's screen offset toward the projection centre."

**Lives in** the note's frontmatter `summary:`, whose value this distillation replaced.

## 2026-11-28: the clipping bullet as section 8.12 held it

* **Clipping (`[Established]`, static).**
  `0x9D3A` sets outcode bits `0..4` (`z' <= 0`, `x' >= z'`, `x' < -z'`, `y' >= z'`, `y' < -z'`) and projects unflagged vertices as `col = idiv(x' << 8, z') + [41C8h]` (`0x9D69..0x9D77`) and `row = idiv(y' << 8, z') + [41CAh]` (`0x9D7A..0x9D88`).
  `0xC6AF` skips bit 0 (`shr cl, 2` at `0xC6BF`) and clips against sides `0` left (`x' = -z'`), `1` top (`y' = -z'`), `2` right (`x' = z'`), and `3` bottom (`y' = z'`), choosing the largest `t` from the outside endpoint.
  `0xC50E` tracks `work:0x812C` (last exit side, initialized `0xFF` at `0xC519`), `work:0x812A` (first entry side when `V_{N-1}` starts outside, `0xC5C8`), and `work:0x812B` (OR of visited outside outcodes: zeroed at `0xC51E`, ORed at `0xC592`).
  When `V_{N-1}` starts inside, the loop exits via `0xC567 -> 0xC602` (skipping `0xC5EF`); when `V_{N-1}` starts outside, `0xC5EF` closes `work:0x812C` to `work:0x812A` through `0xC65A`, or falls to `0xC5DA` (`work:0x812B >= 0x1E` and `0xC88E` whole-view test at `0xC5E1`) when `work:0x812C < 0`.
  `0xC65A` steps corners only clockwise (`cl = (cl + 1) & 3` until `cl == ch`, emitting `(col, row) = (-256,-256)` TL for side `0`, `(+256,-256)` TR for `1`, `(+256,+256)` BR for `2`, and `(-256,+256)` BL for `3` relative to `([41C8h], [41CAh])`), and `0xC5FB` (`cmp cl,ch; je 0xC602`) skips it when the exit and re-entry sides are equal, so nothing is emitted then.
  `[Hypothesis]` (not traced live; § 10 lists it open): otherwise it emits `(ch - cl) & 3` clockwise corners, where `1` is `ch` the clockwise-next side of `cl`, `3` the counter-clockwise-next side and `2` the opposite side, so a CCW back face leaving and re-entering two sides gets those corners rather than the one it passed outside.
  In `0xCA5D` (`0xCC84..0xCC9A` backward flat, `0xCDE6..0xCDFB` forward flat, `0xCB18..0xCB2C` backward Gouraud, `0xCBD1..0xCBE4` forward Gouraud), horizontal edges (`y_next == y_start`) advance the start vertex, while upward vertices (`y_next < y_start`) are skipped with `(y_start, x_start)` fixed until reaching `y_next >= y_start` (advancing if equal, else stepping a chord to `y_next > y_start`).

From [clipper corner insertion and integer span model](../1278_nonplanar-quads/journal.md#2026-11-28-clipper-corner-insertion-and-integer-span-model).

**Lives in** the note § 8.12, *Clipping*, § 8.13, *The outcode*, and [`memory-map-vm.md`](../../../research/playone-exe/memory-map-vm.md) `0x812A`–`0x812C`.

## 2026-11-29: the non-planar polygon entries as Ruled out and section 10 held them

* **Non-planar 4+ vertex polygon triangulation (`DBG_NONPLANAR_QUAD=1,2`)** (section 8.12, #1278): on canonical lavapipe, fanning the `195` non-planar stock shapes from vertex `1` raises `location:7097` by +0.0298 but misses adoption (the target has 2 scored frames of the 3 the bar needs), with `intro:1387` and `intro:2619` the guard-frame cost (a streak seen on `llvmpipe` only, absent on RTX 4070, its mechanism `[Hypothesis]`), and dropping those polygons lowers the film mean to `0.9243` ([round 1 sweep](../1278_nonplanar-quads/journal.md#2026-11-28-round-1-triangulation-sweep-on-non-planar-polygons)).

* **Non-planar 4+ vertex polygons** (section 8.12, #1278), decided: no per-vertex polygon index.
  The owner decided on 2026-11-28 to stop at per-frame shapes and not add a per-vertex polygon index, so the world path (the baked remainder and the un-baked props' shared meshes) keeps the vertex-0 fan that `tessellate.rs` gives both, and `1167` keeps its `location` `7097` wedge; `616` polygons across `195` stock shapes (`61` in reference `.ALL`s) deviate more than `1%` off their first-three plane ([`prop-shape-loss.md` § 2.3](../../../research/parity/drawing/prop-shape-loss.md#23-in-shape-cover-order-canyon-camera-pairing-and-crossed-quad-triangulation)).
  The index would have changed `SodVertex` (`size_of` 32, gated by `G03`) and the `[I2]` flat-arena layout, in the shared meshes, the baked remainder and each frame's streamed vertices; it would also have covered `1167`, a `SCENERY.scn` `SP_LEAF` prop whose quad sits in an `IFVIS` section and so likely draws from a shape-local `SharedMesh`.
  Round 1's vertex-1 fan was measured at `bbab7d2a`, before #1291, with every prop baked, and not re-measured under `Bake::Shared`, where no change is expected since the fan is set before the bake; the winding test's own effect on `7097` is untested.
  Still open: whether a tessellation fan change (a separate decision) or a live trace of what `PLAYONE` draws for the quad would change this.
  _Source: [the owner stops Round 2 at per-frame shapes](../1278_nonplanar-quads/journal.md#2026-11-28-the-owner-stops-round-2-at-per-frame-shapes); the question and its reasoning in full: [the journal](../distill-sod-vm-lines-spans/journal.md#2026-11-28-the-owner-stops-non-planar-polygons-at-per-frame-shapes)._

From [#1278's journal](../1278_nonplanar-quads/journal.md) and [the first distillation](../distill-sod-vm-lines-spans/journal.md#2026-11-28-the-owner-stops-non-planar-polygons-at-per-frame-shapes).

**Lives in** the note's Ruled out and § 10, and [`prop-shape-loss.md` § 2.3](../../../research/parity/drawing/prop-shape-loss.md#23-in-shape-cover-order-canyon-camera-pairing-and-crossed-quad-triangulation).
