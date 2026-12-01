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
  By the owner's decision of 2026-11-28 the world path (the baked remainder and the un-baked props' shared meshes) keeps the vertex-0 fan that `tessellate.rs` gives both, so `1167` keeps its `location` `7097` wedge; `616` polygons across `195` stock shapes (`61` in reference `.ALL`s) deviate more than `1%` of longest edge off their first-three plane ([`crossed-quad-0204.md`](../../../research/parity/crossed-quad-0204.md)).
  Still open: whether a tessellation fan change (a separate decision) or a live trace of what `PLAYONE` draws for the quad would change this; Round 1's vertex-1 fan was measured at `bbab7d2a`, before #1291, with every prop baked, and not re-measured under `Bake::Shared`, where no change is expected since the fan is set before the bake, while the winding test's own effect on `7097` is untested.
  _Source: [the owner stops Round 2 at per-frame shapes](../../2026-11/1278_nonplanar-quads/journal.md#2026-11-28-the-owner-stops-round-2-at-per-frame-shapes); the reasoning in full: [the journal](../../2026-11/distill-sod-vm-lines-spans/journal.md#2026-11-28-the-owner-stops-non-planar-polygons-at-per-frame-shapes)._

**Lives in** [`sod-vm-lines-spans.md`](../../../research/playone-exe/sod-vm-lines-spans.md) § 10, *Non-planar 4+ vertex polygons*, and [`crossed-quad-0204.md`](../../../research/parity/crossed-quad-0204.md).

## 2026-11-30: line widths counted at 640x480 and 1280x960

A steep line quad is as wide, but a shallow one is one Mode 13h row tall, 2.4 page rows at 640x480 and 4.8 at 1280x960, so in some columns it is one page pixel thicker than a shallow world outline: on lavapipe, with the shallow line of test `world_and_shape_outlines_are_one_column_wide_at_1x_and_2x`, its ends left out, each column the world outline crossed held 2 page pixels at 640x480 and 4 at 1280x960, while the line quad held 3 in 38 of 94 columns at 640x480 and 5 in 154 of 192 at 1280x960, and 2 or 4 in the rest.

**Lives in** [`sod-vm-lines-spans.md`](../../../research/playone-exe/sod-vm-lines-spans.md) § 8.11, *The world mesh* ([#1384](https://github.com/neilsh/stunt-reel/issues/1384)).
