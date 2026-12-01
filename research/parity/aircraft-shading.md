---
summary: "Where aircraft shading differs from PLAYONE with shape and place matching: no dither; Gouraud vertex levels off by one to several steps; the dropped fraction and fan triangulation are minor leads."
sidebar_label: "Aircraft shading"
---

# Parity: Aircraft Shading

`[Bounded Observation]`: ten frames, BOMB 958, 1277, 1585, 1904, 2850 and 3158, LOCATION 134 and 1233, LAND 12 and INTRO 1002, on lavapipe at `main` `b38cb3c`.
Covers the readouts' "shading differs, shape and place match" notes on aircraft: what the differing pixels are, and the causes tested.
The rule PLAYONE shades by is [`terrain-shade.md`](../playone-exe/terrain-shade.md) sections 5-7; how our decoder colours a polygon is [`sod-vm-execution.md` § 8.5](../playone-exe/sod-vm-execution.md#85-polygon-colour-at-shade-time); the aircraft's body and place are [`hero-aircraft-placement.md`](hero-aircraft-placement.md).

## 1. What the differing pixels are

Of 29,826 actor pixels in the ten frames, 10,463 differ from the capture: 5,319 by one index, 1,384 by two, 3,760 by three or more.
Attributed to faces through a render that draws each polygon's ordinal:

| Class | Pixels | At a face edge |
|---|---|---|
| The capture shows another colour group (another face, material or the background) | 1,893 | 1,781 |
| The face's median `capture - ours` is not 0 (shade-index choice) | 5,008 | 1,858 |
| The face's median is 0 and pixels differ (ramp phase) | 3,562 | 1,644 |

The mix differs by film: on BOMB the shifted faces lead (BOMB 1277: 892 of 1,312), on LOCATION 134 other groups and phase do (335 and 367 of 769).
At BOMB 958, 193 of the 524 are on the left wing's top face, where the capture's lowest two rows carry a slow ramp and a row of index 95 that ours does not ([`bomb-958-wing-shading-b38cb3c.png`](../../work/2026-12/1434_aircraft-shading/images/bomb-958-wing-shading-b38cb3c.png)).
_Source: [mismatches by face](../../work/2026-12/1434_aircraft-shading/journal.md#2026-12-01-mismatches-by-face-against-the-faces-own-offset)._

**No dither.**
Inside a face, the capture has at most 3.9% of pixels whose two opposite neighbours agree with each other and not with it (a two-entry alternating dither would give about half; this test sees alternation, not a coarser pattern), and its faces fit a screen-space plane with a median RMS of 0.34 index on Gouraud triangles and 0.38 on larger Gouraud polygons, against our 0.29.
So a "dithered" note on these frames is the Gouraud ramp `0x75DB` writes, not a pattern.
_Source: [no dither pattern](../../work/2026-12/1434_aircraft-shading/journal.md#2026-12-01-no-dither-pattern-in-the-captured-aircraft)._

**Flat faces agree; Gouraud vertex levels do not.**
Fitting per-vertex levels to the capture from per-corner weight renders, 175 of 180 flat-face vertices land within the fraction we drop.
On Gouraud triangles 39 of 87 vertices are beyond it, 14 by more than a further level (BOMB 958 ordinal 35: -1.0, +0.8 and -2.5 levels), in both directions on one face; on Gouraud polygons of four to six corners 80 of 142.
_Source: [per-vertex levels](../../work/2026-12/1434_aircraft-shading/journal.md#2026-12-01-per-vertex-levels-fitted-to-the-capture)._

## 2. Leads: the vertex fraction and the edge walk

Two differences between our Gouraud fill and `0x75DB` were measured; neither owns most of the pixels.

* **The vertex fraction, floored.**
  PLAYONE keeps each vertex's 8.8 value and writes the high byte; we give each vertex a whole level and round.
  Carrying the fraction and flooring (switch `DBG_SHADE_FRAC`) leaves 10,162 of the 10,463 mismatches (301 fewer, 2.9%), fewer on five frames, as many on two (BOMB 958 and 1585), more on three (BOMB 3158, LOCATION 134, INTRO 1002).
  _Source: [the vertex fraction floored](../../work/2026-12/1434_aircraft-shading/journal.md#2026-12-01-the-mismatches-and-the-vertex-fraction-floored)._
* **Edge walk against a triangle fan.**
  `0x75DB` interpolates along a polygon's left and right edges, then across the span ([`terrain-shade.md`](../playone-exe/terrain-shade.md) section 6); we fan a polygon into triangles.
  For four or more corners whose levels are not coplanar on screen the two differ.
  A scratch simulation on BOMB's polygons differs from the capture on 2,134 interior pixels by the edge walk and 2,497 by the fan (triangles, where the two agree: 917 and 931); on the other films the simulation does not reproduce our own render and says nothing.
  A render switch is the test ([#1465](https://github.com/neilsh/stunt-reel/issues/1465)).
  _Source: [the edge walk simulated](../../work/2026-12/1434_aircraft-shading/journal.md#2026-12-01-an-edge-walk-interpolation-of-polygons-simulated)._

## Ruled out

* **An alternating dither** in the captured aircraft: at most 3.9% isolated pixels inside a face, median plane-fit RMS 0.34 to 0.38 index ([journal](../../work/2026-12/1434_aircraft-shading/journal.md#2026-12-01-no-dither-pattern-in-the-captured-aircraft)).
* **The dropped vertex fraction as the main cause**: flooring the 8.8 value removes 2.9% of the mismatches ([journal](../../work/2026-12/1434_aircraft-shading/journal.md#2026-12-01-the-mismatches-and-the-vertex-fraction-floored)).
* **One wrong light per frame as the sole cause** on BOMB's actor (`0x7F0E`, lit by `(98, 32766, -21)` at 958, 1277 and 1904): the best-fitting light change lowers the vertex levels' RMS difference only from 3.22 to 2.75 at 1277 and 1.20 to 1.01 at 1904 ([journal](../../work/2026-12/1434_aircraft-shading/journal.md#2026-12-01-one-light-error-per-frame-does-not-fit-the-vertex-levels)).
  A light error mixed with another cause is not excluded.

## Open questions

1. Why Gouraud vertex levels differ, mostly by one to three steps and on 11 fitted vertices by more (up to 8.5; one 30-pixel triangle's fit by 22), in both directions on one face, while flat faces agree: candidates are the `SHADES` normals each vertex reads, the light the `0x1CFB` path hands on when the stored-matrix flag skips `071D` ([`terrain-shade.md`](../playone-exe/terrain-shade.md) open question 2), and the edge walk's own error on polygons, which contaminates the polygon fits.
   Fitting triangles only, on more frames, separates the last.
2. The edge walk and the floored fraction as a render switch and sweep ([#1465](https://github.com/neilsh/stunt-reel/issues/1465)).
3. The capture's other-group pixels at face edges (1,893): which face PLAYONE draws there where we draw another, a placement or draw-order question for [`hero-aircraft-placement.md`](hero-aircraft-placement.md).
