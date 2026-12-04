---
summary: "Ranks LOCATION, BOMB and CTRY's costliest prop shapes: edges a pixel off, a column lean on props and actors, the railway's floored midpoints; BOMB's chase shots; held camera, BLOCKs."
sidebar_label: "Costliest prop shapes"
---
# Parity: The Prop Shapes That Cost LOCATION, BOMB and CTRY

* **Scope**: which prop shapes carry the `props` class of [`attribution.md`](../surveys/attribution.md) on `location`, `bomb` and `ctry`, three of the five films where it is the largest class, and why each loses.
* **Sources**: § 1, § 3 and § 4: one render of each film on cloud lavapipe at `main` `f264cd5`, whose SSIM and IoU lie within 0.0000001 of `expected/lavapipe.toml` (crates `79b2b09`) on every film rendered; `mean_loss_by_shape_scored` ([`report-fields.md`](../measurement/report-fields.md)), a per-frame print of it, `--retime` rescoring, each shape's pixels from the render's shape plane, `mise run frame` panels and temporary switches.
  § 2: earlier trees, as each section says (#989's ranking was on `3e53f767`).
  § 5: renders of each film on cloud lavapipe at `main` `83e580e` (SSIM equal to `expected/lavapipe.toml` to seven places), with a temporary camera switch and with #1573's camera, every edge of the index plane labelled by where the capture holds it.
  § 6: `location` on cloud lavapipe at `main` `c188736` with temporary camera switches, and DOSBox-X traces of `PLAYONE`'s registers on Patch #3, for the track and for `bomb`'s scenery; the stand-in sweep at `main` `e0d99db`.
* **Evidence tier**: `[Bounded Observation]` throughout, one render of each film, unless a finding says otherwise.

## 1. The ranking

Each value is the shape's `mean_loss_by_shape_scored` and its share of the film's `props` loss; no film rendered has an `unattributed` share, and `props` is the largest class on each.

| Rank | `location` shape | Loss (share) | `bomb` shape | Loss (share) | `ctry` shape | Loss (share) |
|---|---|---|---|---|---|---|
| 1 | 1745 railway track | 0.00157 (4.0%) | 1737 red lot | 0.00448 (12.9%) | 926 airfield grass | 0.00910 (32.7%) |
| 2 | 1835 | 0.00106 (2.7%) | 1756 street | 0.00443 (12.8%) | 917 | 0.00401 (14.4%) |
| 3 | 613 stadium | 0.00091 (2.3%) | 1650 fire station | 0.00360 (10.4%) | 610 | 0.00249 (8.9%) |
| 4 | 525 | 0.00085 (2.2%) | 1754 red road | 0.00244 (7.1%) | 880 | 0.00184 (6.6%) |
| 5 | 1150 crater | 0.00080 (2.0%) | 1648 church | 0.00220 (6.3%) | 915 | 0.00123 (4.4%) |
| 6 | 1610 | 0.00073 (1.9%) | 545 autumn tree | 0.00155 (4.5%) | 928 | 0.00107 (3.9%) |
| 7 | 996 town lots | 0.00068 (1.7%) | 1654 building | 0.00102 (3.0%) | 927 | 0.00094 (3.4%) |
| 8 | 889 | 0.00064 (1.6%) | 1637 | 0.00090 (2.6%) | 914 | 0.00067 (2.4%) |
| Ten worst | | 0.00851 (21.6%) | | 0.02234 (64.5%) | | 0.02256 (81.0%) |

`location`'s `props` loss (0.0394, 52% of its `1 - SSIM`) is spread over 1,019 shapes; `bomb`'s (0.0346, 52%) falls on 137 and `ctry`'s (0.0279, 56%) on 94.
On `intro` (38%) two shapes hold 71% of it (928 42.3%, 920 29.2%) and on `land` (41%) two hold 49% (1867 30.2%, 521 18.9%).
Since #989's ranking, `location`'s canyon rocks 1145, 1164, 1179 and 1162 have left its ten worst (§ 2.1, § 2.3), `bomb`'s `props` loss fell from 0.0597 to 0.0346, and its trees 545 and 542 from 0.00423 and 0.00230 to 0.00155 and 0.00081 (§ 2.3).

_Source: [the props loss re-ranked on the current tree](../../../work/2026-12/1550_prop-loss-rerank/journal.md#2026-12-02-the-props-loss-re-ranked-on-the-current-tree)._

## 2. The causes found on earlier trees

Each section's figures are of an earlier tree, named with the measurements in the journal it cites; § 3 remeasures the shapes that still rank.

### 2.1 The camera held through far-moving slices (fixed)

Our player held a view slot's old pose through any slice whose eye moved more than 50 m ([#1031](https://github.com/neilsh/stunt-reel/issues/1031)), where `PLAYONE` interpolates a slot across a slice whatever the distance ([`timeline-and-ticks.md` § 3.2](../../formats/concepts/timeline-and-ticks.md#32-director-cut-suppression)).
On `location` that stepped the canyon run (ticks 6713 to 7150) 1 to 3 ticks after the capture and froze the camera on the crater 1150 at 2201 to 2212; it cost the canyon rocks 1145, 1164, 1179 and 1162.
Interpolating those slices raised the 64 scored frames from 6700 to 7400 from 0.8312 to 0.9421 (GPU, `bc166452`) and 2212 from 0.6201 to 0.8698; pairing each page by `slot_clock - slot_ticks + 1` ([#1163](https://github.com/neilsh/stunt-reel/issues/1163)) then removed the strip of canyon rock 1145 left at 7019 (§ 2.3).
`[Bounded Observation]`: one render of each variant; the old cut code is gone, so the held pose itself is not observed.

_Source: [the camera held through far-moving slices](../../../work/2026-12/distill-prop-shape-loss/journal.md#2026-11-28-the-camera-held-through-far-moving-slices-as-section-21-held-it)._

### 2.2 The frame is off on the opening shot and while the camera moves

`bomb`'s buildings and lots 1648, 1650, 1737 and 1654 are drawn in the capture's colours (0.89 to 0.95 of their pixels match in place at the ticks examined), so their loss sits at their edges (the road 1754 matches 0.81 at 2961, where the frame is furthest off), and, searched on every scored `bomb` frame, the offset follows no camera input as a per-shot rule ([`framing-and-actors.md` § 4](framing-and-actors.md#4-background-misregistration-is-neither-one-time-offset-nor-one-page-shift)).
On the static opening shots (ticks 12 to 420) the props sat a row low below the projection centre and level or a row high above it, as truncating toward the centre places them; the rule is drawn since [#1064](https://github.com/neilsh/stunt-reel/issues/1064), and on current `main` the readout ticks 12 and 331 of these shots take no one-row page shift, backdrop or props ([`framing-and-actors.md` § 4](framing-and-actors.md#4-background-misregistration-is-neither-one-time-offset-nor-one-page-shift)).
The frames 2 to 4 px off (2961, 3191, 3268) are frames where the camera turns or moves fast, and a render tick or two either way matches them about as well as a page shift does ([#1033](https://github.com/neilsh/stunt-reel/issues/1033)).

_Source: [the frame off on the opening shot and while the camera moves](../../../work/2026-12/distill-prop-shape-loss/journal.md#2026-11-24-the-frame-off-on-the-opening-shot-and-while-the-camera-moves-as-section-22-held-it)._

### 2.3 In-shape cover order, canyon camera pairing, and crossed-quad triangulation

`PLAYONE` paints a shape's polygons in display-list order, its `SORTON` branches in the order their facing flag picks ([`render-model.md`](render-model.md) § 2).
A CPU painter in that order carries the capture's index on 0.85 to 0.91 of `bomb`'s autumn trees 542 and 545 at ticks 2080 and 2300, against 0.59 to 0.69 for our render (`[Bounded Observation]`: two trees at two ticks of one film); the renderer draws such sphere shapes in list order since [#1066](https://github.com/neilsh/stunt-reel/issues/1066) ([ADR 0056](../../../docs/adr/0056-sphere-shapes-are-drawn-in-list-order.md)), which raised `bomb` by 0.0027 SSIM on lavapipe.
Our VM still runs a `SORTON`'s inline branch first: branches in facing order fixed the aircraft's propeller at `intro` 2718 in a prototype but lowered every film.
In the parity look an actor's shape now takes each `SORT` in facing order, painted in list order ([ADR 0066](../../../docs/adr/0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md)); props keep the inline-first order.
List order does not explain canyon rock 1145 at `location` 7019; on that frame the held camera and one-tick pairing do (§ 2.1; `[Bounded Observation]`, RTX 4070 GPU at `e86905ac`), raising its index agreement from 0.3644 on a stand-in for the held pose to 0.9876, its differing pixels each at most 1 px from an index edge, and its worst mismatch over the 69 captured frames in `6700..7450` is 717 of 50,109 pixels.
`[Established]`, static: 1145 sits under four `SP_1NODE` ancestors in `SCENERY.scn`, and `MODEL_0479` carries no cut-out or `BZLT`.
Canyon rock 1167's wedge at `location` 7097, crossed non-planar quad `0x0204`, stays by the owner's decision of 2026-11-28 ([`crossed-quad-0204.md`](crossed-quad-0204.md), [#1278](https://github.com/neilsh/stunt-reel/issues/1278)).

_Source: [in-shape cover order, canyon camera pairing and crossed-quad triangulation](../../../work/2026-12/distill-prop-shape-loss/journal.md#2026-11-28-in-shape-cover-order-canyon-camera-pairing-and-crossed-quad-triangulation-as-section-23-held-it)._

### 2.4 The far town drew no houses (fixed)

At `bomb` ticks 1585 and 1904 our town showed lots, roads and trees where the capture shows houses: at 1904 the level-of-detail gate ([`lod.md`](../../playone-exe/lod.md)) draws the city blocks' stand-ins, which hold the houses as `OP_BLOCK`s, and `vm.rs` drew no `BLOCK`.
The renderer drew a `BLOCK` as a cube from [#1032](https://github.com/neilsh/stunt-reel/issues/1032) and now draws `PLAYONE`'s screen square ([`sod-vm-screen-shapes.md`](../../playone-exe/sod-vm-screen-shapes.md#op_block-the-screen-square)), which raised `bomb` 1574..1915 by 0.0118 SSIM over the cube.

_Source: [the far town drew no houses](../../../work/2026-12/distill-prop-shape-loss/journal.md#2026-12-01-the-far-town-drew-no-houses-as-section-24-held-it)._

### 2.5 One-tick phase and lines

On `location` a tick either way raises single runs (the railway track 1745 over 4330 to 4470 from 0.8939 to 0.9076 one tick later, the town lots 996 over 2040 to 2140 from 0.7887 to 0.8044 one tick earlier), but offset 0 keeps the film's best mean ([#1033](https://github.com/neilsh/stunt-reel/issues/1033)).
The stadium 613 is drawn in place, and its loss sits at its edges (`[Bounded Observation]`, its 27 frames 2586 to 2872 on the GPU): giving the capture our index on its lines and the one-pixel band beside them ([`probes.md` § 7](../measurement/probes.md#7-no-rebuild-experiments-on-the-capture)) removes 60% of its mean loss, its chalk lines and their band 18%, and its interior, more than a pixel from any line, 17%.
958 of the 1,003 differing chalk pixels have the capture's line a pixel away, and on the lines and outlines the capture's pixel lies mostly a pixel toward the projection centre, where `PLAYONE`'s projectors truncate a vertex ([`sod-vm-spans.md`](../../playone-exe/sod-vm-spans.md#projected-points-are-truncated-toward-the-centre)).
#1027's prototype of that rule cut 613's loss by 29% over the 27 frames and its index disagreement from 8.9% to 5.9%, but raised the outline pixels' own from 17.1% to 23.2%; the rule is drawn since #1064 in another form, and the per-shape losses were not remeasured on it.

_Source: [one-tick phase and lines](../../../work/2026-12/distill-prop-shape-loss/journal.md#2026-11-24-one-tick-phase-and-lines-as-section-25-held-it)._

### 2.6 The street's dashes are drawn a pixel off

About 88% of `bomb` street 1756's loss falls on ticks 2036 to 2740 and 3312 to 3477, where it is drawn in place with 0.95 to 0.98 of its pixels in the capture's colour; 7% falls on the opening shot (§ 2.2) and 4% at the 3302 cut ([`attribution.md`](../surveys/attribution.md) open question 7).
On those ranges' 81 frames (GPU, `4d5c01b0`) its lane dashes own most of it: giving the capture our index where it and we swap the dash grey (index 52) and the street grey (14), 1.6% of the street's pixels, removes 74% and 48% of its loss on the two ranges, and every pixel not the street's 11% and 26%.
The dashes are outline lines ([`sod-vm-spans.md`](../../playone-exe/sod-vm-spans.md#polygon-spans-include-both-ends)), and the capture's dash lies mostly a row higher, toward the projection centre (7,374 pixels against 496), and a column right on both sides of it.
#1027's truncation prototype cut 1756's loss by 37% and 22%; the rule is drawn since #1064 in another form, and the per-shape losses were not remeasured on it.
The horizontal offset and the rest of the dash mismatch are open with the outline pixels of [`sod-vm-spans.md`](../../playone-exe/sod-vm-spans.md#open-questions).

_Source: [the street's dashes drawn a pixel off](../../../work/2026-12/distill-prop-shape-loss/journal.md#2026-11-24-the-streets-dashes-drawn-a-pixel-off-as-section-26-held-it)._

## 3. How the costliest shapes lose on the current tree

Per shape: the share of its loss on frames whose picture moves (a frame's SSIM falls by more than 0.02 on average at `--retime -1` and `+1`) and on frames a whole tick either way scores more than 0.005 better; then, on its 12 costliest frames, the share of its own pixels whose index differs from the capture's, the share of those whose capture index lies in one of our 8 neighbours (near-miss), and where the capture's edge lies against ours: a side is named when its near-misses outnumber the other side's 1.5 to 1 or more, counting each axis apart and leaving out the ties, pixels whose capture index lies in ours on both sides.

| Film | Shape | Moving | ±1 tick better | Own pixels differing | Near-miss | Capture's edge |
|---|---|---|---|---|---|---|
| `bomb` | 1737 red lot | 73% | 2% | 1.6% | 92% | a row up, a column left |
| `bomb` | 1756 street | 50% | 5% | 1.6% | 80% | a row up, toward the centre |
| `bomb` | 1650 fire station | 27% | 1% | 3.7% | 97% | a column left |
| `bomb` | 1754 red road | 89% | 0% | 7.2% | 99% | a row down |
| `bomb` | 1648 church | 32% | 0% | 4.7% | 93% | a row up, a column left |
| `ctry` | 926 airfield grass | 40% | 7% | 0.7% | 78% | a row up, a column left |
| `ctry` | 917 | 20% | 5% | 0.6% | 80% | a row up, a column left |
| `ctry` | 610 | 42% | 1% | 3.0% | 79% | a row down, a column left |
| `location` | 1745 railway track | 13% | 7% | 26.4% | 88% | a row up, a column left |
| `location` | 1835 | 64% | 0% | 4.9% | 87% | a row up, a column left |
| `location` | 613 stadium | 90% | 0% | 6.5% | 90% | a row up, a column left |
| `location` | 525 | 26% | 27% | 2.3% | 62% | a row up |

* **Whole-tick timing is no longer a main cause**: frames a tick either way scores better carry 0% to 5% of each of `bomb`'s eight costliest shapes, 1% to 14% of `ctry`'s eight and 0% to 7% of `location`'s eight, except 525 (27%) and 996 (24%).
* **Motion carries `bomb`'s loss**: the half of its frames whose picture moves most carries 72% of its `props` loss, 0.0414 to 0.0569 a frame against 0.0194 to 0.0199 on the still half; on `location` and `ctry` the halves carry about half each.
  The opening-shot buildings 1650 and 1648 lose mostly still (§ 2.2), the chase-shot road 1754 and building 1654 (90%) mostly moving (§ 4).
* **The costliest shapes lose at their edges**, a pixel off: on 18 of the 21 shapes measured, 78% to 99% of their differing pixels are near-misses (the others: `ctry` 915 36%, `location` 525 62%, `bomb` 1637 68%).
  The capture's edge lies a column left of ours on 20 of the 21, by 1.5 to 1 or more on 16 (`bomb` 1650: 4,428 pixels against 48), a lean common to props and actors (§ 5), while the row differs by shape, within a film too: up on `bomb` 1737 (4,495 against 803) and `location` 1745 (22,880 against 1,416), down on `bomb` 1754 (3,126 against 847, with 3,036 ties) and `ctry` 610.
  On its 12 costliest frames `ctry` 926 differs on only 0.7% of its own pixels, so its loss lies mostly in windows it shares with other pixels; on 2026-11-21 those were the actors' ([`attribution.md` § 2](../surveys/attribution.md#2-current-breakdown)), not remeasured here.
* **`location` 1745**, the railway track the camera rides along at 4335 to 4467, differs on 26.4% of its pixels on its 12 costliest frames, mostly with the capture's edge a row up (22,880 against 1,416); § 6 finds why.

_Source: [the props loss re-ranked on the current tree](../../../work/2026-12/1550_prop-loss-rerank/journal.md#2026-12-02-the-props-loss-re-ranked-on-the-current-tree)._

## 4. BOMB's chase frames lose a sub-pixel registration

`bomb` 2927, 2971, 3015 and 3059, among the film's lowest scored frames (0.812 to 0.868), score far worse a tick either way in the 2026-12-01 worst-frame survey (2971: 0.576 and 0.619 against 0.812; 2927: 0.538 and 0.587 against 0.868), so their picture moves fast.
`props` is most of their loss (2971: 0.1664 of 0.1876), led on all four by the red road 1754, whose differing pixels there are 99% near-misses with the capture's road a row lower than ours.
No whole-frame shift in -3..3 px recovers them (the best adds 0 to 0.023 of matching pixels), and per region the best shift differs.
Rendering a fraction of a tick off the paired tick lowers every frame at a quarter tick either way; at finer steps 2927 peaks at +0.10 tick (matching pixels 0.9192 to 0.9455), 2971 rises to +0.15 (0.9040 to 0.9155, its peak between +0.15 and +0.25 not located), 3015 spreads 0.0066 with its best at +0.05, and 3059 is best at -0.05 to 0.
Over `bomb`'s moving frames the mean SSIM is 0.9248 on a slice's keyframe and 0.9359, 0.9229, 0.9172 and 0.9136 by quarter of the slice; the keyframe figure rests on 3 frames, too few to compare, so our interpolation within a slice is neither shown to cost nor ruled out.
Clearing the low 4 bits of every angle word at the slice keyframes ([#1553](https://github.com/neilsh/stunt-reel/issues/1553)) raises 2927 by 0.0234 and lowers the other three by 0.0103 to 0.0120, while blending each word first (#1556) raises 2927 by 0.0233 and 2961 by 0.0876.
_Source: [the view's words blended per word, then through the 12-bit lookup](../../../work/2026-12/1556_camera-per-word/journal.md#2026-12-02-the-views-words-blended-per-word-then-through-the-12-bit-lookup)._

_Source: [BOMB's chase frames lose a sub-pixel registration](../../../work/2026-12/1550_prop-loss-rerank/journal.md#2026-12-02-bombs-chase-frames-lose-a-sub-pixel-registration)._

## 5. A column lean on props and actors, left by the camera blend

On `main` `83e580e`, prop edges whose capture edge lies a column left outnumber those a column right 2.08, 2.38 and 1.59 to 1 on `bomb`, `ctry` and `location`, actor edges 2.04, 2.06 and 1.87.
It leans left on both sides of column 160 and whichever way the picture moves (`bomb` 2.71, 1.97 and 1.79 to 1 where content moves left, right or barely), mostly on moving frames (`bomb` 12.4% left and 5.6% right) and less on still ones (6.4% and 4.1%).
On the opening shot the fire station 1650 now differs on 1.2% of its pixels, 396 near-misses left against 96 right (3.7% and 4,428 against 48 on `f264cd5`, § 3, before #1553).
`PLAYONE`'s span walks cannot make it: along shallow edges they widen a polygon on both sides alike, along steep ones they take the nearest column ([`sod-vm-facing.md`](../../playone-exe/sod-vm-facing.md#back-faces-the-span-test)).
A temporary switch that blends angle words taken from our look direction and clears their low 4 bits balances it (1.01, 1.21, 1.01; actors 1.15, 1.12, 1.15), the same blend unmasked does not (1.73, 2.20, 1.54), and the masked form lowers `location` and `ctry`; but [#1556](https://github.com/neilsh/stunt-reel/issues/1556)'s blend of the slot's own words ([#1573](https://github.com/neilsh/stunt-reel/pull/1573)'s head `c94e6bc`), which raises SSIM to 0.9641, 0.9409 and 0.9666, leaves it (1.61, 2.69, 1.70; actors 1.94, 2.02, 2.13).
So the switch balanced the lean by turning the view about half a 12-bit step one way.
`[Bounded Observation]`: one render of each film and variant on lavapipe.

_Source: [the column bias follows the blended view angle's low bits](../../../work/2026-12/1563_prop-edge-columns/journal.md#2026-12-02-the-column-bias-follows-the-blended-view-angles-low-bits), [`PLAYONE`'s per-word blend leaves the lean](../../../work/2026-12/1563_prop-edge-columns/journal.md#2026-12-02-playones-per-word-blend-leaves-the-lean)._

On `main` `fad9ca3`, with #1573 merged, the lean is the same (props 1.61, 2.69 and 1.70 to 1, actors 1.94, 2.02 and 2.13), and on `33c2e1d`, with #1587's floors, smaller but still left: props 1.52, 2.54 and 1.59, actors 1.76, 1.85 and 1.40.
It is not the actors' fill, not the view's yaw and pitch on `BOMB`'s traced hero shots, and not a whole-picture column shift of 0.1 or 0.15 px, which brings it toward 1 to 1 on `bomb` and `location` but lowers their SSIM (§ Ruled out).
What is left, by elimination and untested, is a per-point term (§ Open questions).
`[Bounded Observation]`: one render of each film and variant on lavapipe; the view on one traced shape of one film.

_Source: [the column lean is neither the fill, a whole-picture offset nor the view angle](../../../work/2026-12/1577_column-lean-offset/journal.md#2026-12-02-the-column-lean-is-neither-the-fill-a-whole-picture-offset-nor-the-view-angle), [the column lean on `main` after #1587](../../../work/2026-12/1639_loader-floors/journal.md#2026-12-02-the-column-lean-on-main-after-1587)._

## 6. The railway track's points are `PLAYONE`'s floored midpoints

`location`'s railway track 1745 (shape `0x06D1`) builds its 80 points from an `OP_IPG` cube by 52 `INTV` midpoints, 36 `ADDV` and 2 `NEGV`, which `PLAYONE` runs in view space each frame on integer registers of 1/256 m, flooring each midpoint ([`sod-vm.md`](../../playone-exe/sod-vm.md#vector-accumulator)); our decoder takes exact midpoints in model space.
On 42 traced draws (film ticks 4400 to 4423) an integer replay with `INTV` as `floor((cur + reg) / 2)` gives all 3,360 of `PLAYONE`'s register words, and `160 + trunc(256 x / z)`, `92 + trunc(256 y / z)` all 2,081 of its on-screen points.
Against the exact points, `PLAYONE`'s sit a mean 0.45 rows up and 0.34 columns left, 0.35 of the row from the registers' floors and 0.10 from the object's origin, floored to the same unit; in whole pixels its point lies a row above the exact one on 916 of the 2,081 and below on none, a column left on 675 and right on none.
Our decoder's midpoints are exact, so our points sit with the exact ones, below and right of `PLAYONE`'s: the track's row, and column, of § 3.
Moving our eye instead, 1 cm down and 0.5 cm farther from the track, takes the track's pixels agreeing with the capture over the 14 captured ticks 4335 to 4478 from 0.752 to 0.893 and their index agreement from 0.942 to 0.973; pitching our view 0.4 px down raises the first to 0.835, and moving the eye 2 cm along the track to 0.785.
These stand in for the floors on this one low shot and are no rule: `PLAYONE`'s view eye keeps the film's 16.16 words.
The comparison takes `PLAYONE`'s own view matrix `0x80C0` for the exact points, so it does not test whether our view angle equals it.
`[Bounded Observation]`: one shape on one shot of one film, traced on Patch #3; the switches on lavapipe.

On this shape the floors' net effect is up and left, the direction of § 5's lean, but not every floor's: the depth floor alone moves a point away from the screen centre (right, on the 1,818 of the 2,081 points that lie right of it), and a floored midpoint that `NEGV` then negates rounds the other way, so the net direction depends on the shape's ops and view.

_Source: [the railway track's points are `PLAYONE`'s floored midpoints](../../../work/2026-12/1564_railway-row/journal.md#2026-12-02-the-railway-tracks-points-are-playones-floored-midpoints)._

On `bomb` the floors lean the reproduced scenery draws mostly the same way, by less: over 442 draws of 53 shapes in two windows (film ticks 224 to 300 and 326 to 329), the 16% of the scenery draws traced whose registers the same integer replay reproduces, `PLAYONE`'s points sit a mean 0.006 to 0.080 columns left and up to 0.077 rows up of the exact ones per shape (one shape 0.001 down), and in whole pixels a column left on 142 of 7,168 points and right on none, a row up on 249 and down on none.
The fire station 1650 leans most, 0.080 columns and 0.077 rows, near the 0.1 px whole-picture shift that balances § 5's lean, the red lot 1737 0.018 and 0.024.
One view-space shift of the whole picture in 1/256 m does not stand in for them (§ Ruled out).
`[Bounded Observation]`: the reproduced scenery draws of two windows of one film; the other draws, actors and `location`'s and `ctry`'s props untested.

_Source: [the floors lean BOMB's props left and up by a few hundredths of a pixel](../../../work/2026-12/1587_rounded-midpoints/journal.md#2026-12-02-the-floors-lean-bombs-props-left-and-up-by-a-few-hundredths-of-a-pixel)._

The renderer now draws each shape's polygon vertices moved by their expected floors, in its object's register unit ([`sod-vm.md`](../../playone-exe/sod-vm.md#vector-accumulator)); on lavapipe every reference film rose, by 0.0001 (`bomb`) to 0.0029 (`balloon`), and the targeted props' frames (`bomb` 233 to 420, `location` 4335 to 4467, `ctry` 430 to 771) by 0.0003 in index agreement pooled (`ctry` 0.0001, `bomb` 0.0002, `location` 0.0008).
`[Bounded Observation]`: one sweep on lavapipe.

_Source: [each shape drawn with its own expected floors](../../../work/2026-12/1587_rounded-midpoints/journal.md#2026-12-02-each-shape-drawn-with-its-own-expected-floors)._

## Ruled out

Each entry in full is in [the Ruled out entries in full](../../../work/2026-12/distill-prop-shape-loss/journal.md#2026-12-02-the-ruled-out-entries-in-full).

* **Other depths for a sphere shape's primitives** (2026-11-27): the placement's foot, a fixed 15 m pull toward the eye, and ranking every shape with a sphere each lost frames elsewhere ([journal](../../../work/2026-11/1066_sphere-list-order/journal.md#2026-11-27-ranking-only-shapes-mostly-of-spheres-clears-every-frame-adopted)).
* **Windows straddling the edges of the shapes on `bomb`'s street 1756 as most of its loss in place** (2026-11-24): every pixel but the street's removes 11% and 26% of it on § 2.6's ranges ([journal](../../../work/2026-11/1035_bomb-street-loss/journal.md#2026-11-24-the-streets-own-pixels-own-its-loss-its-dashes-most-of-it)).
* **The stadium 613's chalk lines as most of its loss** (2026-11-24): with their band they own 16% at 2729 and 18% of its mean over 2586 to 2872 ([journal](../../../work/2026-11/1034_stadium-outlines/journal.md#2026-11-24-the-stadiums-loss-split-by-line-outline-and-fill)).
* **The `scale_index` distance cut as the cause of `bomb`'s missing far houses** (2026-11-23): keeping every object it drops draws the same picture at 1585 and 1904 ([journal](../../../work/2026-11/989_props-loss-shapes/journal.md#2026-11-23-the-bomb-far-town-is-the-level-of-detail-gate)).
* **The near branch of every `SP_1NODE`** (2026-11-23): it draws the far houses but lowers `bomb` by 0.0118 and `location` by 0.0178 ([journal](../../../work/2026-11/989_props-loss-shapes/journal.md#2026-11-23-the-bomb-far-town-is-the-level-of-detail-gate)).
* **The `SP_1NODE` gate's choice as the cause of `bomb`'s missing far houses** (2026-11-24): its stand-ins hold the houses as `OP_BLOCK`s, then undrawn ([journal](../../../work/2026-11/1032_block-stand-ins/journal.md#2026-11-24-the-far-towns-stand-ins-draw-no-op_block)).
* **In-shape paint order for canyon rock 1145 at `location` 7019** (2026-11-24): list order with `SORTON` swaps changes 20 of its 49,095 pixels ([journal](../../../work/2026-11/1030_close-shape-order/journal.md#2026-11-24-list-order-explains-the-bomb-trees-not-the-canyon-rock)).
* **Timing as the whole of the canyon run's loss** (2026-11-23): 7019 and 7317 rise by no more than 0.05 at any offset from -10 to +12; the held camera was the rest ([journal](../../../work/2026-11/989_props-loss-shapes/journal.md#2026-11-23-the-location-canyon-run-steps-late)).
* **A per-shot camera offset on `bomb`** (2026-11-24): no shot's offset follows the view slot, the eye or the lens ([journal](../../../work/2026-11/1031_bomb-world-offset/journal.md#2026-11-24-the-offset-per-shot-against-the-camera)).
* **A shape-1145 rendering defect as the cause of the lower-left near face at `location` 7019** (2026-11-28): with the held camera removed and tag 7019 paired to `render_tick = 7020`, none of 1145's 587 differing pixels is strictly interior on that frame; `SORTON` order, clipping and LOD were not exercised there and are not needed to explain it ([journal](../../../work/2026-11/1030_close-shape-order/journal.md#2026-11-28-canyon-rock-1145-at-location-7019-was-the-held-camera-plus-one-tick-pairing)).
* **A whole-frame shift or one sub-tick phase as the loss of `bomb`'s chase frames 2927 to 3059** (2026-12-02): no shift in -3..3 px adds more than 0.023 of matching pixels, and the best phase differs between frames ([journal](../../../work/2026-12/1550_prop-loss-rerank/journal.md#2026-12-02-bombs-chase-frames-lose-a-sub-pixel-registration)).
* **The span walks, the projectors' column formula or a timing phase as the cause of the column lean** (2026-12-02): the walks are symmetric about an edge and truncation mirrors about column 160, while the lean is left on both sides and holds whichever way the picture moves ([journal](../../../work/2026-12/1563_prop-edge-columns/journal.md#2026-12-02-the-column-bias-follows-the-blended-view-angles-low-bits)).
* **The look-at lerp between keyframes as the column lean** (2026-12-02): #1573's per-word blend leaves it ([journal](../../../work/2026-12/1563_prop-edge-columns/journal.md#2026-12-02-playones-per-word-blend-leaves-the-lean)).
* **Whole-tick timing as the main loss of the costliest shapes on the current tree** (2026-12-02): frames a tick either way scores better carry at most 14% of each, except `location` 525 and 996 (27%, 24%) ([journal](../../../work/2026-12/1550_prop-loss-rerank/journal.md#2026-12-02-the-props-loss-re-ranked-on-the-current-tree)).
* **A constant column offset of 0.1 or 0.15 px as the column lean** (2026-12-02): -0.1 px nears 1 to 1 on `bomb` and `location` but lowers their SSIM, and -0.15 px lowers every film ([journal](../../../work/2026-12/1577_column-lean-offset/journal.md#2026-12-02-the-column-lean-is-neither-the-fill-a-whole-picture-offset-nor-the-view-angle)).
* **The view's yaw and pitch as the column lean on `BOMB`'s traced hero shots** (2026-12-02): within 0.3 BAM of `0x80C0`'s on all 37 traced frames; `location` and `ctry` not traced ([journal](../../../work/2026-12/1577_column-lean-offset/journal.md#2026-12-02-the-column-lean-is-neither-the-fill-a-whole-picture-offset-nor-the-view-angle)).
* **A coarse view eye as `location` 1745's row** (2026-12-02): the traced view eye `0x2A68` keeps the film's 16.16 words ([journal](../../../work/2026-12/1564_railway-row/journal.md#2026-12-02-the-railway-tracks-points-are-playones-floored-midpoints)).
* **One view-space shift of every point as a stand-in for the floors** (2026-12-02): k = 0.5/256 m raises the target frames but lowers `bomb` by 0.0103 and `traintnl` by 0.0039 ([journal](../../../work/2026-12/1587_rounded-midpoints/journal.md#2026-12-02-a-view-space-shift-of-the-whole-picture-does-not-stand-in-for-the-floors)).
* **The vertex loaders' floors as the column lean** (2026-12-02): counted, props still lean 1.51, 2.55 and 1.60 to 1 on `bomb`, `ctry` and `location`; on `bomb`'s traced scenery (ticks 200 to 300) the floors move points 0.026 px left; others not traced ([journal](../../../work/2026-12/1639_loader-floors/journal.md#2026-12-02-each-vertex-drawn-with-its-loaders-floor)).
* **Our rasteriser against `PLAYONE`'s span walks as the actors' column lean on `bomb` and `location`** (2026-12-02): the walks' own rule on our corner pixels keeps it (2.09 and 2.00 to 1) ([journal](../../../work/2026-12/1577_column-lean-offset/journal.md#2026-12-02-the-column-lean-is-neither-the-fill-a-whole-picture-offset-nor-the-view-angle)).

## Open questions

In order of the loss each would explain:

1. **Why the costliest shapes' edges sit a pixel off on the current tree** (§ 3, § 5): a column lean left on props and actors that neither the span walks, the view angle nor one offset of the whole picture explains, so a per-point term.
   § 6's floors move `location` 1745's points left and up, and the reproduced `bomb` scenery draws' points left and, on all shapes but one, up; drawing each shape with its expected floors raised every film but moved the targeted props' frames by only 0.0003 in index agreement, and the loaders' floors, counted since #1639, leave it (§ Ruled out), so most of the lean is still unexplained.
   On the traced `BOMB` hero, `split.py`'s placement step (the origin, with our lift and attitude handling) moves ours a mean 0.040 px left, under half the 0.1 px that balances the lean; also open are the row, which differs by shape, and what `PLAYONE`'s truncation toward the centre leaves on `bomb` 1756's dashes (§ 2.5, § 2.6).
2. **Pages a tick or two off ours while the camera moves** ([#1033](https://github.com/neilsh/stunt-reel/issues/1033)), now under 15% of each costliest shape but `location` 525 and 996.
3. **Crossed non-planar quad `0x0204` on canyon rock 1167 at `location` 7097** (2.3, [`crossed-quad-0204.md`](crossed-quad-0204.md), [#1278](https://github.com/neilsh/stunt-reel/issues/1278)); stays by owner decision: the world path keeps the vertex-0 fan.
