---
summary: "How aircraft shading differs from PLAYONE: no dither; the edge walk, red-ramp fix, 12-bit camera, floored corners and span clip cut it; off corners explain much of the ramp phase."
sidebar_label: "Aircraft shading"
---

# Parity: Aircraft Shading

`[Bounded Observation]`: ten frames, BOMB 958, 1277, 1585, 1904, 2850 and 3158, LOCATION 134 and 1233, LAND 12 and INTRO 1002, on lavapipe at `main` `b38cb3c` (#1434), after the edge walk at `d27cf3d` (#1497), with the red-ramp fix over `cca8f87` (#1498), the other-group pixels split at `1f885c4` (#1499), the 12-bit camera at `83e580e` (#1553), and BOMB 1277's and LOCATION 1233's traced corners against renders at `e50cefb` (#1594).
Covers the readouts' "shading differs, shape and place match" notes on aircraft: what the differing pixels are, and the causes tested.
The rule PLAYONE shades by is [`terrain-shade.md`](../../playone-exe/terrain-shade.md) sections 5-7; how our decoder colours a polygon is [`sod-vm.md`](../../playone-exe/sod-vm.md#polygon-colour-at-shade-time); the aircraft's body and place are [`hero-aircraft-placement.md`](hero-aircraft-placement.md).

## 1. What the differing pixels are

**What is left.**
After the edge walk (section 2), the red-ramp fix and the 12-bit camera (both below), 3,665 of 30,107 actor pixels in the ten frames differ from the capture, attributed to faces through a render that draws each polygon's ordinal: 1,573 are ramp phase (the face's median `capture - ours` is 0; 1,094 of them off by one index), 1,488 other group (the capture shows another face, material or the background) and 604 shade choice (the face's median `capture - ours` is not 0).
The 12-bit camera took 2,046 of the 5,711 left before it, nearly all on BOMB and LOCATION; the walk took most of the face shifts and the red-ramp fix most of INTRO 1002's; neither touched the other-group pixels.
These ten-frame figures predate the floored walk corners and the span clip (below), which were measured on paired frames.
_Source: [the classes, walk to camera](../../../work/2026-12/distill-aircraft-shading/journal.md#2026-12-02-the-actor-mismatches-by-class-through-the-walk-the-red-ramp-fix-and-the-12-bit-camera); [the 12-bit camera](../../../work/2026-12/1552_aircraft-face-corners/journal.md#2026-12-02-the-12-bit-camera-takes-36-of-the-actor-mismatches)._

**The silhouette.**
After the 12-bit camera, of the 1,488 other-group pixels 733 are actor pixels where the capture shows the background ("over"), 547 lie where another face of the same actor has the capture's group (crease), 20 where another actor has it and 188 neither; 676 more, outside the class, are background pixels beside the actor where the capture shows the adjacent face's group ("under").
At the creases the capture took the face below at BOMB (71% of the weight) and the face to the right at INTRO (61%), before the camera.
_Source: [the silhouette before the camera](../../../work/2026-12/distill-aircraft-shading/journal.md#2026-12-02-where-the-other-group-pixels-sat-before-the-camera)._

**No span rule tested on our corners explains the silhouette.**
On ten frames `PLAYONE`'s span rule drawn on our corner pixels in place of our fill and outlines ([`sod-vm-spans.md`](../../playone-exe/sod-vm-spans.md#polygon-spans-include-both-ends), [`sod-vm-facing.md`](../../playone-exe/sod-vm-facing.md#back-faces-the-span-test)) (left ends by `0xCB18` or `0xCC53`, right ends by `0xCDE6`, both ends and rows inclusive) fixes 23% of the silhouette pixels and breaks nearly as many agreeing ones; none of the eight rules tested meets the plan's bar of 60% fixed, a tenth as many broken and 8 of 10 frames (Ruled out).
Over whole frames, where it also redraws per-frame scenery, that rule without outlines loses 373 pixels net; with our outlines kept it fixes 494, breaks 208 and gains on all ten frames, taking the class from 1,894 to 1,655.
The rules that fix most move vertex rows but break 2,000 to 3,000 agreeing pixels; that what moves those rows is local to some corners, not one rule, is `[Hypothesis]`.
`[Bounded Observation]`: ten frames, lavapipe; the span rule's instructions are `[Established]` static readings and what they do `[Hypothesis]`, the `0xCC53` left walk read for this.
_Source: [the span rules](../../../work/2026-12/distill-aircraft-shading/journal.md#2026-12-01-no-span-rule-tested-on-our-corners-explains-the-silhouette-pixels)._

**The red ramp's two steps.**
`PLAYONE` takes two steps off a `SHADE*` colour on ramp `0x10` but not off a `GVPOLY` or `GVPOLY16` vertex ([`sod-vm.md`](../../playone-exe/sod-vm.md#polygon-colour-at-shade-time)); our decoder took them off both until #1498.
That was INTRO 1002's one-way lean (the capture higher, `capture - ours` +1 on 319 pixels and +2 on 259, against 26 and 31 below): without it the frame's actor mismatches fall from 1,186 to 768 and LAND 12's from 400 to 365, with BOMB's and LOCATION's unchanged.
_Source: [the Gouraud routes add no base-0x10 adjustment](../../../work/2026-12/1498_vertex-level-offsets/journal.md#2026-12-01-the-gouraud-routes-add-no-base-0x10-adjustment)._

**No dither.**
Inside a face, the capture has at most 3.9% of pixels whose two opposite neighbours agree with each other and not with it (a two-entry alternating dither would give about half; this test sees alternation, not a coarser pattern), and its faces fit a screen-space plane with a median RMS of 0.34 index on Gouraud triangles and 0.38 on larger Gouraud polygons.
So a "dithered" note on these frames is the Gouraud ramp `0x75DB` writes, not a pattern.
_Source: [no dither pattern](../../../work/2026-12/1434_aircraft-shading/journal.md#2026-12-01-no-dither-pattern-in-the-captured-aircraft)._

**Flat faces agree; most graded vertex levels do.**
Per-vertex levels fitted to the capture and to our walk-drawn render, from per-corner weight renders drawn by the triangle fan (single-corner renders through the walk do not add up to weights, as the walk is not linear in its corner values), agree within half a level on 145 of 148 vertices of faces whose levels are one value, on 65 of 99 on graded triangles and on 127 of 162 on graded polygons; the 16 graded faces with a vertex beyond 1.5 levels are small and poorly fitted (a median 32 interior pixels against 74.5 for the other graded faces, and the capture's plane fit misses them by a median 0.78 index RMS against 0.35).
Refitted through the walk itself (a level difference is a corner more than one level off on a fit within 0.5 index RMS with at least 3 pixels within 2 of the corner), two corners pass as level differences: BOMB 958 ordinal 35 (-1.64) and LOCATION 1233 ordinal 21 corner 0 (+1.24); of the fan fit's 28 outliers, 8 agree within one level, 5 sit on fits missing the capture by more than 0.5 index RMS, 11 are extrapolated from fewer than 3 pixels near the corner and 3 were not refitted (BOMB 1277 ordinal 8, which the walk does not draw), and two corners the fan put below their ramp's base fit at the base, the level clamp.
`[Bounded Observation]`: ten frames, four films, lavapipe.
_Source: [the fan fit and the refit](../../../work/2026-12/distill-aircraft-shading/journal.md#2026-12-01-per-vertex-levels-fitted-by-the-fan-and-refitted-through-the-walk)._

**The hero sat low by the camera's 12-bit angles, not its placement.**
`PLAYONE`'s view matrix `0x80C0` turns by the view slot's angle words with their low 4 bits cleared, the builder's `word >> 4` lookup ([`coordinates-and-units.md` § 3.4](../../formats/concepts/coordinates-and-units.md#34-rotation-conventions--unit-quaternions-seam-2)), and ours by the full words: on BOMB's chase shot the pitch word drops 14 BAM (0.077 degrees) from 1580 to 1912 and 4 BAM from 2847, which lifts `PLAYONE`'s hero 0.29 to 0.35 rows and 0.07 to 0.12 rows.
Paired with our ticks by the traced eye (within 0.73 mm), every hull register with a vertex of ours, 1,258 over 37 frames, sits 0.05 to 0.45 rows lower in ours (mean 0.30), and the 12-bit angles alone take that to -0.10 to +0.11 (mean +0.02), with 1,185 rows on `PLAYONE`'s against 929.
The other terms move a row by less than 0.1 either way: the actor's position (lift included) -0.08 to +0.03 with a small bias (mean -0.02), its attitude, the eye, and our decoded vertex against the 16-bit register each within 0.1 and unbiased; the projection takes none.
Face 13's corners are that bias on points `PLAYONE` puts within 0.02 of a row boundary (-31.004 and -31.017 from 1620 to 1912, -26.998 from 2853), so the eye's, position's and vertex's hundredths decide which row each lands on: 100 of 148 corner rows agree as drawn, 97 with the 12-bit angles, 148 only with every term.
Clearing a word's low bits always lowers it, by at most 15 BAM (about 0.37 rows); that this always lifts `PLAYONE`'s picture against ours, as on this roll-free chase shot, is `[Hypothesis]` for other rolls and shots; our view and actors are built from the masked words since [#1553](https://github.com/neilsh/stunt-reel/issues/1553), at each slice keyframe ([`coordinates-and-units.md` § 3.4](../../formats/concepts/coordinates-and-units.md#34-rotation-conventions--unit-quaternions-seam-2)).
BOMB ordinal 13's corners, fitting -2.3 to -3.8 levels darker in the capture at 1585 and 1904, were our screen corners, not their levels: traced live, `PLAYONE` hands its filler our corner levels to within 1/256 of a step at the traced ticks, and some of its screen corners sat a row higher than ours at 1588 to 1610 and 1911 and none at 2852 to 2885, which the terms above together, not the 12-bit angles alone, account for; the walk fed its traced corners and levels gives the capture on 84 of 92 pixels at 1904.
`[Bounded Observation]`: one film, one shape, 37 frames, Patch #3; face 13 one film, one face, Patch #3 under DOSBox-X 2026.10.01.
_Source: [our BOMB hero sits low by the camera's 12-bit angle lookup](../../../work/2026-12/1532_bomb-hero-projection/journal.md#2026-12-02-our-bomb-hero-sits-low-by-the-cameras-12-bit-angle-lookup), [face 13's corners](../../../work/2026-12/distill-aircraft-shading/journal.md#2026-12-01-bomb-face-13s-darker-corners-are-our-screen-corners)._

**Corners a row or column off explain much of the ramp phase on six paired frames.**
Every Gouraud polygon's corners (each one the corner copier `0xC9D4` passes unclipped; a clipped one is skipped or drawn flat, and flat polygons are not traced here) and 8.8 levels, traced as `GVPOLY` and `GVPOLY16` hand them to the span builder and replayed in draw order through the walk, give the capture on 92.5% to 99.0% of the pixels they cover on six frames (BOMB 958, 1904, 2850 and 3158, LOCATION 134, LAND 12), each traced frame paired with its capture by that share above a floor of 90%.
Our faces match a traced polygon with the same corner count and every corner within 4 pixels: 124 of our 125 walked faces do.
Of the 700 ramp-phase pixels there, after the camera and before the floors, the traced replay gives the capture on 678 and the same replay with our corners on 249, so the corners explain 429 (61%) and `PLAYONE`'s levels and ramp base on our corners, through the ported walk, most of the rest; of the 348 shade-choice pixels the corners explain 176.
With the floored walk corners (below) the six frames have 548 ramp-phase and 276 shade-choice pixels, of which the corners left still explain 256 (47%) and 112.
`[Bounded Observation]`: six frames on three films, Patch #3 under DOSBox-X 2026.10.01, lavapipe.
_Source: [the floored walk corners](../../../work/2026-12/1595_walk-corner-floors/journal.md#2026-12-02-with-the-floored-walk-corners-off-playones-fall-from-63-to-45), [the six before the floors](../../../work/2026-12/distill-aircraft-shading/journal.md#2026-12-02-six-paired-frames-before-the-floored-walk-corners)._

**Of the four left out, BOMB 1277 and LOCATION 1233 pair; BOMB 1585 and INTRO 1002 do not.**
Traced again at other arm ticks and past each capture, a frame agrees with the capture on 91.6% of its pixels at BOMB 1277 and 98.9% at LOCATION 1233.
At BOMB 1277 all 15 of our walked faces match a traced polygon and the corners explain 166 of the 289 ramp-phase pixels (57%); at LOCATION 1233 all 21 match, 66 of 70 corners agree, and the corners explain 17 of the 145 ramp-phase pixels and none of the 67 shade-choice ones, of which `PLAYONE`'s levels on our corners give 63, so there the 8.8 levels are most of both.
BOMB 1585 and INTRO 1002 stay unpaired over eleven runs each: under the plan's breakpoints `PLAYONE` drew frames 2 to 4 ticks apart there, on one of two tick sets around BOMB 1585 and one around INTRO 1002 whatever the arm tick, never 1584 or 1586 nor 1001 to 1003, and the nearest agree on 89.0% and 76.8%.
`[Bounded Observation]`: two more paired frames, BOMB and LOCATION, Patch #3 under DOSBox-X 2026.10.01, lavapipe at `e50cefb`.
_Source: [BOMB 1277 and LOCATION 1233 pair](../../../work/2026-12/1594_retrace-four-aircraft-frames/journal.md#2026-12-02-bomb-1277-and-location-1233-pair-bomb-1585-and-intro-1002-do-not-at-any-arm-tick-tried), [the runs in full](../../../work/2026-12/distill-aircraft-shading/journal.md#2026-12-02-bomb-1277-and-location-1233-pair-bomb-1585-and-intro-1002-do-not)._

**PLAYONE paints 1 of 299 over pixels; the rest are our walked faces' fragments, outline quads and fill.**
Traced with its flat faces too (each table the flat filler `0x7571` is handed through the gateways `0x8010`, `0x8040` and `0x8069`: rows of inclusive `(left, right)` spans, with the colour in `CX`), `PLAYONE`'s actor paint, flat tables and Gouraud polygons in draw order, gives the capture on every pixel it paints on BOMB 958, 1277, 1904, 2850 and 3158 (the Gouraud polygons alone on 91.6% to 95.6% of the pixels they paint), on 97.7% at LOCATION 1233 and 99.8% at LAND 12.
On those seven frames no flat table or Gouraud polygon of an actor covers 298 of the 299 over pixels, and a flat table covers 1 (lines and dots were not traced); of ours, 245 are fragments of our walked faces, 49 are drawn only by our outline quads and 5 by our fill of a face that is not walked.
Of the 210 under pixels it paints 148, 72 with a flat face and 76 with a Gouraud polygon, each in the capture's index; no actor primitive covers the other 62, 57 of them at LOCATION 1233.
Our flat faces fall short of `PLAYONE`'s spans more than they run past them: on the 55 of 114 non-walked face pixel sets that match a traced table, our fill alone leaves 606 pixels the table paints and the capture shows and runs past its span on 4, and with our outline quads 298 and 35.
LOCATION 134's best traced frame agrees on only 94.1% and is left out; there a flat table covers 90 of its 201 over pixels.
`[Bounded Observation]`: seven frames on three films, Patch #3 under DOSBox-X 2026.10.01, lavapipe at `c1e0ff4`; the gateway's table and colour are `[Established]` static readings.
_Source: [PLAYONE's actors cover 1 of 299 over pixels](../../../work/2026-12/1628_flat-face-trace/journal.md#2026-12-02-playones-actors-cover-1-of-299-over-pixels-their-flat-and-gouraud-paint-gives-every-under-pixel-it-covers)._

**The walked faces' over pixels were their outline quads past the walk's span; we clip them now.**
An outline quad takes its edge ends' shape word, so a walked face's outline was walked as well, and the walk gave a fragment past `PLAYONE`'s span the nearer end's value instead of dropping it.
Before the clip, at `761241c`, the seven frames had 302 over pixels: 229 a walked face's outline quad past its span, 15 its outline inside the span, 2 its fill inside the span, 50 the outline quad of a face not walked and 6 the fill of a face not walked; no walked face's fill ran past its span, so 229 of the 246 walked fragments were outline quads past it.
Since [#1664](https://github.com/neilsh/stunt-reel/issues/1664), wherever the walk runs, a walked polygon's fragment, outline quads' included, that lies outside the rows and inclusive spans `0xCA5D` walks (`stunt_core::sod::gouraud::walk_covers`) is discarded; a polygon that falls back to the fan (section 2) is not clipped.
On the seven frames that fixed 376 pixels (228 of them over pixels; that the rest are where an outline crossed a neighbouring face is `[Hypothesis]`, not split) and broke 10, gaining on all seven; over the seven reference films it moved mean SSIM from 0.9599 to 0.9610 on lavapipe, every film up, `balloon` most (+0.0032), and no frame down by more than 0.005.
`[Bounded Observation]`: seven frames on three films and the seven reference films, lavapipe at `761241c`; the span rule is `[Established]` ([`terrain-shade.md` § 6](../../playone-exe/terrain-shade.md#6-the-filler-writes-an-index-ramp)).
_Source: [the walked faces' over pixels are their outline quads past the span](../../../work/2026-12/1664_walked-face-clip/journal.md#2026-12-02-the-walked-faces-over-pixels-are-their-outline-quads-past-the-walks-span), [the clip over every reference film](../../../work/2026-12/1664_walked-face-clip/journal.md#2026-12-02-the-clip-over-every-reference-film)._

**The clip exposed corners drawn off their pixels.**
At `TRAINTNL` 1189 the tunnel portal showed through 11 pixels of the biplane's underside on row 93, six that face 42's walk covers and its fan did not reach and five where flat face 38 began a row low: their corners missed their slide plane at the eye's height and were drawn up to a row off; since [#1702](https://github.com/neilsh/stunt-reel/issues/1702) such an actor corner is drawn on its pixel ([`truncated-vertices.md`](../drawing/truncated-vertices.md) § 2), and all 11 match the capture.
Column 160's red (index 19, rows 93 to 100) is the tail fin's face 94, seen edge-on 3.5 cm off its plane, behind the underside's centre panel, face 42: the panel lies between the lower wing's halves in their plane, so the decoder flags it a decal though no polygon lies under it, it wrote no depth, and the fin, a later decal, painted over it; the decals' depth draw now hides the fin there in the Modern look ([`render-model.md`](../drawing/render-model.md) § 3, overhangs), and in the parity look the actor painter draws the panel there, as the capture shows (#1736's by-eye gate, `SORT` in facing order).
Drawing face 42 as base geometry puts face 42 on all eight pixels, whose capture index, 64, is face 42's.
`[Bounded Observation]`: one frame, lavapipe at `d94ec9b` and `6f9a7ae`; that `PLAYONE`'s painter hides the fin behind the panel there is `[Supported Inference]`, from the geometry, not traced.
_Source: [the prop shows where our plane draws nothing](../../../work/2026-12/1691_traintnl-prop-over-plane/journal.md#2026-12-03-the-prop-shows-where-our-plane-draws-nothing-not-over-a-nearer-fragment), [the faces behind the 19 pixels](../../../work/2026-12/1702_traintnl-underside-gaps/journal.md#2026-12-03-the-faces-behind-the-19-pixels), [the missed corners](../../../work/2026-12/1702_traintnl-underside-gaps/journal.md#2026-12-03-an-actors-corner-whose-slide-misses-its-plane-on-its-pixel), [face 94 is the tail fin](../../../work/2026-12/1711_traintnl-sliver-face/journal.md#2026-12-03-face-94-is-the-tail-fin-behind-the-underside-painted-over-it-by-the-decal-pass)._

**The lean was the register floors our walk did not take.**
Since [#1587](https://github.com/neilsh/stunt-reel/issues/1587) (#1598) each shape vertex is drawn moved by the floors `PLAYONE`'s integer registers are expected to lose ([`sod-vm.md`](../../playone-exe/sod-vm.md#vector-accumulator)), but the walk projected its corners from the unmoved points until [#1595](https://github.com/neilsh/stunt-reel/issues/1595), though `PLAYONE`'s column and shade passes walk one corner table (section 6 of [`terrain-shade.md`](../../playone-exe/terrain-shade.md#6-the-filler-writes-an-index-ramp)).
On the six paired frames, traced again, without the walk's floors 63 of 452 corners sit off `PLAYONE`'s (rows 22 below and 8 above, columns 27 right and 6 left); with them 45 do, rows 4 below and 18 above, columns 13 right and 10 left, and the ramp-phase pixels fall from 691 to 548 and the shade-choice ones from 342 to 276.
As the floors only move a corner a row up or a column left and every offset is one, they put 32 of the 63 on `PLAYONE`'s (18 rows, 14 columns) and 14 that agreed off it (10 rows above, 4 columns left), and take the below-and-right lean; the columns left no longer lean, but the rows now lean up, 18 to 4; that the expected quarter unit per `INTV` overshoots some corners' own registers' floors is `[Hypothesis]`: no register was traced per corner.
`[Bounded Observation]`: six frames on three films, Patch #3 under DOSBox-X 2026.10.01, lavapipe.
_Source: [the floored walk corners](../../../work/2026-12/1595_walk-corner-floors/journal.md#2026-12-02-with-the-floored-walk-corners-off-playones-fall-from-63-to-45)._

## 2. The edge walk and the vertex fraction

Since [#1465](https://github.com/neilsh/stunt-reel/issues/1465) the renderer fills each Gouraud polygon of a per-frame shape (an aircraft) by `PLAYONE`'s own rule: each vertex's 8.8 shade, stepped down the polygon's left and right edges and across each span as `0xCA5D` and `0x75DB` do ([`terrain-shade.md` § 6](../../playone-exe/terrain-shade.md#6-the-filler-writes-an-index-ramp), [ADR 0062](../../../docs/adr/0062-per-frame-gouraud-polygons-are-filled-by-playones-edge-walk.md)).
Scenery and the ground keep the triangle fan with whole vertex levels.
An actor of our own shape is not walked ([`truncated-vertices.md` § 3](../drawing/truncated-vertices.md#3-decal-ties-on-world-props)).

On the ten frames the walk cut the actor mismatches by 41% (to 6,164 of 10,461), fewer on nine frames and 35 more on INTRO 1002; the 8.8 fraction alone, floored over the fan, cut them by 2.8%, and the walk on polygons of four or more corners with the floored fraction on triangles left 6,445, so the walk moves triangles' pixels too.
Over the seven reference films it moved mean SSIM from 0.9298 to 0.9306 on lavapipe, `balloon` most (+0.0037), with no film and no frame down past the adoption rule's bars; the gain is near the noise floor of ±0.002.
_Source: [the walk on ten frames and seven films](../../../work/2026-12/distill-aircraft-shading/journal.md#2026-12-01-the-edge-walk-on-ten-frames-and-seven-films)._

The walk does not change the vertex levels themselves; section 1 gives what the remaining mismatches are.

## Ruled out

* **An alternating dither** in the captured aircraft: at most 3.9% isolated pixels inside a face, median plane-fit RMS 0.34 to 0.38 index ([journal](../../../work/2026-12/1434_aircraft-shading/journal.md#2026-12-01-no-dither-pattern-in-the-captured-aircraft)).
* **The dropped vertex fraction as the main cause**: flooring the 8.8 value removes 2.9% of the mismatches ([journal](../../../work/2026-12/1434_aircraft-shading/journal.md#2026-12-01-the-mismatches-and-the-vertex-fraction-floored)).
* **The edge walk as the main cause of the remaining mismatches**: with the walk drawn, 6,164 of the 10,461 still differ (section 2).
* **A shade slot written by two `SHADES` lists**, whose order would then decide a vertex's level: no stock aircraft (`0x7F00..0x7FFF`, 55 shapes, 27 with two to six lists) writes one slot twice ([journal](../../../work/2026-12/1498_vertex-level-offsets/journal.md#2026-12-01-no-stock-aircraft-reuses-a-shade-slot)).
* **The stored-matrix branch of `0x1CFB`** lighting an aircraft: it also drops the object's own rotation, which the aircraft's drawn shapes show they keep ([`terrain-shade.md`](../../playone-exe/terrain-shade.md) open question 2).
* **The light or the shade words behind BOMB ordinal 13's darker corners**: traced live, `PLAYONE` hands the filler our corner levels to within 1/256 of a step at ticks 1588, 1911 and 2852 ([journal](../../../work/2026-12/1518_bomb-actor-light-trace/journal.md#2026-12-01-playone-hands-face-13-the-levels-we-do)).
* **The fill rule or the frame pairing behind BOMB ordinal 13's darker corners at 1904**: the walk fed `PLAYONE`'s traced corners and levels gives captures 1904 and 2850 on every pixel both draw as the face; at 1585, whose drawing frame is not traced, pairing is not excluded (50 of 56 from traced 1588) ([journal](../../../work/2026-12/1530_face-13-fill-replay/journal.md#2026-12-01-playones-traced-inputs-through-the-walk-give-the-capture)).
* **One wrong light per frame as the sole cause** on BOMB's actor (`0x7F0E`, lit by `(98, 32766, -21)` at 958, 1277 and 1904): the best-fitting light change lowers the vertex levels' RMS difference only from 3.22 to 2.75 at 1277 and 1.20 to 1.01 at 1904 ([journal](../../../work/2026-12/1434_aircraft-shading/journal.md#2026-12-01-one-light-error-per-frame-does-not-fit-the-vertex-levels)).
  A light error mixed with another cause is not excluded.

* **In-shape draw order as the cause of the other-group pixels**: at the 594 crease pixels the capture shows the later-listed face 61% of the time, and drawing actors in list order raises the class from 1,894 to 2,079; `SORT` in facing order is untested but could act only on the creases ([journal](../../../work/2026-12/1499_edge-coverage/journal.md#2026-12-01-draw-order-inside-the-shape-is-not-the-cause)).
* **The actor's placement, its attitude, the eye, the projection or the 16-bit registers as the cause of BOMB's hero's row bias**: each moves a hull register's row by less than 0.1 either way, against the 12-bit camera angles' 0.07 to 0.35 (section 1).
* **Our walked faces' corners as the cause of the over pixels**: on six paired frames `PLAYONE` covers 2 of the 478 with a Gouraud polygon and our corners through the walk leave 414 uncovered too ([journal](../../../work/2026-12/distill-aircraft-shading/journal.md#2026-12-02-six-paired-frames-before-the-floored-walk-corners)).
* **A later stop tick or another arm tick pairing BOMB 1585 or INTRO 1002**: over eleven runs each the nearest traced frame agrees on 89.0% and 76.8% (section 1).
* **`PLAYONE`'s flat faces as the cause of the over pixels**: on seven paired frames no flat table or Gouraud polygon of an actor covers 298 of the 299 (section 1).
* **A facing gate, a clip flag or the span test on `TRAINTNL` 1189's face 94 as the cause of column 160**: the fin lies behind face 42 along those rays and its replayed gate passes it as the eye's side says ([journal](../../../work/2026-12/1711_traintnl-sliver-face/journal.md#2026-12-03-face-94-is-the-tail-fin-behind-the-underside-painted-over-it-by-the-decal-pass)).
* **A whole-actor offset**: shifting our render a pixel in any direction leaves 8 of the 10 frames best unshifted ([journal](../../../work/2026-12/1499_edge-coverage/journal.md#2026-12-01-draw-order-inside-the-shape-is-not-the-cause)).
* **The span rules tested as the cause of the silhouette pixels**: on ten frames, truncation, floor or rounding of the corners, inclusive or exclusive right ends and bottom rows, and either left walk fix at most 59% of the 2,305 and break more than they fix, apart from the rule as read, which fixes 23% ([journal](../../../work/2026-12/distill-aircraft-shading/journal.md#2026-12-01-no-span-rule-tested-on-our-corners-explains-the-silhouette-pixels)).

## Open questions

1. Whether the 2 corners the walk refit passes as level differences, by 1.64 and 1.24 levels, are real ones (section 1).
2. Whether the 45 corners still a row or column off `PLAYONE`'s on the six paired frames since the walk takes the floors (section 1), their rows now leaning up 18 to 4, are each corner's own register floors against the expected ones, or the eye's, position's and vertex's hundredths, as on BOMB ordinal 13 (section 1).
3. Why our faces cover the over pixels the span clip leaves (on seven frames before it, section 1: 50 outline quads and 6 fills of faces not walked, and 15 outline and 2 fill pixels of walked faces inside their span), and what draws the 62 under pixels no actor primitive of `PLAYONE`'s covers (57 at LOCATION 1233); how many of the 547 crease pixels both faces' spans cover is not measured.
4. Which 8.8 levels differ under one step on the 249 ramp-phase and 127 shade-choice pixels `PLAYONE`'s levels and ramp base fix on our corners through the ported walk.
5. The corners of BOMB 1585 and INTRO 1002, where no traced frame agrees on 90% and #1552's plan never drew 1584, 1586 or 1001 to 1003, perhaps with fewer breakpoint hits a frame (section 1); LOCATION 134 pairs only at 94.1% with the flat faces traced.
