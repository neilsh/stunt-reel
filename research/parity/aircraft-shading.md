---
summary: "Where aircraft shading differs from PLAYONE with shape and place matching: no dither; drawing PLAYONE's edge walk over 8.8 vertex shades cut actor mismatches on ten frames by 41%, and dropping a red-ramp level adjustment PLAYONE makes only for `SHADE*` colours 7% fewer; of the rest ramp phase leads (45%, mostly one index), then other colour groups at face edges and face shifts, and 74% of graded vertex levels agree, most outliers on small, poorly fitted faces."
sidebar_label: "Aircraft shading"
---

# Parity: Aircraft Shading

`[Bounded Observation]`: ten frames, BOMB 958, 1277, 1585, 1904, 2850 and 3158, LOCATION 134 and 1233, LAND 12 and INTRO 1002, on lavapipe at `main` `b38cb3c` (#1434), after the edge walk at `d27cf3d` (#1497), and with the red-ramp fix over `cca8f87` (#1498).
Covers the readouts' "shading differs, shape and place match" notes on aircraft: what the differing pixels are, and the causes tested.
The rule PLAYONE shades by is [`terrain-shade.md`](../playone-exe/terrain-shade.md) sections 5-7; how our decoder colours a polygon is [`sod-vm-execution.md` § 8.5](../playone-exe/sod-vm-execution.md#85-polygon-colour-at-shade-time); the aircraft's body and place are [`hero-aircraft-placement.md`](hero-aircraft-placement.md).

## 1. What the differing pixels are

Since the edge walk (section 2) and the red-ramp fix (below), 5,711 of 29,824 actor pixels in the ten frames differ from the capture.
Attributed to faces through a render that draws each polygon's ordinal:

| Class | Pixels | At a face edge | Off by one index | After the walk, before the fix | Before the walk |
|---|---|---|---|---|---|
| The face's median `capture - ours` is 0 and pixels differ (ramp phase) | 2,579 | 1,335 | 2,043 | 2,477 | 3,562 |
| The capture shows another colour group (another face, material or the background) | 1,894 | 1,782 | 4 | 1,894 | 1,893 |
| The face's median `capture - ours` is not 0 (shade-index choice) | 1,238 | 742 | 651 | 1,793 | 5,008 |

Ramp phase leads, mostly by one index; the walk took most of the face shifts and the fix most of INTRO 1002's, neither touched the other-group pixels, and 67% of what is left sits at a face edge.
The mix differs by film: BOMB's six frames are 1,461 ramp phase of 3,090, LOCATION's two mostly ramp phase and other group (809 and 610 of 1,488).
_Source: [after the fix](../../work/2026-12/1498_vertex-level-offsets/journal.md#2026-12-01-actor-mismatches-and-vertex-levels-without-the-adjustment); [after the walk](../../work/2026-12/1497_post-walk-mismatches/journal.md#2026-12-01-the-remaining-mismatches-by-class); before the walk, [#1434's split](../../work/2026-12/1434_aircraft-shading/journal.md#2026-12-01-mismatches-by-face-against-the-faces-own-offset)._

**The red ramp's two steps.**
`PLAYONE` takes two steps off a `SHADE*` colour on ramp `0x10` but not off a `GVPOLY` or `GVPOLY16` vertex ([`sod-vm-execution.md` § 8.5](../playone-exe/sod-vm-execution.md#85-polygon-colour-at-shade-time)); our decoder took them off both until #1498.
That was INTRO 1002's one-way lean (the capture higher, `capture - ours` +1 on 319 pixels and +2 on 259, against 26 and 31 below): without it the frame's actor mismatches fall from 1,186 to 768 and LAND 12's from 400 to 365, with BOMB's and LOCATION's unchanged.
_Source: [the Gouraud routes add no base-0x10 adjustment](../../work/2026-12/1498_vertex-level-offsets/journal.md#2026-12-01-the-gouraud-routes-add-no-base-0x10-adjustment)._

**No dither.**
Inside a face, the capture has at most 3.9% of pixels whose two opposite neighbours agree with each other and not with it (a two-entry alternating dither would give about half; this test sees alternation, not a coarser pattern), and its faces fit a screen-space plane with a median RMS of 0.34 index on Gouraud triangles and 0.38 on larger Gouraud polygons, against our 0.29 before the walk.
So a "dithered" note on these frames is the Gouraud ramp `0x75DB` writes, not a pattern.
_Source: [no dither pattern](../../work/2026-12/1434_aircraft-shading/journal.md#2026-12-01-no-dither-pattern-in-the-captured-aircraft)._

**Flat faces agree; 74% of graded vertex levels do.**
Per-vertex levels fitted to the capture and to our walk-drawn render, from per-corner weight renders drawn by the triangle fan (single-corner renders through the walk do not add up to weights, as the walk is not linear in its corner values):
of 148 vertices on faces whose levels are one value, 145 agree within half a level; of 99 on graded triangles 65 agree, 19 differ by up to one more level and 15 by more; of 162 on graded polygons 127, 21 and 14 (119, 21 and 22 before the red-ramp fix).
Before the walk 110 of 229 Gouraud vertices were within the dropped fraction, a count by decoded kind and a 0-to-1 window, so not like for like.
The 16 graded faces with a vertex beyond 1.5 levels are small and poorly fitted: a median 32 interior pixels against 74.5 for the other graded faces, and the capture's plane fit misses them by a median 0.78 index RMS against 0.35.
The largest deltas are on the worst fits (LOCATION 134 ordinal 24, -22.9 at capture RMS 3.51; LAND 12 ordinal 6, +10.4 at 1.95; BOMB 1277 ordinals 6 and 8, -7.8 and -7.9 on 14 and 17 pixels), where a corner extrapolated from few pixels cannot be told from a level difference.
Well fitted and still off: BOMB ordinal 13 at 1585 and 1904, two corners by -2.3 to -3.8, the same face agreeing on every corner at 2850, and BOMB 1277 ordinal 35, +4.0 on one corner (75 pixels, capture RMS 0.53).
Ordinal 13's difference is not in its levels: traced live on Patch #3, `PLAYONE` hands its filler the corners `32 + 9/256`, `54 + 26/256`, `53 + 218/256` and `32` at 1588 to 1610 and at 1911, and `32 + 10/256`, `54 + 27/256`, `53 + 218/256` and `32` at 2852 to 2885, where ours are `32 + 9/256`, `54 + 27/256`, `53 + 219/256` and `32` at 1585 and 1904 and `32 + 10/256`, `54 + 27/256`, `53 + 219/256` and `32` at 2850; the light it hands the shape, `(98, 32764, -22)` against our `(98, 32766, -21)`, leaves the 33 shade words within 2 of ours (512 to a step).
So the two to four steps at 1585 and 1904 are not in the light, the shade words or the corner levels; what is left is which pixels the fill covers or how it steps from those corners, including our screen corners, which were not compared (the two bright corners are the top edge, one row out of level at 1588 to 1610 and level at 1911 and 2852).
`[Bounded Observation]`: one film, one face, Patch #3 under DOSBox-X 2026.10.01.
_Source: [PLAYONE hands face 13 the levels we do](../../work/2026-12/1518_bomb-actor-light-trace/journal.md#2026-12-01-playone-hands-face-13-the-levels-we-do)._
_Source: [per-vertex levels after the walk](../../work/2026-12/1497_post-walk-mismatches/journal.md#2026-12-01-per-vertex-levels-fitted-after-the-walk), [single-corner renders through the walk](../../work/2026-12/1497_post-walk-mismatches/journal.md#2026-12-01-single-corner-renders-through-the-walk-are-not-weights), [the remaining outliers](../../work/2026-12/1498_vertex-level-offsets/journal.md#2026-12-01-the-remaining-outliers-sit-on-small-poorly-fitted-faces)._

## 2. The edge walk and the vertex fraction

Since [#1465](https://github.com/neilsh/stunt-reel/issues/1465) the renderer fills each Gouraud polygon of a per-frame shape (an aircraft) by `PLAYONE`'s own rule: each vertex's 8.8 shade, stepped down the polygon's left and right edges and across each span as `0xCA5D` and `0x75DB` do ([`terrain-shade.md` § 6](../playone-exe/terrain-shade.md#6-the-filler-writes-an-index-ramp), [ADR 0062](../../docs/adr/0062-per-frame-gouraud-polygons-are-filled-by-playones-edge-walk.md)).
Scenery and the ground keep the triangle fan with whole vertex levels.

On the ten frames the walk leaves 6,164 of 10,461 actor mismatches (41% fewer), fewer on nine frames and 35 more on INTRO 1002.
The 8.8 fraction alone, floored over the fan, leaves 10,167 (2.8% fewer), close to #1434's `DBG_SHADE_FRAC`; the walk on polygons of four or more corners, with the floored fraction on triangles, leaves 6,445.
_Source: [actor pixels by variant](../../work/2026-12/1465_gouraud-edge-walk/journal.md#2026-12-01-actor-pixels-on-1434s-ten-frames-by-variant)._

Over the seven reference films the walk moved mean SSIM from 0.9298 to 0.9306 on lavapipe, `balloon` most (+0.0037), with no film and no frame down past the adoption rule's bars; the gain is near the noise floor of ±0.002, and `balloon`'s, on 40 frames outside every target, is not attributed to particular pixels.
_Source: [the sweep](../../work/2026-12/1465_gouraud-edge-walk/journal.md#2026-12-01-sweep-evidence-track)._

The walk does not change the vertex levels themselves; section 1 gives what the remaining mismatches are.

## Ruled out

* **An alternating dither** in the captured aircraft: at most 3.9% isolated pixels inside a face, median plane-fit RMS 0.34 to 0.38 index ([journal](../../work/2026-12/1434_aircraft-shading/journal.md#2026-12-01-no-dither-pattern-in-the-captured-aircraft)).
* **The dropped vertex fraction as the main cause**: flooring the 8.8 value removes 2.9% of the mismatches ([journal](../../work/2026-12/1434_aircraft-shading/journal.md#2026-12-01-the-mismatches-and-the-vertex-fraction-floored)).
* **The edge walk as the main cause of the remaining mismatches**: with the walk drawn, 6,164 of the 10,461 still differ (section 2).
* **A shade slot written by two `SHADES` lists**, whose order would then decide a vertex's level: no stock aircraft (`0x7F00..0x7FFF`, 55 shapes, 27 with two to six lists) writes one slot twice ([journal](../../work/2026-12/1498_vertex-level-offsets/journal.md#2026-12-01-no-stock-aircraft-reuses-a-shade-slot)).
* **The stored-matrix branch of `0x1CFB`** lighting an aircraft: it also drops the object's own rotation, which the aircraft's drawn shapes show they keep ([`terrain-shade.md`](../playone-exe/terrain-shade.md) open question 2).
* **The light or the shade words behind BOMB ordinal 13's darker corners**: traced live, the corner levels `PLAYONE` hands the filler are ours to within 1/256 of a step at 1588, 1911 and 2852, from a light 0 to 2 units off ours per component and shade words within 2 of ours (512 to a step) ([journal](../../work/2026-12/1518_bomb-actor-light-trace/journal.md#2026-12-01-playone-hands-face-13-the-levels-we-do)).
* **One wrong light per frame as the sole cause** on BOMB's actor (`0x7F0E`, lit by `(98, 32766, -21)` at 958, 1277 and 1904): the best-fitting light change lowers the vertex levels' RMS difference only from 3.22 to 2.75 at 1277 and 1.20 to 1.01 at 1904 ([journal](../../work/2026-12/1434_aircraft-shading/journal.md#2026-12-01-one-light-error-per-frame-does-not-fit-the-vertex-levels)).
  A light error mixed with another cause is not excluded.

## Open questions

1. Whether the 29 of 261 graded vertex levels still beyond one step are level differences or fits extrapolated from small faces (section 1), and why BOMB ordinal 13 fits two to four steps darker at two corners at 1585 and 1904 but not at 2850, when `PLAYONE` hands it our levels to within 1/256 of a step at all three: our screen corners against the traced ones (section 1) are untested; the top edge's row offset at 1588 cannot be the whole cause, since it is level at 1911.
2. The capture's other-group pixels at face edges (1,782 of 1,894 after the walk): which face PLAYONE draws there where we draw another, a placement or draw-order question for [`hero-aircraft-placement.md`](hero-aircraft-placement.md).
3. What the ramp-phase pixels are (2,579, 2,043 of them one index off, 1,244 inside a face), on faces whose median difference is 0: the walk's rounding, the polygons' screen corners, or level differences under one step; none is tested.
