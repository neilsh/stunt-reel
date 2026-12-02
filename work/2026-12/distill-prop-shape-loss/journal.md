# Journal

## 2026-12-02: the held camera, as § 2.1 held it

§ 2.1, *The camera held through far-moving slices (fixed)*, measured on the trees each paragraph names:

Between `location` ticks 6713 and 7150 our render changed on a 10-tick cadence, plus the short-slice steps at 6772, 6892, 6893, 7012 and 7013, and, on the frames that straddle a step, the capture already showed the next one, 1 to 3 ticks before we did.
The canyon run's view slot moves about 59 m in each 10-tick slice and 104.88 m in the 18-tick slice `7012..7030`, so our player flagged a cut whenever the eye moved more than 50 m between slices and held the old pose for the whole slice; `PLAYONE` interpolates a slot across a slice whatever the distance ([`timeline-and-ticks.md` § 3.2](../../../research/formats/concepts/timeline-and-ticks.md#32-director-cut-suppression)).
The same hold froze the camera on `location` 2201 to 2212, where the crater 1150's near rim differed in outline.
Interpolating those slices raised the 64 scored frames from 6700 to 7400 from 0.8312 to 0.9421 (GPU, `bc166452`) and 2212 from 0.6201 to 0.8698; pairing each page by `slot_clock - slot_ticks + 1` ([#1163](https://github.com/neilsh/stunt-reel/issues/1163)) then removed the strip of canyon rock 1145 left at 7019 (SSIM 0.9588 on canonical lavapipe at `4488532d`; § 2.3).
`[Bounded Observation]`: one render of each variant; the old cut code is gone, so the held pose itself is not observed.

_Source: [the LOCATION canyon run steps late](../../2026-11/989_props-loss-shapes/journal.md#2026-11-23-the-location-canyon-run-steps-late), [PLAYONE interpolates a slot across any distance](../../2026-11/1031_bomb-world-offset/journal.md#2026-11-24-playone-interpolates-a-slot-across-any-distance), [canyon rock 1145 at location 7019 was the held camera plus one-tick pairing](../../2026-11/1030_close-shape-order/journal.md#2026-11-28-canyon-rock-1145-at-location-7019-was-the-held-camera-plus-one-tick-pairing)._

**Lives in** [`prop-shape-loss.md`](../../../research/parity/prop-shape-loss.md) § 2.1.

## 2026-12-02: the opening shot and moving-camera offset, as § 2.2 held it

§ 2.2, *The frame is off on the opening shot and while the camera moves*, measured on the trees each paragraph names:

The `bomb` buildings and lots 1648, 1650, 1737 and 1654 are drawn in the capture's colours (0.89 to 0.95 of their pixels match in place at the ticks examined), so their loss sits at their edges; the road 1754 matches 0.81 at 2961, where the frame is furthest off.
Searched on every scored `bomb` frame, the offset follows no camera input as a per-shot rule ([`framing-and-actors.md` § 4](../../../research/parity/framing-and-actors.md#4-background-misregistration-is-neither-one-time-offset-nor-one-page-shift)).
On the static opening shots (ticks 12 to 420, where the fire station 1650 and church 1648 lose 0.040 to 0.043 a frame) the props sit a row low below the projection centre and level or a row high above it, as truncating toward the centre would place them (the rule is drawn since [#1064](https://github.com/neilsh/stunt-reel/issues/1064) and was not remeasured here), and the sky's band edges sit a row low.
The frames 2 to 4 px off (2961, 3191, 3268) are frames where the camera turns or moves fast, and a render tick or two either way matches them about as well as a page shift does ([#1033](https://github.com/neilsh/stunt-reel/issues/1033)).

_Source: [what the canyon and BOMB frames show](../../2026-11/989_props-loss-shapes/journal.md#2026-11-23-what-the-canyon-and-bomb-frames-show), [the offset per shot, against the camera](../../2026-11/1031_bomb-world-offset/journal.md#2026-11-24-the-offset-per-shot-against-the-camera)._

**Lives in** [`prop-shape-loss.md`](../../../research/parity/prop-shape-loss.md) § 2.2.

## 2026-12-02: in-shape cover order and the canyon rock, as § 2.3 held it

§ 2.3, *In-shape cover order, canyon camera pairing, and crossed-quad triangulation*, measured on the trees each paragraph names:

`PLAYONE` paints a shape's polygons in display-list order ([`render-model.md`](../../../research/parity/render-model.md) § 2), its `SORTON` branches in the order their facing flag picks ([`sod-vm-execution.md`](../../../research/playone-exe/sod-vm-execution.md) § 8.6).
A CPU painter in that order, checked against a CPU z-buffer that reproduces our render, splits the two cases:

* **The `bomb` autumn trees 542 and 545** lose to list order: each later `SPHERE` covers the earlier ones and the trunk whatever its depth.
  Inside the trees' pixels at ticks 2080 and 2300, the painter carries the capture's index on 0.85 to 0.91 of them against 0.59 to 0.69 for our render, while the z-buffer of the same discs stays within 0.022 of ours ([sheet](../../2026-11/1030_close-shape-order/images/bomb-2300-545-inshape.png)).
  `[Bounded Observation]`: two trees at two ticks of one film.
  The renderer draws them so since [#1066](https://github.com/neilsh/stunt-reel/issues/1066) ([ADR 0056](../../../docs/adr/0056-sphere-shapes-are-drawn-in-list-order.md)): a shape whose display-list places are at least a tenth spheres draws each polygon at the depth of its bounding sphere's point nearest the eye, one depth step further per place, so later primitives cover earlier ones and the shape still depth-tests against others.
  On lavapipe that raises `bomb` by 0.0027 SSIM and all 21 scored frames of the tick ranges around 2080 and 2300, with no film falling by 0.002 and no frame by 0.005.
  Three forms that lost frames elsewhere were ruled out: the placement's foot as the depth (the ground covers the near half of `location`'s forest canopies), a fixed 15 m pull toward the eye (far shapes cover nearer ones), and ranking every shape with a sphere (`location`'s bridge deck slab `MODEL_023D`, one sphere among 92 places, covers the deck's road markings).
  Our VM still runs a `SORTON`'s inline branch first; the aircraft in `intro` 2718, ranked in a prototype, drew its propeller over its fuselage that way, and branches in facing order fixed that frame but, as prototyped, lowered every film (`land` by 0.0028).
* **The canyon rock 1145** does not: at `location` 7019 the painter, `SORTON` swaps included, shows another polygon than the z-buffer on 20 of the rock's 49,095 pixels ([sheet](../../2026-11/1030_close-shape-order/images/location-7019-inshape.png)).
  The camera accounts for it ([progression sheet](../../2026-11/1030_close-shape-order/images/location-7019-camera-progression.png), RTX 4070 GPU at `e86905ac`): stepping from a `render_tick = 7013` stand-in for the held slice start (the held pose itself is not observed) to `render_tick = 7019` raised 1145's index agreement from 0.3644 to 0.8524, and pairing tag 7019 to `render_tick = 7020` (#1163) to 0.9876, its 587 differing pixels each at most 1 px from an index edge; on that one frame, `SORTON` branch order, clipping and LOD are not needed to explain 1145.
  Across the 69 captured frames in `6700..7450` shape 1145's worst mismatch is 717 of 50,109 pixels, and each of the 21 `#989` shape-1145 frames scores 0.9330..0.9741 SSIM on canonical lavapipe (`4488532d`).
  `[Established]`, static: in `SCENERY.scn`, 1145 sits at `SP_LEAF` `(4864, 0, -5376)` under four `SP_1NODE` ancestors, and `MODEL_0479` carries no cut-out or `BZLT`.
  `[Bounded Observation]`: at `render_tick = 7020` each ancestor's halved view-axis depth sits far below its threshold, so each gate keeps the near branch ([`lod.md` § 1.1 and § 2.2](../../../research/playone-exe/lod.md#11-it-is-the-sp_1node-handler-and-obj-is-a-far-stand-in)).
* **Canyon rock 1167 at `location` 7097**: in our render, crossed non-planar quad `0x0204` draws a wedge over the canyon floor and wall (`[Bounded Observation]`); the attribution, static census, clipper hypothesis, Round 1 fan sweep and the owner's decision of 2026-11-28 (the crossed quad stays on the world path's vertex-0 fan) are in [`crossed-quad-0204.md`](../../../research/parity/crossed-quad-0204.md) ([#1278](https://github.com/neilsh/stunt-reel/issues/1278)).

_Source: [list order explains the BOMB trees, not the canyon rock](../../2026-11/1030_close-shape-order/journal.md#2026-11-24-list-order-explains-the-bomb-trees-not-the-canyon-rock), [the list-order prototype's sweep](../../2026-11/1066_sphere-list-order/journal.md#2026-11-26-a-shapes-primitives-at-their-placements-depth-one-rank-step-apart-in-list-order), [the causes of its falls](../../2026-11/1066_sphere-list-order/journal.md#2026-11-26-the-location-falls-are-ground-covering-flattened-canopies-intro-2718-is-the-aircrafts-sort-order), [near-side depth and facing order](../../2026-11/1066_sphere-list-order/journal.md#2026-11-27-near-side-depth-clears-locations-forest-sort-in-facing-order-fixes-the-propeller-but-costs-every-film), [the sphere share and the adopted form](../../2026-11/1066_sphere-list-order/journal.md#2026-11-27-ranking-only-shapes-mostly-of-spheres-clears-every-frame-adopted), [canyon rock 1145 at location 7019 was the held camera plus one-tick pairing](../../2026-11/1030_close-shape-order/journal.md#2026-11-28-canyon-rock-1145-at-location-7019-was-the-held-camera-plus-one-tick-pairing)._

**Lives in** [`prop-shape-loss.md`](../../../research/parity/prop-shape-loss.md) § 2.3.

## 2026-12-02: the far town's houses, as § 2.4 held it

§ 2.4, *The far town drew no houses (fixed)*, measured on the trees each paragraph names:

At `bomb` ticks 1585 and 1904 the capture draws the distant town's houses; ours drew lots, roads and trees there ([sheet](../../2026-11/989_props-loss-shapes/images/bomb-1904-lod.png)).
At 1904 the gate ([`lod.md`](../../../research/playone-exe/lod.md)) draws the stand-ins of the town's city blocks, `SP_1NODE`s of `splitdist` 100 between 222 and 468 m of view depth.
Those stand-ins (`0x0669`, `0x066B`, `0x066E` among them) hold the block's houses as `OP_BLOCK`s beside its trees, and `vm.rs` read each `BLOCK` and drew nothing, so the stand-ins drew trees alone.
`vm.rs` drew a `BLOCK` as a cube from #1032, and the town then showed red and white houses where the capture does ([sheet](../../2026-11/1032_block-stand-ins/images/bomb-1904-block-cube.png)), so the gate is not shown wrong.
The renderer now draws each as `PLAYONE`'s screen square ([`sod-vm-generators.md` § 8.8](../../../research/playone-exe/sod-vm-generators.md#op_block-the-screen-square)), which raised the far-town ticks `bomb` 1574..1915 by 0.0118 SSIM over the cube ([sheet](../../2026-12/1425_block-square/images/bomb-1596-block-square.png)).

_Source: [the far town's stand-ins draw no `OP_BLOCK`](../../2026-11/1032_block-stand-ins/journal.md#2026-11-24-the-far-towns-stand-ins-draw-no-op_block), [`OP_BLOCK` drawn as a cube](../../2026-11/1032_block-stand-ins/journal.md#2026-11-24-op_block-drawn-as-a-cube), [the block square swept](../../2026-12/1425_block-square/journal.md#2026-12-01-the-block-square-swept-over-the-seven-films)._

**Lives in** [`prop-shape-loss.md`](../../../research/parity/prop-shape-loss.md) § 2.4.

## 2026-12-02: one-tick phase and the stadium's lines, as § 2.5 held it

§ 2.5, *One-tick phase and lines*, measured on the trees each paragraph names:

The railway track 1745, which the camera rides along, rises over ticks 4330 to 4470 from 0.8939 to 0.9076 one tick later; the town lots 996 over 2040 to 2140 from 0.7887 to 0.8044 one tick earlier.
Over the whole film a one-tick offset helps frames in both directions (+1 raises 49 frames by more than 0.02, -1 raises 101) while offset 0 keeps the best mean, so which pages show another tick is [#1033](https://github.com/neilsh/stunt-reel/issues/1033).
The stadium 613 is drawn in place (best shift 0, 0.89 of its pixels match at 2729, no offset better than 0).

_Source: [the LOCATION canyon run steps late](../../2026-11/989_props-loss-shapes/journal.md#2026-11-23-the-location-canyon-run-steps-late), [what the canyon and BOMB frames show](../../2026-11/989_props-loss-shapes/journal.md#2026-11-23-what-the-canyon-and-bomb-frames-show)._

`[Bounded Observation]`, one film's 27 frames on the GPU: its loss sits at its edges, not on its chalk lines alone.
Giving the capture our index on a set of 613's pixels (a capture-side oracle, [`probes.md` § 7](../../../research/parity/probes.md#7-no-rebuild-experiments-on-the-capture)) removes, of 613's loss at 2729 and of its mean over the 27 frames it loses on (ticks 2586 to 2872; the GPU's 613 loss at 2729 is the canonical lavapipe's to 0.00001):

| 613's pixels given our index | At 2729 | Mean |
|---|---|---|
| every pixel of 613 | 68% | 81% |
| lines drawn by `ZLINETO` (the chalk) and by the outline ([`sod-vm-lines-spans.md` § 8.11](../../../research/playone-exe/sod-vm-lines-spans.md#811-polygon-spans-include-both-ends)) | 17% | 20% |
| those lines and the one-pixel band beside them | 54% | 60% |
| the chalk lines and their band | 16% | 18% |
| the interior, more than a pixel from any line | 13% | 17% |

The 32% (19%) that no pixel of 613 removes is the loss of windows over 613 whose other pixels, of the shapes, ground or sky beside it, still differ.
The chalk lines are drawn a pixel off rather than missing: 958 of the 1,003 chalk pixels whose index differs have the capture's line a pixel away.
On the lines and outlines the capture's matching pixel lies mostly a pixel toward the projection centre, the direction `PLAYONE`'s projectors truncate a vertex ([`sod-vm-lines-spans.md` § 8.14](../../../research/playone-exe/sod-vm-lines-spans.md#814-projected-points-are-truncated-toward-the-centre)).
#1027's prototype of that rule (its facet-plane form) cuts 613's loss by 39% at 2729 and 29% over the 27 frames, and its index disagreement from 8.9% to 5.9%, though it raises the outline pixels' own from 17.1% to 23.2%; the rule is drawn since #1064, in a form that differs from the prototype's (the world mesh and near-horizontal shape facets slide horizontally), and the per-shape losses here were not remeasured on it ([#1064](https://github.com/neilsh/stunt-reel/issues/1064)).

_Source: [the stadium's loss split by line, outline and fill](../../2026-11/1034_stadium-outlines/journal.md#2026-11-24-the-stadiums-loss-split-by-line-outline-and-fill), [the projector truncation prototype on the stadium](../../2026-11/1034_stadium-outlines/journal.md#2026-11-24-the-projector-truncation-prototype-on-the-stadium)._

**Lives in** [`prop-shape-loss.md`](../../../research/parity/prop-shape-loss.md) § 2.5.

## 2026-12-02: the street's dashes, as § 2.6 held it

§ 2.6, *The street's dashes are drawn a pixel off*, measured on the trees each paragraph names:

`bomb` 1756, the street and the film's costliest prop shape, loses 7% of its loss on the opening shot (2.2) and 4% at 3302, the camera cut of [`attribution.md`](../../../research/parity/attribution.md) open question 7.
The other part, about 88%, falls on ticks 2036 to 2740 and 3312 to 3477, where the street is drawn in place (best whole-frame shift 0 or one column at nine ticks from 2190 to 3345) with 0.95 to 0.98 of its pixels in the capture's colour, yet it loses 0.020 to 0.066 a frame.

_Source: [the BOMB street 1756 loses in place](../../2026-11/989_props-loss-shapes/journal.md#2026-11-23-the-bomb-street-1756-loses-in-place)._

`[Bounded Observation]`, one film's 81 scored frames on those ranges, on the GPU at `4d5c01b0` (1756's film mean there, 0.0083005, rounds to #989's 0.00830 on the canonical lavapipe at `3e53f767`): the loss is the street's own lane dashes, not the shapes on it.
Windows wholly inside the street carry 68% of its loss on 2036 to 2740 and 51% on 3312 to 3477, and of those, windows where every pixel has the capture's index carry 0.0% and 0.1%, respectively.
Giving the capture our index on a set of pixels (the capture-side oracle of 2.5) removes, of 1756's summed loss on each range:

| Pixels given our index | 2036 to 2740 | 3312 to 3477 |
|---|---|---|
| every pixel of 1756 | 88% | 74% |
| its dash pixels where the capture and we swap the dash grey (index 52) and the street grey (14), 1.6% of its pixels | 74% | 48% |
| its other disagreeing pixels | 13% | 25% |
| every pixel not 1756's: the lots, trees, buildings, actors and ground beside it | 11% | 26% |

So windows straddling the street's edges charge it part of its neighbours' loss, 11% and 26% of its own: [#1035](https://github.com/neilsh/stunt-reel/issues/1035)'s hypothesis holds for that part and not for the bulk.
The dashes are outline lines: every line pixel of 1756 comes from the world's outline line list ([`sod-vm-lines-spans.md` § 8.11](../../../research/playone-exe/sod-vm-lines-spans.md#811-polygon-spans-include-both-ends)), and among its disagreeing outline pixels, the capture's dash lies mostly a row higher, toward the projection centre (7,374 against 496 below the centre), and a column to the right on both sides of the centre ([sheet](../../2026-11/1035_bomb-street-loss/images/bomb-2520-street-dashes.png)).
#1027's prototype of the truncation rule of 2.5 cuts 1756's loss by 37% on 2036 to 2740 and 22% on 3312 to 3477, about half of what the dashes own, and raises 71 of the 81 frames; the rule is drawn since #1064, in a form that differs from the prototype's (the world mesh and near-horizontal shape facets slide horizontally), and the per-shape losses here were not remeasured on it ([#1064](https://github.com/neilsh/stunt-reel/issues/1064)).
The horizontal offset, which is not toward the centre, and the rest of the dash mismatch are open with the outline pixels of [`sod-vm-lines-spans.md` § 10](../../../research/playone-exe/sod-vm-lines-spans.md#10-open-questions).

**Lives in** [`prop-shape-loss.md`](../../../research/parity/prop-shape-loss.md) § 2.6.

## 2026-12-02: the column lean on `83e580e`, as § 5 held it

§ 5, *A column lean on props and actors, left by the camera blend*, before #1573 merged:

On `main` `83e580e`, prop edges whose capture edge lies a column left outnumber those a column right 2.08, 2.38 and 1.59 to 1 on `bomb`, `ctry` and `location`, actor edges 2.04, 2.06 and 1.87.
It leans left on both sides of column 160 and whichever way the picture moves (`bomb` 2.71, 1.97 and 1.79 to 1 where content moves left, right or barely), mostly on moving frames (`bomb` 12.4% left and 5.6% right) and less on still ones (6.4% and 4.1%).
On the opening shot the fire station 1650 now differs on 1.2% of its pixels, 396 near-misses left against 96 right (3.7% and 4,428 against 48 on `f264cd5`, § 3, before #1553).
`PLAYONE`'s span walks cannot make it: along shallow edges they widen a polygon on both sides alike, along steep ones they take the nearest column ([`sod-vm-lines-spans.md` § 8.12](../../../research/playone-exe/sod-vm-lines-spans.md#812-back-faces-the-span-test)).
A temporary switch that blends angle words taken from our look direction and clears their low 4 bits balances it (1.01, 1.21, 1.01; actors 1.15, 1.12, 1.15), the same blend unmasked does not (1.73, 2.20, 1.54), and the masked form lowers `location` and `ctry`; but [#1556](https://github.com/neilsh/stunt-reel/issues/1556)'s blend of the slot's own words ([#1573](https://github.com/neilsh/stunt-reel/pull/1573)'s head `c94e6bc`), which raises SSIM to 0.9641, 0.9409 and 0.9666, leaves it (1.61, 2.69, 1.70; actors 1.94, 2.02, 2.13).
So the switch balanced the lean by turning the view about half a 12-bit step one way.
`[Bounded Observation]`: one render of each film and variant on lavapipe.

_Source: [the column bias follows the blended view angle's low bits](../../2026-12/1563_prop-edge-columns/journal.md#2026-12-02-the-column-bias-follows-the-blended-view-angles-low-bits), [`PLAYONE`'s per-word blend leaves the lean](../../2026-12/1563_prop-edge-columns/journal.md#2026-12-02-playones-per-word-blend-leaves-the-lean)._

**Lives in** [`prop-shape-loss.md`](../../../research/parity/prop-shape-loss.md) § 5.

## 2026-12-02: the Ruled out entries, as the note held them

* **Windows straddling the edges of the shapes on `bomb`'s street 1756 as most of its loss in place** (2026-11-24): giving the capture our index on every pixel but the street's removes 11% of its loss on ticks 2036 to 2740 and 26% on 3312 to 3477 ([the street's own pixels own its loss, its dashes most of it](../../2026-11/1035_bomb-street-loss/journal.md#2026-11-24-the-streets-own-pixels-own-its-loss-its-dashes-most-of-it)).
* **The stadium 613's chalk lines as most of its loss** (2026-11-24): with the pixel band beside them they own 16% of its loss at `location` 2729 and 18% of its mean ([the stadium's loss split by line, outline and fill](../../2026-11/1034_stadium-outlines/journal.md#2026-11-24-the-stadiums-loss-split-by-line-outline-and-fill)).
* **The `scale_index` distance cut as the cause of `bomb`'s missing far houses** (2026-11-23): keeping every object it drops draws the same picture at 1585 and 1904 ([the BOMB far town is the level-of-detail gate](../../2026-11/989_props-loss-shapes/journal.md#2026-11-23-the-bomb-far-town-is-the-level-of-detail-gate)).
* **The near branch of every `SP_1NODE`** (2026-11-23): it draws the far houses but lowers `bomb` by 0.0118 and `location` by 0.0178, and the 2026-11-22 baseline's two `scenery-missing` ticks too ([same entry](../../2026-11/989_props-loss-shapes/journal.md#2026-11-23-the-bomb-far-town-is-the-level-of-detail-gate)).
* **The `SP_1NODE` gate's choice as the cause of `bomb`'s missing far houses** (2026-11-24): the gate's stand-ins hold the houses as `OP_BLOCK`s, which `vm.rs` did not draw ([the far town's stand-ins draw no `OP_BLOCK`](../../2026-11/1032_block-stand-ins/journal.md#2026-11-24-the-far-towns-stand-ins-draw-no-op_block)).
* **Other depths for `bomb`'s list-ordered trees** (2026-11-26 to 27): the placement's foot (the ground covers the near half of `location`'s forest canopies), a fixed 15 m pull toward the eye (far shapes cover nearer ones), and ranking every shape with a sphere (`location`'s bridge deck slab `MODEL_023D` covers its road markings) each lost frames elsewhere ([the causes of its falls](../../2026-11/1066_sphere-list-order/journal.md#2026-11-26-the-location-falls-are-ground-covering-flattened-canopies-intro-2718-is-the-aircrafts-sort-order), [the adopted form](../../2026-11/1066_sphere-list-order/journal.md#2026-11-27-ranking-only-shapes-mostly-of-spheres-clears-every-frame-adopted)).
* **In-shape paint order for the canyon rock 1145 at `location` 7019** (2026-11-24): list order with `SORTON` swaps changes 20 of its 49,095 pixels ([list order explains the BOMB trees, not the canyon rock](../../2026-11/1030_close-shape-order/journal.md#2026-11-24-list-order-explains-the-bomb-trees-not-the-canyon-rock)).
* **Timing as the whole of the canyon run's loss** (2026-11-23): frames such as 7019 and 7317 rise by no more than 0.05 at any offset from -10 to +12 ([the LOCATION canyon run steps late](../../2026-11/989_props-loss-shapes/journal.md#2026-11-23-the-location-canyon-run-steps-late)); the held camera of 2.1 was the rest (7317 from 0.6509 to 0.9152).
* **A per-shot camera offset on `bomb`** (2026-11-24): no shot's offset follows the view slot, the eye or the lens; the opening shot's row flips sign about the projection centre, and the larger offsets are pages a tick or two off ours ([the offset per shot, against the camera](../../2026-11/1031_bomb-world-offset/journal.md#2026-11-24-the-offset-per-shot-against-the-camera)).
* **A shape-1145 rendering defect as the cause of the lower-left near face at `location` 7019** (2026-11-28): removing the held camera (`#1031`) and pairing tag 7019 to `render_tick = 7020` (`#1163`) moves the near face out of the lower-left view and leaves 587 edge-adjacent differing pixels on 1145 (0 strictly interior, 0.9876 agreement; worst 1145 mismatch in the 69-frame canyon scan is 717 of 50,109 px at tag 6975); `#1030`'s remaining candidates (`SORTON` branch order, back-face/near-plane clipping, and LOD or cut-outs) were not exercised at `7020` and are not needed to explain 1145 there ([canyon rock 1145 at location 7019 was the held camera plus one-tick pairing](../../2026-11/1030_close-shape-order/journal.md#2026-11-28-canyon-rock-1145-at-location-7019-was-the-held-camera-plus-one-tick-pairing)).
* **A whole-frame shift or one sub-tick phase as the loss of `bomb`'s chase frames 2927 to 3059** (2026-12-02): on our unmodified render no shift in -3..3 px adds more than 0.023 of matching pixels, and the best phase differs between frames (+0.15 tick or beyond to -0.05) ([BOMB's chase frames lose a sub-pixel registration](../../2026-12/1550_prop-loss-rerank/journal.md#2026-12-02-bombs-chase-frames-lose-a-sub-pixel-registration)).
* **The span walks, the projectors' column formula or a timing phase as the cause of the column lean** (2026-12-02): the walks are symmetric about an edge, truncation toward column 160 mirrors about it while the lean is left on both sides, and the lean holds whichever way the picture moves ([the column bias follows the blended view angle's low bits](../../2026-12/1563_prop-edge-columns/journal.md#2026-12-02-the-column-bias-follows-the-blended-view-angles-low-bits)).
* **The look-at lerp between keyframes as the column lean** (2026-12-02): #1573's per-word blend of the slot's words leaves it ([`PLAYONE`'s per-word blend leaves the lean](../../2026-12/1563_prop-edge-columns/journal.md#2026-12-02-playones-per-word-blend-leaves-the-lean)).
* **Whole-tick timing as the main loss of the costliest shapes on the current tree** (2026-12-02): frames a tick either way scores better carry at most 14% of each, except `location` 525 and 996 (27%, 24%) ([the props loss re-ranked on the current tree](../../2026-12/1550_prop-loss-rerank/journal.md#2026-12-02-the-props-loss-re-ranked-on-the-current-tree)).
* **A constant column offset of 0.1 or 0.15 px (a yaw, or the projection's column centre) as the column lean** (2026-12-02): -0.1 px before the truncation brings the lean toward 1 to 1 on `bomb` and `location` but lowers their SSIM by 0.0007 and 0.0012 on `fad9ca3`, and -0.15 px lowers every film ([the column lean is neither the fill, a whole-picture offset nor the view angle](../../2026-12/1577_column-lean-offset/journal.md#2026-12-02-the-column-lean-is-neither-the-fill-a-whole-picture-offset-nor-the-view-angle)).
* **The view's yaw and pitch (their words, blend or Q15 lookup) as the column lean on `BOMB`'s traced hero shots** (2026-12-02): on `fad9ca3` they lie within 0.3 BAM of `0x80C0`'s on all 37 traced frames; `location` and `ctry` were not traced ([the column lean is neither the fill, a whole-picture offset nor the view angle](../../2026-12/1577_column-lean-offset/journal.md#2026-12-02-the-column-lean-is-neither-the-fill-a-whole-picture-offset-nor-the-view-angle)).
* **A coarse view eye as `location` 1745's row** (2026-12-02): truncating our eye to 1/64 m raises the track's agreement (0.752 to 0.887), but the traced view eye `0x2A68` keeps the film's 16.16 words ([the railway track's points are `PLAYONE`'s floored midpoints](../../2026-12/1564_railway-row/journal.md#2026-12-02-the-railway-tracks-points-are-playones-floored-midpoints)).
* **One view-space shift of every point, k/256 m left, up and nearer, as a stand-in for the floors** (2026-12-02): at k = 0.5 the target frames rise (+0.0030) but `bomb` falls by 0.0103 and `traintnl` by 0.0039, and k = 1 and 2 lower `bomb` and `traintnl` more; `intro` and `balloon` failed at every k but 0 ([a view-space shift of the whole picture does not stand in for the floors](../../2026-12/1587_rounded-midpoints/journal.md#2026-12-02-a-view-space-shift-of-the-whole-picture-does-not-stand-in-for-the-floors)).
* **Our rasteriser against `PLAYONE`'s span walks as the actors' column lean on `bomb` and `location`** (2026-12-02): the walks' own rule on our corner pixels keeps it there (2.09 and 2.00 to 1) ([the column lean is neither the fill, a whole-picture offset nor the view angle](../../2026-12/1577_column-lean-offset/journal.md#2026-12-02-the-column-lean-is-neither-the-fill-a-whole-picture-offset-nor-the-view-angle)).

**Lives in** [`prop-shape-loss.md`](../../../research/parity/prop-shape-loss.md), *Ruled out*, one line each.
