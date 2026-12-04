# Journal: distilling `aircraft-shading.md`

The superseded figures and narrative of [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) as of commit `4f97e09`, moved here verbatim when the note was distilled.
Only relative link paths changed; a section number in the moved text names the note as it stood at `4f97e09`.

## 2026-12-01: the edge walk on ten frames and seven films

From section 2:

On the ten frames the walk leaves 6,164 of 10,461 actor mismatches (41% fewer), fewer on nine frames and 35 more on INTRO 1002.
The 8.8 fraction alone, floored over the fan, leaves 10,167 (2.8% fewer), close to #1434's `DBG_SHADE_FRAC`; the walk on polygons of four or more corners, with the floored fraction on triangles, leaves 6,445.
_Source: [actor pixels by variant](../1465_gouraud-edge-walk/journal.md#2026-12-01-actor-pixels-on-1434s-ten-frames-by-variant)._

Over the seven reference films the walk moved mean SSIM from 0.9298 to 0.9306 on lavapipe, `balloon` most (+0.0037), with no film and no frame down past the adoption rule's bars; the gain is near the noise floor of ±0.002, and `balloon`'s, on 40 frames outside every target, is not attributed to particular pixels.
_Source: [the sweep](../1465_gouraud-edge-walk/journal.md#2026-12-01-sweep-evidence-track)._

**Lives in** [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 2.

## 2026-12-01: no span rule tested on our corners explains the silhouette pixels

From section 1:

**No span rule tested on our corners explains them.**
Drawing every polygon's coverage by `PLAYONE`'s span rule on our corner pixels (left ends by `0xCB18` or `0xCC53`, right ends by `0xCDE6`, both ends and rows inclusive, [`sod-vm-spans.md`](../../../research/playone-exe/sod-vm-spans.md#polygon-spans-include-both-ends), [`sod-vm-facing.md`](../../../research/playone-exe/sod-vm-facing.md#back-faces-the-span-test)) in place of the rasteriser and outlines fixes 531 of the 2,305 silhouette pixels and breaks 476 agreeing ones near the silhouette, gaining on 8 of 10 frames.
Flooring or rounding the corners, an exclusive right end or bottom row, or the `POLYZ` left walk on Gouraud faces each fix at most 59% and break more than they fix, so none of the eight rules tested, the one as read included, meets the plan's bar of 60% fixed, a tenth as many broken, and 8 of 10 frames.
These counts are near the silhouette; over whole frames, where it also redraws per-frame scenery, the span rule without outlines loses 373 pixels net.
The span rule with our outlines kept fixes 494, breaks 208 and gains on all ten frames, taking the class from 1,894 to 1,655.
The rules that fix most move vertex rows, as the bottom-and-top lean would ask, but they break 2,000 to 3,000 agreeing pixels; that what moves those rows is local to some corners, not one rule, is `[Hypothesis]`.
`[Bounded Observation]`: ten frames, lavapipe; the span rule's instructions are `[Established]` static readings and what they do `[Hypothesis]`, the `0xCC53` left walk read for this.
_Source: [no span rule tested on our corners explains the silhouette pixels](../1499_edge-coverage/journal.md#2026-12-01-no-span-rule-tested-on-our-corners-explains-the-silhouette-pixels), [the spans as a render](../1499_edge-coverage/journal.md#2026-12-01-playones-spans-as-a-render-flat-faces-included)._

**Lives in** [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1 and Ruled out.

## 2026-12-01: per-vertex levels fitted by the fan and refitted through the walk

From section 1:

**Flat faces agree; 74% of graded vertex levels do.**
Per-vertex levels fitted to the capture and to our walk-drawn render, from per-corner weight renders drawn by the triangle fan (single-corner renders through the walk do not add up to weights, as the walk is not linear in its corner values):
of 148 vertices on faces whose levels are one value, 145 agree within half a level; of 99 on graded triangles 65 agree, 19 differ by up to one more level and 15 by more; of 162 on graded polygons 127, 21 and 14 (119, 21 and 22 before the red-ramp fix).
Before the walk 110 of 229 Gouraud vertices were within the dropped fraction, a count by decoded kind and a 0-to-1 window, so not like for like.
The 16 graded faces with a vertex beyond 1.5 levels are small and poorly fitted: a median 32 interior pixels against 74.5 for the other graded faces, and the capture's plane fit misses them by a median 0.78 index RMS against 0.35.
_Source: [per-vertex levels after the walk](../1497_post-walk-mismatches/journal.md#2026-12-01-per-vertex-levels-fitted-after-the-walk), [single-corner renders through the walk](../1497_post-walk-mismatches/journal.md#2026-12-01-single-corner-renders-through-the-walk-are-not-weights), [the remaining outliers](../1498_vertex-level-offsets/journal.md#2026-12-01-the-remaining-outliers-sit-on-small-poorly-fitted-faces)._
Refitted through the walk itself (its corners read from the renderer, 8.8 levels fitted to the walk's output; a level difference is a corner more than one level off on a fit within 0.5 index RMS with at least 3 pixels within 2 of the corner), the 28 outlier vertices are 1 level difference (BOMB 958 ordinal 35, -1.64), 8 that agree within one level, 5 on fits missing the capture by more than 0.5 index RMS, 11 extrapolated from fewer than 3 pixels near the corner, and 3 not refitted (BOMB 1277 ordinal 8, which the walk does not draw).
Over all 54 corners of the 15 refitted faces, one more passes as a level difference, LOCATION 1233 ordinal 21 corner 0 (+1.24), not a fan-fit outlier.
Two of the fan fit's corners below their ramp's base (INTRO 1002 ordinal 172 at 10.9 against 16, BOMB ordinal 13 at 29.7 against 32 at 1585) fit at the base through the walk, the level clamp.
`[Bounded Observation]`: ten frames, four films, lavapipe.
_Source: [the refit through the walk](../1530_face-13-fill-replay/journal.md#2026-12-01-refitted-through-the-walk-one-outlier-vertex-passes-as-a-level-difference)._

**Lives in** [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1, "Flat faces agree".

## 2026-12-01: BOMB face 13's darker corners are our screen corners

From section 1, before #1532 traced the row to the camera's 12-bit angles and the other terms:

BOMB ordinal 13 at 1585 and 1904, two corners fitting -2.3 to -3.8 levels darker in the capture and none at 2850, is **our screen corners**, not its levels.
Traced live on Patch #3, `PLAYONE` hands its filler our corner levels to within 1/256 of a step (`32 + 9/256`, `54 + 26/256`, `53 + 218/256` and `32` at 1588 to 1610 and 1911, against our `32 + 9/256`, `54 + 27/256`, `53 + 219/256` and `32`), from a light 0 to 2 units off ours per component and shade words within 2 of ours (512 to a step).
Its screen corners, lined up with ours by their columns (which all agree), sit a row higher than ours on corners 1 and 2 (the top edge, levels 54 and 53) at 1911, on corners 2 and 3 (the right side) at 1588 to 1595 and corner 2 at 1599 to 1610, and on none at 2852 to 2885; no corner of ours is higher.
The walk replayed from `PLAYONE`'s traced corners and levels gives the capture on 84 of the 92 pixels it covers at 1904 (the other 8, its top row, show another colour group in the capture), 64 of 80 at 1585 (5 in another group, 11 one index off, 5 of those on the face's boundary; the frame that drew that capture is not traced) and, at 2850 where the corners agree, 95 of 101 (the rest on the top row); on the pixels our render draws as the face it matches 13, 7 and 72.
So our render runs the same ramp from corners a row lower, each row up to three indices brighter than the capture's at 1904, and some of this face's corners round to a row lower in our view than in `PLAYONE`'s (the hero's whole-actor shift is [`hero-aircraft-placement.md`](../../../research/parity/aircraft/hero-aircraft-placement.md) open question 1).
`[Bounded Observation]`: one film, one face, Patch #3 under DOSBox-X 2026.10.01.
_Source: [PLAYONE hands face 13 the levels we do](../1518_bomb-actor-light-trace/journal.md#2026-12-01-playone-hands-face-13-the-levels-we-do), [our corners a row below](../1530_face-13-fill-replay/journal.md#2026-12-01-our-face-13-corners-sit-up-to-a-row-below-playones), [the traced inputs through the walk give the capture](../1530_face-13-fill-replay/journal.md#2026-12-01-playones-traced-inputs-through-the-walk-give-the-capture)._

**Lives in** [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1, "The hero sat low" and Ruled out.

## 2026-12-02: the actor mismatches by class, through the walk, the red-ramp fix and the 12-bit camera

From section 1:

Since the edge walk (section 2), the red-ramp fix (below) and the 12-bit camera (below), 3,665 of 30,107 actor pixels in the ten frames differ from the capture, against 5,711 of 29,824 before the camera.
Attributed to faces through a render that draws each polygon's ordinal:

| Class | Pixels | Off by one index | Before the camera | At a face edge, before the camera | After the walk, before the fix | Before the walk |
|---|---|---|---|---|---|---|
| The face's median `capture - ours` is 0 and pixels differ (ramp phase) | 1,573 | 1,094 | 2,579 | 1,335 | 2,477 | 3,562 |
| The capture shows another colour group (another face, material or the background) | 1,488 | not measured | 1,894 | 1,782 | 1,894 | 1,893 |
| The face's median `capture - ours` is not 0 (shade-index choice) | 604 | not measured | 1,238 | 742 | 1,793 | 5,008 |

Ramp phase leads, mostly by one index; the walk took most of the face shifts and the fix most of INTRO 1002's, neither touched the other-group pixels, and before the camera 67% of what was left sat at a face edge.
The mix differs by film: before the camera BOMB's six frames were 1,461 ramp phase of 3,090, LOCATION's two mostly ramp phase and other group (809 and 610 of 1,488); the camera took BOMB to 1,593 and LOCATION to 974, and left LAND (365 to 344) and INTRO (768 to 754) nearly as they were.
_Source: [the 12-bit camera](../1552_aircraft-face-corners/journal.md#2026-12-02-the-12-bit-camera-takes-36-of-the-actor-mismatches); [after the fix](../1498_vertex-level-offsets/journal.md#2026-12-01-actor-mismatches-and-vertex-levels-without-the-adjustment); [after the walk](../1497_post-walk-mismatches/journal.md#2026-12-01-the-remaining-mismatches-by-class); before the walk, [#1434's split](../1434_aircraft-shading/journal.md#2026-12-01-mismatches-by-face-against-the-faces-own-offset)._

On the ten frames the 12-bit camera took 2,046 of the 5,711 actor mismatches (36%): 1,006 ramp phase, 634 shade choice and 406 other group, nearly all on BOMB and LOCATION, with BOMB 2850 alone rising, 281 to 288.
_Source: [the 12-bit camera](../1552_aircraft-face-corners/journal.md#2026-12-02-the-12-bit-camera-takes-36-of-the-actor-mismatches)._

**Lives in** [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1, "What is left".

## 2026-12-02: where the other-group pixels sat before the camera

From section 1, before the flat faces were traced and the span clip landed:

**The other-group pixels are mostly the silhouette.**
Before the 12-bit camera, of the 1,894, 1,069 are actor pixels where the capture shows the background ("over"), 594 lie where another face of the same actor has the capture's colour group (crease), 23 where another actor has it, and 208 neither.
1,236 more are the converse, background pixels beside the actor where the capture shows the adjacent face's group ("under").
Of the over pixels 840 (79%) are covered only by our outline quads, against 46% of the silhouette pixels that agree.
Over pixels sit at a face's bottom side 711 times to 298 at its top, under pixels at its top 930 to 258 at its bottom, and half of the 2,305 are on flat faces.
At the creases the capture takes the face below at BOMB (71% of the weight) and the face to the right at INTRO (61%).
The camera took over to 733, under to 676 and creases to 547.
_Source: [the 12-bit camera](../1552_aircraft-face-corners/journal.md#2026-12-02-the-12-bit-camera-takes-36-of-the-actor-mismatches), [the class split again](../1499_edge-coverage/journal.md#2026-12-01-the-class-split-again-with-every-crease-neighbour-counted), [where the silhouette pixels sit](../1499_edge-coverage/journal.md#2026-12-01-where-the-silhouette-pixels-sit)._

**Lives in** [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1, "The silhouette".

## 2026-12-02: six paired frames before the floored walk corners

From section 1, before #1595 traced the corners again with the floors:

**On six paired frames, corners a row or column off were most of the ramp phase, not the silhouette.**
Every Gouraud polygon's corners (each one the corner copier `0xC9D4` passes unclipped; a clipped one is skipped or drawn flat, and flat polygons are not traced) and 8.8 levels, traced as `GVPOLY` and `GVPOLY16` hand them to the span builder, replayed in draw order through the walk give the capture on 92.5% to 99.0% of the pixels they cover on six frames (BOMB 958, 1904, 2850 and 3158, LOCATION 134, LAND 12), each traced frame paired with the capture by that share and the six kept by a floor of 90%; the other four agree on at most 89.7% there and are left out of the figures below.
Our faces match a traced polygon with the same corner count and every corner within 4 pixels.
On the six, 124 of our 125 walked faces match a traced polygon, and of their 460 corners 394 agree, 33 sit a row off (25 below `PLAYONE`'s, 8 above) and 33 a column off (27 right), each by one; before the camera 89 of 466 sat a row below and none above, and 57 a column right and none left.
Of the 700 ramp-phase pixels there, the traced replay gives the capture on 678 and the same replay with our corners on 249, so the corners explain 429 (61%) and `PLAYONE`'s levels and ramp base on our corners, through the ported walk, most of the rest; of the 348 shade-choice pixels the corners explain 176.
The silhouette is not walked-face corners: `PLAYONE` covers 2 of the 478 over pixels with a Gouraud polygon and our corners through the walk leave 414 uncovered as well, so they come from our outline quads, our rasteriser's coverage past the walk's span (288 lie on a matched walked face) or our flat faces (traced since: `PLAYONE` covers 1 of 299 over pixels on seven frames, below); the corners explain 62 of them and 27 of the 265 under pixels.
`[Bounded Observation]`: six frames on three films, Patch #3 under DOSBox-X 2026.10.01, lavapipe.
_Source: [PLAYONE's traced corners and levels give the capture](../1552_aircraft-face-corners/journal.md#2026-12-02-playones-traced-corners-and-levels-give-the-capture-our-corners-are-most-of-the-ramp-phase)._

**Lives in** [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1, "Corners a row or column off".

## 2026-12-02: BOMB 1277 and LOCATION 1233 pair, BOMB 1585 and INTRO 1002 do not

From section 1:

**Of the four left out, BOMB 1277 and LOCATION 1233 pair; BOMB 1585 and INTRO 1002 do not.**
Traced again at other arm ticks and past each capture, a frame agrees with the capture on 91.6% of its pixels at BOMB 1277 (in three of six runs: #1552's runs, armed at 1227, kept 1277 but not 1278) and on 98.9% at LOCATION 1233 (in one of the four runs that drew it, of five stopped fifteen ticks past it: #1552's stop tick, and a trace's last frame never being a candidate, cut that frame off).
At BOMB 1277 all 15 of our walked faces match a traced polygon, 48 of their 56 corners agree and 7 sit a column right of `PLAYONE`'s and 1 a row above; the corners explain 166 of the 289 ramp-phase pixels (57%), and the frame has no shade-choice pixels.
At LOCATION 1233 all 21 match, 66 of 70 corners agree, 2 sit a row below and 2 a column right; the corners explain 17 of the 145 ramp-phase pixels and none of the 67 shade-choice ones, of which `PLAYONE`'s levels on our corners give 63, so there the 8.8 levels are most of both.
On both, as on the six, `PLAYONE` covers none of the over pixels with a Gouraud polygon (43 and 82), and 12 and 71 of them lie off our walked faces, on our flat faces or outline quads; with flat faces traced, no actor primitive of `PLAYONE`'s covers any of either frame's (below).
BOMB 1585 and INTRO 1002 stay unpaired over eleven runs each: under the plan's breakpoints `PLAYONE` drew frames 2 to 4 ticks apart there, on one of two tick sets around BOMB 1585 and one around INTRO 1002 whatever the arm tick, never 1584 or 1586 nor 1001 to 1003, and the nearest agree on 89.0% and 76.8%.
`[Bounded Observation]`: two more paired frames, BOMB and LOCATION, Patch #3 under DOSBox-X 2026.10.01, lavapipe at `e50cefb`.
_Source: [BOMB 1277 and LOCATION 1233 pair](../1594_retrace-four-aircraft-frames/journal.md#2026-12-02-bomb-1277-and-location-1233-pair-bomb-1585-and-intro-1002-do-not-at-any-arm-tick-tried)._

**Lives in** [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1, "Of the four left out".

## 2026-12-03: the Ruled out lines in full

From the note's Ruled out section, the lines the distillation shortened:

* **The light or the shade words behind BOMB ordinal 13's darker corners**: traced live, the corner levels `PLAYONE` hands the filler are ours to within 1/256 of a step at 1588, 1911 and 2852, from a light 0 to 2 units off ours per component and shade words within 2 of ours (512 to a step) ([journal](../1518_bomb-actor-light-trace/journal.md#2026-12-01-playone-hands-face-13-the-levels-we-do)).
* **The fill rule or the frame pairing behind BOMB ordinal 13's darker corners at 1904**: the walk, fed the screen corners and levels `PLAYONE` traced at 1911 and 2852, gives captures 1904 and 2850 on every pixel both draw as the face; at 1585, whose drawing frame is not traced, pairing is not excluded (50 of 56 from traced 1588) ([journal](../1530_face-13-fill-replay/journal.md#2026-12-01-playones-traced-inputs-through-the-walk-give-the-capture)).
* **In-shape draw order as the cause of the other-group pixels**: at the 594 crease pixels the capture shows the later-listed face 61% of the time, and drawing actors in list order raises the class from 1,894 to 2,079; `SORT` in facing order is untested but could act only on the creases ([journal](../1499_edge-coverage/journal.md#2026-12-01-draw-order-inside-the-shape-is-not-the-cause)).
* **The actor's placement, its attitude, the eye, the projection or the 16-bit registers as the cause of BOMB's hero's row bias**: each moves a hull register's row by less than 0.1 either way (the position by a mean -0.02), against the 12-bit camera angles' 0.07 to 0.35, though they still decide which row face 13's corners land on, which sit within 0.02 of a boundary ([journal](../1532_bomb-hero-projection/journal.md#2026-12-02-our-bomb-hero-sits-low-by-the-cameras-12-bit-angle-lookup)).
* **Our walked faces' corners as the cause of the over pixels**: on six paired frames `PLAYONE` covers 2 of the 478 with a Gouraud polygon, our corners through the walk leave 414 uncovered too, and corners a row or column off explain 62 ([journal](../1552_aircraft-face-corners/journal.md#2026-12-02-playones-traced-corners-and-levels-give-the-capture-our-corners-are-most-of-the-ramp-phase)).
* **A later stop tick or another arm tick pairing BOMB 1585 or INTRO 1002**: over eleven runs each the nearest traced frame agrees on 89.0% and 76.8%, `PLAYONE` drawing under the plan's breakpoints on one of two tick sets around BOMB 1585 and one around INTRO 1002 ([journal](../1594_retrace-four-aircraft-frames/journal.md#2026-12-02-bomb-1277-and-location-1233-pair-bomb-1585-and-intro-1002-do-not-at-any-arm-tick-tried)).
* **`PLAYONE`'s flat faces as the cause of the over pixels**: on seven paired frames no flat table or Gouraud polygon of an actor covers 298 of the 299, flat and Gouraud primitives together giving the capture on 97.7% to 100% of the pixels they paint ([journal](../1628_flat-face-trace/journal.md#2026-12-02-playones-actors-cover-1-of-299-over-pixels-their-flat-and-gouraud-paint-gives-every-under-pixel-it-covers)).
* **A facing gate, a clip flag or the span test on `TRAINTNL` 1189's face 94 as the cause of column 160**: the fin lies behind face 42 along those rays, its replayed gate passes it as the eye's side says, and drawing face 42 as base geometry alone puts face 42 there, as the capture shows (section 1; [journal](../1711_traintnl-sliver-face/journal.md#2026-12-03-face-94-is-the-tail-fin-behind-the-underside-painted-over-it-by-the-decal-pass)).
* **The span rules tested as the cause of the silhouette pixels**: on ten frames, truncation, floor or rounding of the corners, inclusive or exclusive right ends and bottom rows, and either left walk fix at most 59% of the 2,305 and break more than they fix, apart from the rule as read, which fixes 23% ([journal](../1499_edge-coverage/journal.md#2026-12-01-no-span-rule-tested-on-our-corners-explains-the-silhouette-pixels)).

**Lives in** [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) Ruled out.
