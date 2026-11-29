---
summary: "Ranks LOCATION and BOMB's costliest prop shapes: held camera and pairing (fixed), sphere list order (fixed), crossed quad 0x0204 on 1167, missing BLOCKs (fixed), phase, and 1 px edge/dash offsets."
sidebar_label: "Costliest prop shapes"
---
# Parity: The Prop Shapes That Cost LOCATION and BOMB

* **Scope**: which prop shapes carry the `props` class of [`attribution.md`](attribution.md) on `location` and `bomb`, the two films it costs most, and why each loses; the 2026-11-22 baseline's `scenery-missing` ticks on `bomb` (1585, 1904; [historical readout](https://github.com/neilsh/stunt-reel/blob/ef237840/research/parity/readouts/bomb.json)) are sorted the same way.
* **Sources**: one render of each film on the canonical lavapipe under WSL (`llvmpipe (LLVM 20.1.2, 256 bits)`) at `main` `3e53f767`, which reproduced both films' `expected/lavapipe.toml` scores; `mean_loss_by_shape_scored` ([`report-fields.md`](report-fields.md)), a per-frame print of it, `--retime` rescoring, `mise run frame` pictures and temporary switches.
* **Evidence tier**: `[Bounded Observation]` throughout, one render of each film, unless a finding says otherwise.

## 1. The ranking

Each value is the shape's `mean_loss_by_shape_scored` and its share of the film's `props` loss; neither film has an `unattributed` share.

| Rank | `location` shape | Loss (share) | `bomb` shape | Loss (share) |
|---|---|---|---|---|
| 1 | 1145 canyon rock | 0.00169 (2.2%) | 1756 street | 0.00830 (13.9%) |
| 2 | 1745 railway track | 0.00158 (2.0%) | 1737 red lot | 0.00704 (11.8%) |
| 3 | 1150 crater | 0.00156 (2.0%) | 545 autumn tree | 0.00423 (7.1%) |
| 4 | 613 stadium | 0.00142 (1.8%) | 1650 fire station | 0.00403 (6.8%) |
| 5 | 996 town lots | 0.00137 (1.7%) | 1648 church | 0.00375 (6.3%) |
| 6 | 1164 canyon rock | 0.00132 (1.7%) | 1754 red road | 0.00364 (6.1%) |
| 7 | 1179 canyon rock | 0.00128 (1.6%) | 542 autumn tree | 0.00230 (3.9%) |
| 8 | 1162 canyon rock | 0.00121 (1.5%) | 1654 building | 0.00222 (3.7%) |
| Ten worst | | 0.0136 (17.4%) | | 0.0386 (64.7%) |

The names say what each shape draws in the frames inspected.
`location`'s `props` loss (0.0784) is spread over 1,014 shapes, and each of its eight worst loses on one to three short runs (1150 on three) of 14 to 27 of its 732 scored frames; `bomb`'s (0.0597) falls on 127 shapes, each of its eight worst losing on 48 to 150 of 316 frames.

