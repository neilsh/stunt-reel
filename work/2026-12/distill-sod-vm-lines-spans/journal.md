# Journal

## 2026-11-30: one-pixel lines' adoption scores, as § 8.10 held it

The change was adopted, every reference film's score rising, measured against main's ribbons restored by a temporary switch on the same commit; the journal entry cited below has each film's scores.
Each of `INTRO` camera 1's scored ticks gains 0.0034 to 0.0060: its power line about 437 m away, drawn by `ZLINETO` spans, is two continuous one-pixel cables, as the capture shows, where the 0.03 m ribbons came to scattered dots.

**Lives in** [`sod-vm-lines-spans.md`](../../../research/playone-exe/sod-vm-lines-spans.md) § 8.10; each film's scores are in [one-pixel screen lines scored](../../2026-11/415_screen-space-lines/journal.md#2026-11-11-one-pixel-screen-lines-scored-on-the-seven-reference-films).

## 2026-11-30: outline scores by step, as § 8.11 held it

With line quads on the per-frame shapes every reference film's score rose but `LOCATION`'s, which fell; with the world's line list added every film's rose, and at `LOCATION` tick 4170 the derrick's legs draw a pixel wider, as in the capture (judged by eye).

**Lives in** [`sod-vm-lines-spans.md`](../../../research/playone-exe/sod-vm-lines-spans.md) § 8.11, *The world mesh*; the scores are in [world-mesh slivers](../../2026-11/430_world-mesh-slivers/journal.md#2026-11-12-world-mesh-slivers-by-conservative-rasterization-and-by-a-line-list-outline).

## 2026-11-30: the non-planar polygon item, as § 10 held it

* **Non-planar 4+ vertex polygons** (section 8.12, #1278), decided: no per-vertex polygon index.
  By the owner's decision of 2026-11-28 the world path (the baked remainder and the un-baked props' shared meshes) keeps the vertex-0 fan that `tessellate.rs` gives both, so `1167` keeps its `location` `7097` wedge; `616` polygons across `195` stock shapes (`61` in reference `.ALL`s) deviate more than `1%` of longest edge off their first-three plane ([`crossed-quad-0204.md`](../../../research/parity/drawing/crossed-quad-0204.md)).
  Still open: whether a tessellation fan change (a separate decision) or a live trace of what `PLAYONE` draws for the quad would change this; Round 1's vertex-1 fan was measured at `bbab7d2a`, before #1291, with every prop baked, and not re-measured under `Bake::Shared`, where no change is expected since the fan is set before the bake, while the winding test's own effect on `7097` is untested.
  _Source: [the owner stops Round 2 at per-frame shapes](../../2026-11/1278_nonplanar-quads/journal.md#2026-11-28-the-owner-stops-round-2-at-per-frame-shapes); the reasoning in full: [the journal](../../2026-11/distill-sod-vm-lines-spans/journal.md#2026-11-28-the-owner-stops-non-planar-polygons-at-per-frame-shapes)._

**Lives in** [`sod-vm-lines-spans.md`](../../../research/playone-exe/sod-vm-lines-spans.md) § 10, *Non-planar 4+ vertex polygons*, and [`crossed-quad-0204.md`](../../../research/parity/drawing/crossed-quad-0204.md).

## 2026-11-30: line widths counted at 640x480 and 1280x960

A steep line quad is as wide, but a shallow one is one Mode 13h row tall, 2.4 page rows at 640x480 and 4.8 at 1280x960, so in some columns it is one page pixel thicker than a shallow world outline: on lavapipe, with the shallow line of test `world_and_shape_outlines_are_one_column_wide_at_1x_and_2x`, its ends left out, each column the world outline crossed held 2 page pixels at 640x480 and 4 at 1280x960, while the line quad held 3 in 38 of 94 columns at 640x480 and 5 in 154 of 192 at 1280x960, and 2 or 4 in the rest.

**Lives in** [`sod-vm-lines-spans.md`](../../../research/playone-exe/sod-vm-lines-spans.md) § 8.11, *The world mesh* ([#1384](https://github.com/neilsh/stunt-reel/issues/1384)).

## 2026-11-30: near-distance scores and outline cost, as §§ 8.11 and 8.13 held them

On `LOCATION` the outline is 6.4 million edges, 51.5 MB of indices, and a whole-film render took about 16 % longer (two runs each).

On the evidence track 0.05 m's largest film-mean change against 0.1 m was `balloon`'s +0.0002, from depth ties rather than cut geometry, and 0.01 m lowered all seven; the default stays 0.1 m, and whether to lower it is [#955](https://github.com/neilsh/stunt-reel/issues/955) ([`attribution.md` § 2](../../../research/parity/surveys/attribution.md#2-current-breakdown)).

**Lives in** [`sod-vm-lines-spans.md`](../../../research/playone-exe/sod-vm-lines-spans.md) § 8.11, *The world mesh*, and § 8.13, each citing the journal entry its figures came from.

## 2026-11-30: five Ruled out entries, as the note held them

* **Conservative rasterization for the world mesh's slivers** (section 8.11): it likely over-covers, taking every pixel a triangle touches (inferred); with the world drawn that way `CTRY` and `LOCATION` fell, and with the per-frame shapes drawn that way too every film fell ([world-mesh slivers](../../2026-11/430_world-mesh-slivers/journal.md#2026-11-12-world-mesh-slivers-by-conservative-rasterization-and-by-a-line-list-outline)).
* **Outlining the world's terrain and ocean** (section 8.11): with the line-list outline it moved `LAND` and `BALLOON` below the base without world outlines, where props alone raised both ([world-mesh slivers](../../2026-11/430_world-mesh-slivers/journal.md#2026-11-12-world-mesh-slivers-by-conservative-rasterization-and-by-a-line-list-outline)).
* **Missing placements as the cause of `INTRO`'s faint conifer field at tick 3301** (section 8.11): in a 60 × 60 crop of that tick the pines match the capture's in position, judged by eye at 8×, and the slivers explain part of the gap; tick 3290 was not compared ([what thins the INTRO conifer field](../../2026-11/426_intro-conifers/journal.md#2026-11-12-what-thins-the-intro-conifer-field)).
* **A per-polygon facing test in `PLAYONE`** (section 8.12): none of the routines section 8.12 lists, with `0xC9D4`'s rejection exit `0xC9CB` and `0xC50E`'s `0xC6AF`, `0xC65A` and `0xC88E`, computes a normal or a signed area; the authored facing flags `REJ`, `REJVEC` and `REJ2D` (section 8.6) gate sections, and the scenery walker's ground-leaf test `CS:0x23BF` gates a ground leaf, not a shape polygon ([the span builder read](../../2026-11/850_playone-back-face-cull/journal.md#2026-11-20-the-polygon-span-builder-read-for-a-facing-test)).
* **Non-planar 4+ vertex polygon triangulation (`DBG_NONPLANAR_QUAD=1,2`)** (section 8.12, #1278): on canonical lavapipe, fanning the `195` non-planar stock shapes from vertex `1` raises `location:7097` by +0.0298 but misses adoption (the target has 2 scored frames of the 3 the bar needs), and dropping those polygons lowers the film mean to `0.9243` ([`crossed-quad-0204.md`](../../../research/parity/drawing/crossed-quad-0204.md); [round 1 sweep](../../2026-11/1278_nonplanar-quads/journal.md#2026-11-28-round-1-triangulation-sweep-on-non-planar-polygons)).

Our renderer's slide planes, decal ties and terrain forms that failed are under [`truncated-vertices.md` Ruled out](../../../research/parity/drawing/truncated-vertices.md#ruled-out).

**Lives in** [`sod-vm-lines-spans.md`](../../../research/playone-exe/sod-vm-lines-spans.md) *Ruled out*, one shorter line each with the same links.
The pointer to `truncated-vertices.md` lives in § 8.14's last line.