_Source: [the costliest prop shapes on LOCATION and BOMB](../../work/2026-11/989_props-loss-shapes/journal.md#2026-11-23-the-costliest-prop-shapes-on-location-and-bomb)._

## 2. Why each loses

| Cause | Shapes | Section | Issue |
|---|---|---|---|
| Our player held the camera through slices it moves more than 50 m in (fixed) and paired a tick behind (`#1163`, fixed) | `location` 1145, 1164, 1179, 1162 on the canyon run, 1150 at 2212 | 2.1 | [#1029](https://github.com/neilsh/stunt-reel/issues/1029), [#1031](https://github.com/neilsh/stunt-reel/issues/1031), [#1163](https://github.com/neilsh/stunt-reel/issues/1163) |
| Pages a tick or two off ours while the camera moves; a row on the static opening shot | `bomb` 1648, 1650, 1737, 1654, 1754, 1756 on the opening shot (7% of its loss) | 2.2 | [#1064](https://github.com/neilsh/stunt-reel/issues/1064) (drawn, not remeasured), [#1033](https://github.com/neilsh/stunt-reel/issues/1033) |
| Overlapping spheres of one shape cover each other in list order | `bomb` 542, 545 | 2.3 | [#1066](https://github.com/neilsh/stunt-reel/issues/1066) |
| Crossed non-planar quad `0x0204` triangulates a wedge over canyon floor and wall in the capture (stays: the world path keeps the vertex-0 fan by owner decision) | `location` 1167 at 7097 | 2.3 | [#1278](https://github.com/neilsh/stunt-reel/issues/1278) |
| Far houses missing: the stand-ins' `BLOCK` houses went undrawn (fixed) | 2026-11-22 baseline: `bomb` `scenery-missing` 1585, 1904 | 2.4 | [#1032](https://github.com/neilsh/stunt-reel/issues/1032) |
| A run of frames prefers a one-tick offset | `location` 1745, 996 | 2.5 | [#1033](https://github.com/neilsh/stunt-reel/issues/1033) |
| Edges and chalk lines a pixel off, toward the projection centre, on a shape drawn in place | `location` 613 | 2.5 | [#1064](https://github.com/neilsh/stunt-reel/issues/1064) (drawn, not remeasured) |
| Lane dashes, outline lines, a pixel off, mostly toward the projection centre, on a shape drawn in place | `bomb` 1756 on ticks 2036 to 2740 and 3312 to 3477 (about 88% of its loss) | 2.6 | [#1064](https://github.com/neilsh/stunt-reel/issues/1064) (drawn, not remeasured) |

In the issue's terms, 2.1, 2.2 and 2.5 are misplacement by the camera or the projection, not by the prop; 2.3 is draw order for the trees and a crossed quad's triangulation on `location` 1167; 2.4 was missing geometry; 2.6 is misplacement by the projection too.
Among the `#989` shapes inspected before 1167, none shows a wrong shade or a wrong shape of its own; `location` 1167 at 7097 (2.3) draws a spurious wedge from fan triangulation of crossed quad `0x0204`.

### 2.1 The camera held through far-moving slices (fixed)

Between ticks 6713 and 7150 our render changed on a 10-tick cadence (ticks ending in 1: 6731, 6741, …, 7141) plus the short-slice steps at 6772, 6892, 6893, 7012 and 7013 (where `LOCATION.FLM` splits a 20-tick interval into a 1–2 tick slice under 12 m and an 18–19 tick slice over 104 m), and on the frames that straddle a step the capture already showed the next one, 1 to 3 ticks before we did.
The canyon run's view slot moves about 59 m in each 10-tick slice and 104.88 m in the 18-tick slice `7012..7030`, so our player flagged a cut whenever the eye moved more than 50 m between slices and held the old pose for the whole slice; `PLAYONE` interpolates a slot across a slice whatever the distance ([`timeline-and-ticks.md` § 3.2](../formats/concepts/timeline-and-ticks.md#32-director-cut-suppression)).
The same hold froze the camera on `location` 2201 to 2212, where the crater 1150's near rim differed in outline: our eye stood still while the capture's moved, a camera-position difference, not a shape or cover order.
Interpolating those slices raised the 64 scored frames from 6700 to 7400 from 0.8312 to 0.9421 (GPU, `bc166452`) and 2212 from 0.6201 to 0.8698.
At `location` 7019 (`bc166452`, `displacement-cut.toml`) removing that 50 m cut raised the frame from SSIM 0.7622 (index agreement 0.4244) to SSIM 0.8580 (index agreement 0.8704), leaving a lower-left strip of canyon rock 1145's near face (5.83 m behind the paired pose).
`displacement-cut.toml` records no `render_tick` and the old cut code is gone, so the held pose is not observed; the `render_tick = 7013` render on `e86905ac` (`film_tick = 7012`, the start of slice `7012..7030`, where `#989` saw the old render step at 7013) is a stand-in for it, and the old render's own 10-tick grid (7011, 7021) does not pin which pose it held at 7019.
The stand-in's view agreement against capture 7019 is 0.4184 where `bc166452`'s recorded figure is 0.4244, and `render_tick = 7019` on `e86905ac` gives 0.8622 where `bc166452` recorded 0.8704, so the stand-in is close to the old figures, not equal.
Pairing tag 7019 by `slot_clock - slot_ticks + 1 = 7020` ([#1163](https://github.com/neilsh/stunt-reel/issues/1163)) removed that remaining strip (SSIM 0.9588, index agreement 0.9781 on canonical lavapipe at `4488532d` and on RTX 4070 GPU at `e86905ac`).
`[Bounded Observation]`: one render of each variant (`displacement-cut.toml` at `bc166452`, `split-depth-ground.toml` at `4488532d`, and the `e86905ac` GPU stand-in renders).

_Source: [the LOCATION canyon run steps late](../../work/2026-11/989_props-loss-shapes/journal.md#2026-11-23-the-location-canyon-run-steps-late), [PLAYONE interpolates a slot across any distance](../../work/2026-11/1031_bomb-world-offset/journal.md#2026-11-24-playone-interpolates-a-slot-across-any-distance), [canyon rock 1145 at location 7019 was the held camera plus one-tick pairing](../../work/2026-11/1030_close-shape-order/journal.md#2026-11-28-canyon-rock-1145-at-location-7019-was-the-held-camera-plus-one-tick-pairing)._

### 2.2 The frame is off on the opening shot and while the camera moves

The `bomb` buildings and lots 1648, 1650, 1737 and 1654 are drawn in the capture's colours (0.89 to 0.95 of their pixels match in place at the ticks examined), so their loss sits at their edges; the road 1754 matches 0.81 at 2961, where the frame is furthest off.
Searched on every scored `bomb` frame, the offset follows no camera input as a per-shot rule ([`framing-and-actors.md` § 4](framing-and-actors.md#4-background-misregistration-is-neither-one-time-offset-nor-one-page-shift)).
On the static opening shots (ticks 12 to 420, where the fire station 1650 and church 1648 lose 0.040 to 0.043 a frame) the props sit a row low below the projection centre and level or a row high above it, as truncating toward the centre would place them (the rule is drawn since [#1064](https://github.com/neilsh/stunt-reel/issues/1064) and was not remeasured here), and the sky's band edges sit a row low.
The frames 2 to 4 px off (2961, 3191, 3268) are frames where the camera turns or moves fast, and a render tick or two either way matches them about as well as a page shift does ([#1033](https://github.com/neilsh/stunt-reel/issues/1033)).

_Source: [what the canyon and BOMB frames show](../../work/2026-11/989_props-loss-shapes/journal.md#2026-11-23-what-the-canyon-and-bomb-frames-show), [the offset per shot, against the camera](../../work/2026-11/1031_bomb-world-offset/journal.md#2026-11-24-the-offset-per-shot-against-the-camera)._

### 2.3 In-shape cover order, canyon camera pairing, and crossed-quad triangulation

`PLAYONE` paints a shape's polygons in display-list order ([`render-model.md`](render-model.md) § 2), its `SORTON` branches in the order their facing flag picks ([`sod-vm-execution.md`](../playone-exe/sod-vm-execution.md) § 8.6).
A CPU painter in that order, checked against a CPU z-buffer that reproduces our render, splits the two cases:

* **The `bomb` autumn trees 542 and 545** lose to list order: each later `SPHERE` covers the earlier ones and the trunk whatever its depth.
  Inside the trees' pixels at ticks 2080 and 2300, the painter carries the capture's index on 0.85 to 0.91 of them against 0.59 to 0.69 for our render, while the z-buffer of the same discs stays within 0.022 of ours ([sheet](../../work/2026-11/1030_close-shape-order/images/bomb-2300-545-inshape.png)).
  `[Bounded Observation]`: two trees at two ticks of one film.
  The renderer draws them so since [#1066](https://github.com/neilsh/stunt-reel/issues/1066) ([ADR 0056](../../docs/adr/0056-sphere-shapes-are-drawn-in-list-order.md)): a shape whose display-list places are at least a tenth spheres draws each polygon at the depth of its bounding sphere's point nearest the eye, one depth step further per place, so later primitives cover earlier ones and the shape still depth-tests against others.
  On lavapipe that raises `bomb` by 0.0027 SSIM and all 21 scored frames of the tick ranges around 2080 and 2300, with no film falling by 0.002 and no frame by 0.005.
  Three forms that lost frames elsewhere were ruled out: the placement's foot as the depth (the ground covers the near half of `location`'s forest canopies), a fixed 15 m pull toward the eye (far shapes cover nearer ones), and ranking every shape with a sphere (`location`'s bridge deck slab `MODEL_023D`, one sphere among 92 places, covers the deck's road markings).
  Our VM still runs a `SORTON`'s inline branch first; the aircraft in `intro` 2718, ranked in a prototype, drew its propeller over its fuselage that way, and branches in facing order fixed that frame but, as prototyped, lowered every film (`land` by 0.0028).
* **The canyon rock 1145** does not: at `location` 7019 the painter, `SORTON` swaps included, shows another polygon than the z-buffer on 20 of the rock's 49,095 pixels, and draws the same near face across the lower left that the capture does not show ([sheet](../../work/2026-11/1030_close-shape-order/images/location-7019-inshape.png)).
  The camera accounts for it in two stages ([progression sheet](../../work/2026-11/1030_close-shape-order/images/location-7019-camera-progression.png), RTX 4070 GPU at `e86905ac`): across `LOCATION.FLM`'s 18-tick, 104.88 m slice `7012..7030`, stepping from the `render_tick = 7013` stand-in for the held `film_tick = 7012` slice start (0.3644 agreement on 1145's 49,287 pixels) to `render_tick = 7019` (0.8524 on 47,416 pixels) reflects removing the 50 m displacement cut (2.1), and pairing tag 7019 (`slot_clock = 7019, slot_ticks = 0`) to `render_tick = 7020` removed the remaining lower-left strip (0.9876 on 47,226 pixels, 587 differing pixels, each at most 1 px from an index edge; 0 strictly interior differing pixels).
  Across the 69 captured frames in `6700..7450` on RTX 4070 GPU at `e86905ac` (mean SSIM 0.9538, IoU 0.9993, index agreement 0.9726), shape 1145's worst mismatch is 717 of 50,109 pixels (0.9857 agreement at tag 6975), and each of the 21 `#989` shape-1145 frames scores 0.9330..0.9741 SSIM (0.9652..0.9860 index agreement) on canonical lavapipe (`4488532d`).
  `[Bounded Observation]` (one frame at `location` 7019, plus the 69-frame canyon scan's 717 px worst 1145 mismatch): `SORTON` branch order, back-face or near-plane clipping of the near face, and LOD or cut-outs were not exercised on the paired `7020` pose and are not needed to explain 1145 at `location` 7019, because the near face had already passed out of the lower-left view by `7020` and the unmodified depth buffer matches 0.9876 of 1145 with 0 strictly interior differing pixels.
  `[Established]`, static: in `SCENERY.scn`, 1145 sits at `SP_LEAF` `(4864, 0, -5376)` under four `SP_1NODE` ancestors (`16843` at `(5120, 0, -3584)`, `splitdist` 3584; `17732` and `17737` at `(4608, 0, -5120)`, `splitdist` 1500 and 1000; `17765` at `(4864, 0, -5376)`, `splitdist` 375), and `MODEL_0479` carries 4 `OP_IPG` type-4 actor buckets and no cut-out or `BZLT`.
  `[Bounded Observation]` at `render_tick = 7020` (default lens 8192, `0x229E = 0`, `0x22A4 = 0xFFFD`): under [`lod.md` § 1.1 and § 2.2](../playone-exe/lod.md#11-it-is-the-sp_1node-handler-and-obj-is-a-far-stand-in), each ancestor's halved view-axis depth `CX` (`915`, `179`, `179`, `57` from depths `1830.78`, `359.39`, `359.39`, `114.15 m`) sits far below its threshold (`3583`, `1499`, `999`, `374`), so each gate keeps the near branch.
* **Canyon rock 1167 at `location` 7097** (`[Bounded Observation]`, `render_tick = 7097`, baseline SSIM 0.9128, index agreement 0.9143 on canonical lavapipe at `4488532d` and `bbab7d2a`, and 0.9141 on RTX 4070 GPU at `e86905ac`) carries the largest single-shape mismatch left in the `6700..7450` canyon run: 4,206 differing pixels, led by 3,741 index-77 (`0x4D`) pixels drawn where the capture shows floor (72), wall (79) or index 76 (`x = 0..155, y = 29..179`) ([sheet](../../work/2026-11/1030_close-shape-order/images/location-7097-quad-0204.png)).
  At `location` `7097`, shape `1156` (`0x020C`, `0x020E`, `COLOR 004D`) explains `2,251` measured, and up to `176` more by inference, of the capture's `2,485` upper-left index-77 pixels (`x = 0..138, y = 6..53`), so the bulk of the patch (`2,251` of `2,485`) does not need quad `0x0204`: on RTX 4070 GPU at `bbab7d2a`, `2,251` of the capture's `2,485` index-77 pixels sit on our `1156` index 77, `176` more at `(0, 34)..(14, 53)` sit under our `1167` index-77 wedge (the count is printed; that `1156` also covers them is inferred from its two screen triangles, which `attribution-7097-7085.txt` does not print), and the remaining `58` are off our index 77 (`23` on `1156` index 72, `13` on terrain 76, `9` on `1156` 79, `7` on `1595`, `6` elsewhere; whether they are polygon edges is inferred, not measured).
  `0x0204` and `1156`'s triangles share `COLOR 004D`, so a capture pixel of index 77 cannot be assigned to either polygon: the attribution does not show `PLAYONE` omitting `0x0204`.
  At `location` `7085` (same render), `1167`'s `1,024` differing pixels lie on planar polygons (including `0x0202`, `0x0205`, `0x0207`, `0x0201`, `0x0200`, `0x0208`, and `0x0206`, led by `428` px between `0x0202` and `0x0205`), our render has `0` index-77 pixels on `1167`, and `28` capture index-77 pixels over our `1167` index-79 edge along `1156` are not assignable to a polygon for the same reason (`[Bounded Observation]`).
  `1167`'s lone `COLOR 004D` polygon, quad `0x0204`, has a fourth vertex 30.331 m off the plane of its first three, and a static census of `2,516` `SUPERSET.ALL` stock shapes finds `616` polygons exceeding `1%` of longest edge off their first-three plane across `195` shapes (`61` in at least one reference `.ALL`, `65` placed in `SCENERY.scn` or reference actors, and `0` polygons with 4+ vertices in any of the `14` `OP_TAP` shapes) (`[Established]`, static: read from corpus bytes, not a disassembly or runtime trap; `616` is at a 1%-of-longest-edge threshold against the first-three-vertex plane, `323` more filled 4+ vertex polygons lie between `0.1%` and `1%` (`census.txt`), and `8` collinear-first-three polygons exceeding `1%` against their best triple are outside the `616`).
  `[Hypothesis]` (exact 16-bit integer `0x9D3A`/`0xC50E`/`0xCA5D`/`0x7571` model, without a live DOSBox trace; matching [`sod-vm-lines-spans.md` § 8.12](../playone-exe/sod-vm-lines-spans.md#812-back-faces-the-span-test)): at `location` `7097`, `0xC50E` clips `0x0204` twice on left side `0` (`col = -96`) with no corners inserted, and at `16/m` and `32/m` `0xCA5D` leaves `90` rows left of column `0` (`right < 0`) and `98` rows inverted (`right < left`), giving `0` upper-left pixels and `16` integer half-step overlap pixels near `V0` (`x = 143..160, y = 173..183`) immediately overwritten by `0x0205` (`0x0392`), while at `1/m` `91` rows sit left of column `0` and `104` invert (`12` overlap pixels across `8` rows); at `location` `7085`, `97` rows invert (`1` apex pixel at `(162, 97)` for `16, 32 / m`, `(161, 97)` for `1/m`).
  In Round 1 on canonical lavapipe (`--track heuristic --target location:7085-7097`), fanning non-planar 4+ polygons from vertex `1` (`DBG_NONPLANAR_QUAD=1`) lifts `location:7097` by `+0.0298` SSIM (`0.9426`) and `+0.0608` index agreement (`0.9751`), matching diagnostic drop (`2`), while holding `location:7085` at `0.9529`, but does not adopt (`winner: none adopts`: 7-film mean SSIM stays `0.9264`, target holds `2` scored frames below the `3`-frame bar, and `intro:1387` (`-0.0144`) and `intro:2619` (`-0.0072`) drop on an `idx = 109` diagonal actor outline streak seen on `llvmpipe` on two frames and absent on RTX 4070, which `[Hypothesis]` ties to `MODEL_7F19.SOD` `poly 12`) (`[Bounded Observation]`, [#1278](https://github.com/neilsh/stunt-reel/issues/1278)).
  By the owner's decision of 2026-11-28 (no per-vertex polygon index, no Round 2), the crossed quad stays on the world path's vertex-0 fan, so `1167` keeps its wedge at `location` `7097` and the fan change stays a separate decision.

_Source: [list order explains the BOMB trees, not the canyon rock](../../work/2026-11/1030_close-shape-order/journal.md#2026-11-24-list-order-explains-the-bomb-trees-not-the-canyon-rock), [the list-order prototype's sweep](../../work/2026-11/1066_sphere-list-order/journal.md#2026-11-26-a-shapes-primitives-at-their-placements-depth-one-rank-step-apart-in-list-order), [the causes of its falls](../../work/2026-11/1066_sphere-list-order/journal.md#2026-11-26-the-location-falls-are-ground-covering-flattened-canopies-intro-2718-is-the-aircrafts-sort-order), [near-side depth and facing order](../../work/2026-11/1066_sphere-list-order/journal.md#2026-11-27-near-side-depth-clears-locations-forest-sort-in-facing-order-fixes-the-propeller-but-costs-every-film), [the sphere share and the adopted form](../../work/2026-11/1066_sphere-list-order/journal.md#2026-11-27-ranking-only-shapes-mostly-of-spheres-clears-every-frame-adopted), [canyon rock 1145 at location 7019 was the held camera plus one-tick pairing](../../work/2026-11/1030_close-shape-order/journal.md#2026-11-28-canyon-rock-1145-at-location-7019-was-the-held-camera-plus-one-tick-pairing), [attributing upper-left index 77 at LOCATION 7097 and shape 1167 at 7085](../../work/2026-11/1278_nonplanar-quads/journal.md#2026-11-28-attributing-upper-left-index-77-at-location-7097-and-shape-1167-at-7085), [static census of non-planar 4+ vertex polygons across stock shapes](../../work/2026-11/1278_nonplanar-quads/journal.md#2026-11-28-static-census-of-non-planar-4-vertex-polygons-across-stock-shapes), [clipper corner insertion and integer span model](../../work/2026-11/1278_nonplanar-quads/journal.md#2026-11-28-clipper-corner-insertion-and-integer-span-model), [round 1 triangulation sweep on non-planar polygons](../../work/2026-11/1278_nonplanar-quads/journal.md#2026-11-28-round-1-triangulation-sweep-on-non-planar-polygons), [the owner stops Round 2 at per-frame shapes](../../work/2026-11/1278_nonplanar-quads/journal.md#2026-11-28-the-owner-stops-round-2-at-per-frame-shapes)._

### 2.4 The far town drew no houses (fixed)

At `bomb` ticks 1585 and 1904 the capture draws the distant town's houses; ours drew lots, roads and trees there ([sheet](../../work/2026-11/989_props-loss-shapes/images/bomb-1904-lod.png)).
At 1904 the gate ([`lod.md`](../playone-exe/lod.md)) draws the stand-ins of the town's city blocks, `SP_1NODE`s of `splitdist` 100 between 222 and 468 m of view depth.
Those stand-ins (`0x0669`, `0x066B`, `0x066E` among them) hold the block's houses as `OP_BLOCK`s beside its trees, and `vm.rs` read each `BLOCK` and drew nothing, so the stand-ins drew trees alone.
`vm.rs` now draws a `BLOCK` as a cube standing in for `PLAYONE`'s screen square ([`sod-vm-generators.md` § 8.8](../playone-exe/sod-vm-generators.md#88-model-frame-the-other-generators)); the town then shows red and white houses where the capture does ([sheet](../../work/2026-11/1032_block-stand-ins/images/bomb-1904-block-cube.png)), and the gate is not shown wrong.

_Source: [the far town's stand-ins draw no `OP_BLOCK`](../../work/2026-11/1032_block-stand-ins/journal.md#2026-11-24-the-far-towns-stand-ins-draw-no-op_block), [`OP_BLOCK` drawn as a cube](../../work/2026-11/1032_block-stand-ins/journal.md#2026-11-24-op_block-drawn-as-a-cube)._

### 2.5 One-tick phase and lines

The railway track 1745, which the camera rides along, rises over ticks 4330 to 4470 from 0.8939 to 0.9076 one tick later; the town lots 996 over 2040 to 2140 from 0.7887 to 0.8044 one tick earlier.
Over the whole film a one-tick offset helps frames in both directions (+1 raises 49 frames by more than 0.02, -1 raises 101) while offset 0 keeps the best mean, so which pages show another tick is [#1033](https://github.com/neilsh/stunt-reel/issues/1033).
The stadium 613 is drawn in place (best shift 0, 0.89 of its pixels match at 2729, no offset better than 0).

_Source: [the LOCATION canyon run steps late](../../work/2026-11/989_props-loss-shapes/journal.md#2026-11-23-the-location-canyon-run-steps-late), [what the canyon and BOMB frames show](../../work/2026-11/989_props-loss-shapes/journal.md#2026-11-23-what-the-canyon-and-bomb-frames-show)._

`[Bounded Observation]`, one film's 27 frames on the GPU: its loss sits at its edges, not on its chalk lines alone.
Giving the capture our index on a set of 613's pixels (a capture-side oracle, [`probes.md` § 7](probes.md#7-no-rebuild-experiments-on-the-capture)) removes, of 613's loss at 2729 and of its mean over the 27 frames it loses on (ticks 2586 to 2872; the GPU's 613 loss at 2729 is the canonical lavapipe's to 0.00001):

| 613's pixels given our index | At 2729 | Mean |
|---|---|---|
| every pixel of 613 | 68% | 81% |
| lines drawn by `ZLINETO` (the chalk) and by the outline ([`sod-vm-lines-spans.md` § 8.11](../playone-exe/sod-vm-lines-spans.md#811-polygon-spans-include-both-ends)) | 17% | 20% |
| those lines and the one-pixel band beside them | 54% | 60% |
| the chalk lines and their band | 16% | 18% |
| the interior, more than a pixel from any line | 13% | 17% |

The 32% (19%) that no pixel of 613 removes is the loss of windows over 613 whose other pixels, of the shapes, ground or sky beside it, still differ.
The chalk lines are drawn a pixel off rather than missing: 958 of the 1,003 chalk pixels whose index differs have the capture's line a pixel away.
On the lines and outlines the capture's matching pixel lies mostly a pixel toward the projection centre, the direction `PLAYONE`'s projectors truncate a vertex ([`sod-vm-lines-spans.md` § 8.14](../playone-exe/sod-vm-lines-spans.md#814-projected-points-are-truncated-toward-the-centre)).
#1027's prototype of that rule (its facet-plane form) cuts 613's loss by 39% at 2729 and 29% over the 27 frames, and its index disagreement from 8.9% to 5.9%, though it raises the outline pixels' own from 17.1% to 23.2%; the rule is drawn since #1064, in a form that differs from the prototype's (the world mesh and near-horizontal shape facets slide horizontally), and the per-shape losses here were not remeasured on it ([#1064](https://github.com/neilsh/stunt-reel/issues/1064)).

_Source: [the stadium's loss split by line, outline and fill](../../work/2026-11/1034_stadium-outlines/journal.md#2026-11-24-the-stadiums-loss-split-by-line-outline-and-fill), [the projector truncation prototype on the stadium](../../work/2026-11/1034_stadium-outlines/journal.md#2026-11-24-the-projector-truncation-prototype-on-the-stadium)._

### 2.6 The street's dashes are drawn a pixel off

`bomb` 1756, the street and the film's costliest prop shape, loses 7% of its loss on the opening shot (2.2) and 4% at 3302, the camera cut of [`attribution.md`](attribution.md) open question 7.
The other part, about 88%, falls on ticks 2036 to 2740 and 3312 to 3477, where the street is drawn in place (best whole-frame shift 0 or one column at nine ticks from 2190 to 3345) with 0.95 to 0.98 of its pixels in the capture's colour, yet it loses 0.020 to 0.066 a frame.

_Source: [the BOMB street 1756 loses in place](../../work/2026-11/989_props-loss-shapes/journal.md#2026-11-23-the-bomb-street-1756-loses-in-place)._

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
The dashes are outline lines: every line pixel of 1756 comes from the world's outline line list ([`sod-vm-lines-spans.md` § 8.11](../playone-exe/sod-vm-lines-spans.md#811-polygon-spans-include-both-ends)), and among its disagreeing outline pixels, the capture's dash lies mostly a row higher, toward the projection centre (7,374 against 496 below the centre), and a column to the right on both sides of the centre ([sheet](../../work/2026-11/1035_bomb-street-loss/images/bomb-2520-street-dashes.png)).
#1027's prototype of the truncation rule of 2.5 cuts 1756's loss by 37% on 2036 to 2740 and 22% on 3312 to 3477, about half of what the dashes own, and raises 71 of the 81 frames; the rule is drawn since #1064, in a form that differs from the prototype's (the world mesh and near-horizontal shape facets slide horizontally), and the per-shape losses here were not remeasured on it ([#1064](https://github.com/neilsh/stunt-reel/issues/1064)).
The horizontal offset, which is not toward the centre, and the rest of the dash mismatch are open with the outline pixels of [`sod-vm-lines-spans.md` § 10](../playone-exe/sod-vm-lines-spans.md#10-open-questions).

_Source: [the street's loss is in windows it fills alone](../../work/2026-11/1035_bomb-street-loss/journal.md#2026-11-24-the-streets-loss-is-in-windows-it-fills-alone), [the street's own pixels own its loss, its dashes most of it](../../work/2026-11/1035_bomb-street-loss/journal.md#2026-11-24-the-streets-own-pixels-own-its-loss-its-dashes-most-of-it), [the dashes are outline lines a pixel off](../../work/2026-11/1035_bomb-street-loss/journal.md#2026-11-24-the-dashes-are-outline-lines-a-pixel-off), [the projector truncation prototype on the street](../../work/2026-11/1035_bomb-street-loss/journal.md#2026-11-24-the-projector-truncation-prototype-on-the-street)._

## Ruled out

* **Windows straddling the edges of the shapes on `bomb`'s street 1756 as most of its loss in place** (2026-11-24): giving the capture our index on every pixel but the street's removes 11% of its loss on ticks 2036 to 2740 and 26% on 3312 to 3477 ([the street's own pixels own its loss, its dashes most of it](../../work/2026-11/1035_bomb-street-loss/journal.md#2026-11-24-the-streets-own-pixels-own-its-loss-its-dashes-most-of-it)).
* **The stadium 613's chalk lines as most of its loss** (2026-11-24): with the pixel band beside them they own 16% of its loss at `location` 2729 and 18% of its mean ([the stadium's loss split by line, outline and fill](../../work/2026-11/1034_stadium-outlines/journal.md#2026-11-24-the-stadiums-loss-split-by-line-outline-and-fill)).
* **The `scale_index` distance cut as the cause of `bomb`'s missing far houses** (2026-11-23): keeping every object it drops draws the same picture at 1585 and 1904 ([the BOMB far town is the level-of-detail gate](../../work/2026-11/989_props-loss-shapes/journal.md#2026-11-23-the-bomb-far-town-is-the-level-of-detail-gate)).
* **The near branch of every `SP_1NODE`** (2026-11-23): it draws the far houses but lowers `bomb` by 0.0118 and `location` by 0.0178, and the 2026-11-22 baseline's two `scenery-missing` ticks too ([same entry](../../work/2026-11/989_props-loss-shapes/journal.md#2026-11-23-the-bomb-far-town-is-the-level-of-detail-gate)).
* **The `SP_1NODE` gate's choice as the cause of `bomb`'s missing far houses** (2026-11-24): the gate's stand-ins hold the houses as `OP_BLOCK`s, which `vm.rs` did not draw ([the far town's stand-ins draw no `OP_BLOCK`](../../work/2026-11/1032_block-stand-ins/journal.md#2026-11-24-the-far-towns-stand-ins-draw-no-op_block)).
* **In-shape paint order for the canyon rock 1145 at `location` 7019** (2026-11-24): list order with `SORTON` swaps changes 20 of its 49,095 pixels ([list order explains the BOMB trees, not the canyon rock](../../work/2026-11/1030_close-shape-order/journal.md#2026-11-24-list-order-explains-the-bomb-trees-not-the-canyon-rock)).
* **Timing as the whole of the canyon run's loss** (2026-11-23): frames such as 7019 and 7317 rise by no more than 0.05 at any offset from -10 to +12 ([the LOCATION canyon run steps late](../../work/2026-11/989_props-loss-shapes/journal.md#2026-11-23-the-location-canyon-run-steps-late)); the held camera of 2.1 was the rest (7317 from 0.6509 to 0.9152).
* **A per-shot camera offset on `bomb`** (2026-11-24): no shot's offset follows the view slot, the eye or the lens; the opening shot's row flips sign about the projection centre, and the larger offsets are pages a tick or two off ours ([the offset per shot, against the camera](../../work/2026-11/1031_bomb-world-offset/journal.md#2026-11-24-the-offset-per-shot-against-the-camera)).
* **A shape-1145 rendering defect as the cause of the lower-left near face at `location` 7019** (2026-11-28): removing the held camera (`#1031`) and pairing tag 7019 to `render_tick = 7020` (`#1163`) moves the near face out of the lower-left view and leaves 587 edge-adjacent differing pixels on 1145 (0 strictly interior, 0.9876 agreement; worst 1145 mismatch in the 69-frame canyon scan is 717 of 50,109 px at tag 6975); `#1030`'s remaining candidates (`SORTON` branch order, back-face/near-plane clipping, and LOD or cut-outs) were not exercised at `7020` and are not needed to explain 1145 there ([canyon rock 1145 at location 7019 was the held camera plus one-tick pairing](../../work/2026-11/1030_close-shape-order/journal.md#2026-11-28-canyon-rock-1145-at-location-7019-was-the-held-camera-plus-one-tick-pairing)).

## Open questions

In order of the loss each would explain:

1. **What truncation toward the projection centre leaves** (drawn since [#1064](https://github.com/neilsh/stunt-reel/issues/1064), in a form that differs from the prototype's; the per-shape losses below were measured before it), on `bomb`'s opening shot: five of its eight worst shapes and 1756; on `location`, the stadium 613's edges and chalk lines (2.5); on `bomb`, the street 1756's lane dashes (2.6).
2. **Pages a tick or two off ours while the camera moves** ([#1033](https://github.com/neilsh/stunt-reel/issues/1033)).
3. **Spheres in list order** ([#1066](https://github.com/neilsh/stunt-reel/issues/1066)).
4. **One-tick phase** ([#1033](https://github.com/neilsh/stunt-reel/issues/1033)).
5. **Crossed non-planar quad `0x0204` on canyon rock 1167 at `location` 7097** (2.3, [#1278](https://github.com/neilsh/stunt-reel/issues/1278)); stays by owner decision: the world path keeps the vertex-0 fan (2.3).
