---
summary: "Ranks LOCATION, BOMB and CTRY's costliest prop shapes: edges a pixel off, a column lean on props and actors, the railway's floored midpoints; BOMB's chase shots; held camera, BLOCKs."
sidebar_label: "Costliest prop shapes"
---
# Parity: The Prop Shapes That Cost LOCATION, BOMB and CTRY

* **Scope**: which prop shapes carry the `props` class of [`attribution.md`](attribution.md) on `location`, `bomb` and `ctry`, three of the five films where it is the largest class, and why each loses.
* **Sources**: § 1, § 3 and § 4: one render of each film on cloud lavapipe at `main` `f264cd5`, whose SSIM and IoU lie within 0.0000001 of `expected/lavapipe.toml` (crates `79b2b09`) on every film rendered; `mean_loss_by_shape_scored` ([`report-fields.md`](report-fields.md)), a per-frame print of it, `--retime` rescoring, each shape's pixels from the render's shape plane, `mise run frame` panels and temporary switches.
  § 2: earlier trees, as each section says (#989's ranking was on `3e53f767`).
  § 5: renders of each film on cloud lavapipe at `main` `83e580e` and `fad9ca3` (SSIM on `83e580e` equal to `expected/lavapipe.toml` to seven places), with a temporary camera switch and with #1573's camera, every edge of the index plane labelled by where the capture holds it.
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

_Source: [the props loss re-ranked on the current tree](../../work/2026-12/1550_prop-loss-rerank/journal.md#2026-12-02-the-props-loss-re-ranked-on-the-current-tree)._

## 2. The causes found on earlier trees

| Cause | Shapes then | Section | Issue |
|---|---|---|---|
| Our player held the camera through slices it moves more than 50 m in, and paired a tick behind (both fixed) | `location` canyon rocks 1145, 1164, 1179, 1162; crater 1150 at 2212 | 2.1 | [#1031](https://github.com/neilsh/stunt-reel/issues/1031), [#1163](https://github.com/neilsh/stunt-reel/issues/1163) |
| Pages a tick or two off ours while the camera moves; a row on the static opening shot | `bomb` 1648, 1650, 1737, 1654, 1754, 1756 | 2.2 | [#1033](https://github.com/neilsh/stunt-reel/issues/1033) |
| Spheres cover each other in list order (fixed); crossed quad `0x0204` (stays by owner decision) | `bomb` 542, 545; `location` 1167 at 7097 | 2.3 | [#1066](https://github.com/neilsh/stunt-reel/issues/1066), [#1278](https://github.com/neilsh/stunt-reel/issues/1278) |
| The stand-ins' `BLOCK` houses went undrawn (fixed) | `bomb` far town, 1585 and 1904 | 2.4 | [#1032](https://github.com/neilsh/stunt-reel/issues/1032) |
| One-tick phase; edges and chalk lines a pixel off | `location` 1745, 996; 613 | 2.5 | [#1033](https://github.com/neilsh/stunt-reel/issues/1033), [#1064](https://github.com/neilsh/stunt-reel/issues/1064) |
| Lane dashes, outline lines, a pixel off toward the projection centre | `bomb` 1756 | 2.6 | [#1064](https://github.com/neilsh/stunt-reel/issues/1064) |

Their per-shape figures are of the trees each section names; § 3 remeasures the shapes that still rank.

### 2.1 The camera held through far-moving slices (fixed)

`PLAYONE` interpolates a view slot across a slice whatever the distance it moves ([`timeline-and-ticks.md` § 3.2](../formats/concepts/timeline-and-ticks.md#32-director-cut-suppression)); our player held the old pose through any slice whose eye moved more than 50 m, which froze `location`'s canyon run (ticks 6713 to 7150, about 59 m a 10-tick slice) and the crater 1150 at 2201 to 2212.
Interpolating those slices raised the 64 scored frames from 6700 to 7400 from 0.8312 to 0.9421 and 2212 from 0.6201 to 0.8698 (GPU, `bc166452`); pairing each page by `slot_clock - slot_ticks + 1` ([#1163](https://github.com/neilsh/stunt-reel/issues/1163)) then removed the strip of canyon rock 1145 left at 7019 (§ 2.3).
`[Bounded Observation]`: one render of each variant; the old cut code is gone, so the held pose itself is not observed.

_Source: [the held camera, as § 2.1 held it](../../work/2026-12/distill-prop-shape-loss/journal.md#2026-12-02-the-held-camera-as--21-held-it)._

### 2.2 The frame is off on the opening shot and while the camera moves

`bomb`'s buildings and lots 1648, 1650, 1737 and 1654 are drawn in the capture's colours (0.89 to 0.95 of their pixels in place at the ticks examined), so their loss sits at their edges; the offset follows no camera input as a per-shot rule ([`framing-and-actors.md` § 4](framing-and-actors.md#4-background-misregistration-is-neither-one-time-offset-nor-one-page-shift)).
On the static opening shots (ticks 12 to 420) the props sit a row low below the projection centre and level or a row high above it, as truncating toward the centre would place them (drawn since [#1064](https://github.com/neilsh/stunt-reel/issues/1064), not remeasured here), and the sky's band edges a row low.
The frames 2 to 4 px off (2961, 3191, 3268) are where the camera turns or moves fast, and a render tick or two either way matches them about as well as a page shift does ([#1033](https://github.com/neilsh/stunt-reel/issues/1033)).

_Source: [the opening shot and moving-camera offset, as § 2.2 held it](../../work/2026-12/distill-prop-shape-loss/journal.md#2026-12-02-the-opening-shot-and-moving-camera-offset-as--22-held-it)._

### 2.3 In-shape cover order, canyon camera pairing, and crossed-quad triangulation

`PLAYONE` paints a shape's polygons in display-list order ([`render-model.md`](render-model.md) § 2), its `SORTON` branches in the order their facing flag picks ([`sod-vm-execution.md`](../playone-exe/sod-vm-execution.md) § 8.6).

* **The `bomb` autumn trees 542 and 545** lose to list order: each later `SPHERE` covers the earlier ones and the trunk whatever its depth.
  A CPU painter in that order, checked against a CPU z-buffer that reproduces our render (within 0.022 on the same discs), carries the capture's index on 0.85 to 0.91 of the trees' pixels at ticks 2080 and 2300, against 0.59 to 0.69 for our render (`[Bounded Observation]`: two trees at two ticks of one film).
  The renderer draws a shape whose display-list places are at least a tenth spheres in list order since [#1066](https://github.com/neilsh/stunt-reel/issues/1066) ([ADR 0056](../../docs/adr/0056-sphere-shapes-are-drawn-in-list-order.md)), which raised `bomb` by 0.0027 SSIM on lavapipe.
  Our VM still runs a `SORTON`'s inline branch first; branches in facing order fixed `intro` 2718's propeller in a prototype but lowered every film (`land` by 0.0028).
* **The canyon rock 1145 at `location` 7019** was the held camera (§ 2.1) and one-tick pairing, not paint order: on that one frame (RTX 4070 GPU at `e86905ac`), with both fixed, its index agreement was 0.9876, its 587 differing pixels each at most 1 px from an index edge, and across the 69 captured frames in `6700..7450` its worst mismatch is 717 of 50,109 pixels.
  `[Established]`, static: it sits at `SP_LEAF` `(4864, 0, -5376)` under four `SP_1NODE` ancestors, and `MODEL_0479` carries no cut-out or `BZLT`; at `render_tick = 7020` each ancestor's halved view-axis depth sits far below its threshold, so each gate keeps the near branch (`[Bounded Observation]`, [`lod.md` § 1.1 and § 2.2](../playone-exe/lod.md#11-it-is-the-sp_1node-handler-and-obj-is-a-far-stand-in)).
* **Canyon rock 1167 at `location` 7097**: crossed non-planar quad `0x0204` draws a wedge over the canyon floor and wall, and stays on the world path's vertex-0 fan by the owner's decision of 2026-11-28 ([`crossed-quad-0204.md`](crossed-quad-0204.md), [#1278](https://github.com/neilsh/stunt-reel/issues/1278)).

_Source: [in-shape cover order and the canyon rock, as § 2.3 held it](../../work/2026-12/distill-prop-shape-loss/journal.md#2026-12-02-in-shape-cover-order-and-the-canyon-rock-as--23-held-it)._

### 2.4 The far town drew no houses (fixed)

At `bomb` 1585 and 1904 the capture draws the distant town's houses where ours drew lots, roads and trees.
At 1904 the gate ([`lod.md`](../playone-exe/lod.md)) draws the town's city-block stand-ins (`0x0669`, `0x066B`, `0x066E` among them), `SP_1NODE`s of `splitdist` 100 between 222 and 468 m of view depth, which hold the houses as `OP_BLOCK`s beside the trees; `vm.rs` drew no `BLOCK`, so the stand-ins drew trees alone.
Drawn as cubes, the blocks showed red and white houses where the capture does, so the gate is not shown wrong.
The renderer draws each as `PLAYONE`'s screen square ([`sod-vm-generators.md` § 8.8](../playone-exe/sod-vm-generators.md#op_block-the-screen-square)), which raised the far-town ticks `bomb` 1574..1915 by 0.0118 SSIM over a cube.

_Source: [the far town's houses, as § 2.4 held it](../../work/2026-12/distill-prop-shape-loss/journal.md#2026-12-02-the-far-towns-houses-as--24-held-it)._

### 2.5 One-tick phase and lines

On `location` at `3e53f767` (lavapipe) the railway track 1745 scored higher one tick later over ticks 4330 to 4470 and the town lots 996 one tick earlier over 2040 to 2140; over the film a one-tick offset helped frames both ways while offset 0 kept the best mean ([#1033](https://github.com/neilsh/stunt-reel/issues/1033)).
The stadium 613 is drawn in place, and its loss sits at its edges, not its chalk lines alone: giving the capture our index (the capture-side oracle of [`probes.md` § 7](probes.md#7-no-rebuild-experiments-on-the-capture)) on its `ZLINETO` chalk and outline lines ([`sod-vm-lines-spans.md` § 8.11](../playone-exe/sod-vm-lines-spans.md#811-polygon-spans-include-both-ends)) and the band beside them removes 54% of its loss at 2729 and 60% of its mean over the 27 frames it loses on, the chalk and its band alone 16% and 18%.
The chalk lines are a pixel off rather than missing (958 of the 1,003 differing chalk pixels have the capture's line a pixel away), and on lines and outlines the capture's pixel lies mostly a pixel toward the projection centre ([`sod-vm-lines-spans.md` § 8.14](../playone-exe/sod-vm-lines-spans.md#814-projected-points-are-truncated-toward-the-centre)).
#1027's prototype of that truncation cut 613's loss by 39% at 2729 and 29% over the 27 frames, and its index disagreement from 8.9% to 5.9%, though it raised the outline pixels' own from 17.1% to 23.2%; the rule is drawn since #1064 in another form, and these losses were not remeasured on it.
`[Bounded Observation]`, for 613: one film's 27 frames on the GPU.

_Source: [one-tick phase and the stadium's lines, as § 2.5 held it](../../work/2026-12/distill-prop-shape-loss/journal.md#2026-12-02-one-tick-phase-and-the-stadiums-lines-as--25-held-it)._

### 2.6 The street's dashes are drawn a pixel off

On canonical lavapipe at `3e53f767`, about 88% of `bomb` 1756's loss fell on ticks 2036 to 2740 and 3312 to 3477, where the street is drawn in place with 0.95 to 0.98 of its pixels in the capture's colour; the opening shot held 7% and the cut at 3302 4%.
On the GPU at `4d5c01b0` (1756's film mean there rounds to the lavapipe figure), its loss on those ranges is its own lane dashes: given our index, the dash pixels where the capture and we swap the dash grey (index 52) and the street grey (14), 1.6% of its pixels, remove 74% and 48% of its loss on the two ranges, its neighbours' pixels 11% and 26%, so [#1035](https://github.com/neilsh/stunt-reel/issues/1035)'s straddling windows hold for that part only.
The dashes are outline lines: every line pixel of 1756 comes from the world's outline line list ([`sod-vm-lines-spans.md` § 8.11](../playone-exe/sod-vm-lines-spans.md#811-polygon-spans-include-both-ends)), and the capture's dash lies mostly a row higher, toward the projection centre (7,374 pixels against 496 below the centre), and a column to the right on both sides of the centre.
#1027's truncation prototype cut 1756's loss by 37% and 22%; the rule is drawn since #1064 in another form, not remeasured here, and the horizontal offset is open with [`sod-vm-lines-spans.md` § 10](../playone-exe/sod-vm-lines-spans.md#10-open-questions).
`[Bounded Observation]`: one film's 81 scored frames on those ranges.

_Source: [the street's dashes, as § 2.6 held it](../../work/2026-12/distill-prop-shape-loss/journal.md#2026-12-02-the-streets-dashes-as--26-held-it)._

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
  On its 12 costliest frames `ctry` 926 differs on only 0.7% of its own pixels, so its loss lies mostly in windows it shares with other pixels; on 2026-11-21 those were the actors' ([`attribution.md` § 2](attribution.md#2-current-breakdown)), not remeasured here.
* **`location` 1745**, the railway track the camera rides along at 4335 to 4467, differs on 26.4% of its pixels on its 12 costliest frames, mostly with the capture's edge a row up (22,880 against 1,416); § 6 finds why.

_Source: [the props loss re-ranked on the current tree](../../work/2026-12/1550_prop-loss-rerank/journal.md#2026-12-02-the-props-loss-re-ranked-on-the-current-tree)._

## 4. BOMB's chase frames lose a sub-pixel registration

`bomb` 2927, 2971, 3015 and 3059, among the film's lowest scored frames (0.812 to 0.868), score far worse a tick either way in the 2026-12-01 worst-frame survey (2971: 0.576 and 0.619 against 0.812; 2927: 0.538 and 0.587 against 0.868), so their picture moves fast.
`props` is most of their loss (2971: 0.1664 of 0.1876), led on all four by the red road 1754, whose differing pixels there are 99% near-misses with the capture's road a row lower than ours.
No whole-frame shift in -3..3 px recovers them (the best adds 0 to 0.023 of matching pixels), and per region the best shift differs.
Rendering a fraction of a tick off the paired tick lowers every frame at a quarter tick either way; at finer steps 2927 peaks at +0.10 tick (matching pixels 0.9192 to 0.9455), 2971 rises to +0.15 (0.9040 to 0.9155, its peak between +0.15 and +0.25 not located), 3015 spreads 0.0066 with its best at +0.05, and 3059 is best at -0.05 to 0.
Over `bomb`'s moving frames the mean SSIM is 0.9248 on a slice's keyframe and 0.9359, 0.9229, 0.9172 and 0.9136 by quarter of the slice; the keyframe figure rests on 3 frames, too few to compare, so our interpolation within a slice is neither shown to cost nor ruled out.
Clearing the low 4 bits of every angle word at the slice keyframes ([#1553](https://github.com/neilsh/stunt-reel/issues/1553)) raises 2927 by 0.0234 and lowers the other three by 0.0103 to 0.0120, while blending each word first (#1556) raises 2927 by 0.0233 and 2961 by 0.0876.
_Source: [the view's words blended per word, then through the 12-bit lookup](../../work/2026-12/1556_camera-per-word/journal.md#2026-12-02-the-views-words-blended-per-word-then-through-the-12-bit-lookup)._

_Source: [BOMB's chase frames lose a sub-pixel registration](../../work/2026-12/1550_prop-loss-rerank/journal.md#2026-12-02-bombs-chase-frames-lose-a-sub-pixel-registration)._

## 5. A column lean on props and actors, left by the camera blend

On `main` `fad9ca3`, prop edges whose capture edge lies a column left outnumber those a column right 1.61, 2.69 and 1.70 to 1 on `bomb`, `ctry` and `location`, actor edges 1.94, 2.02 and 2.13.
On `83e580e`, before #1573, it leaned left on both sides of column 160 and whichever way the picture moved (`bomb` 2.71, 1.97 and 1.79 to 1 where content moves left, right or barely), more on moving frames than still ones; the fire station 1650's opening-shot figures of § 3 (on `f264cd5`, before #1553) fell to 1.2% of its pixels, 396 near-misses left against 96 right.
`PLAYONE`'s span walks cannot make it: along shallow edges they widen a polygon on both sides alike, along steep ones they take the nearest column ([`sod-vm-lines-spans.md` § 8.12](../playone-exe/sod-vm-lines-spans.md#812-back-faces-the-span-test)).
A temporary switch that blends angle words from our look direction and clears their low 4 bits balanced it, by turning the view about half a 12-bit step one way, and lowered `location` and `ctry`; [#1573](https://github.com/neilsh/stunt-reel/pull/1573)'s blend of the slot's own words ([#1556](https://github.com/neilsh/stunt-reel/issues/1556)) leaves it.
It is not the actors' fill, not the view's yaw and pitch on `BOMB`'s traced hero shots, and not a whole-picture column shift of 0.1 or 0.15 px (§ Ruled out); what is left, by elimination and untested, is a per-point term (§ 6, § Open questions).
`[Bounded Observation]`: one render of each film and variant on lavapipe; the view on one traced shape of one film.

_Source: [the column lean on `83e580e`](../../work/2026-12/distill-prop-shape-loss/journal.md#2026-12-02-the-column-lean-on-83e580e-as--5-held-it), [`PLAYONE`'s per-word blend leaves the lean](../../work/2026-12/1563_prop-edge-columns/journal.md#2026-12-02-playones-per-word-blend-leaves-the-lean), [the column lean is neither the fill, a whole-picture offset nor the view angle](../../work/2026-12/1577_column-lean-offset/journal.md#2026-12-02-the-column-lean-is-neither-the-fill-a-whole-picture-offset-nor-the-view-angle)._

## 6. The railway track's points are `PLAYONE`'s floored midpoints

`location`'s railway track 1745 (shape `0x06D1`) builds its 80 points from an `OP_IPG` cube by 52 `INTV` midpoints, 36 `ADDV` and 2 `NEGV`, which `PLAYONE` runs in view space each frame on integer registers of 1/256 m, flooring each midpoint ([`sod-vm-execution.md` § 8.2](../playone-exe/sod-vm-execution.md#82-vector-accumulator)); our decoder takes exact midpoints in model space.
On 42 traced draws (film ticks 4400 to 4423) an integer replay with `INTV` as `floor((cur + reg) / 2)` gives all 3,360 of `PLAYONE`'s register words, and `160 + trunc(256 x / z)`, `92 + trunc(256 y / z)` all 2,081 of its on-screen points.
Against the exact points, `PLAYONE`'s sit a mean 0.45 rows up and 0.34 columns left, 0.35 of the row from the registers' floors and 0.10 from the object's origin, floored to the same unit; in whole pixels its point lies a row above the exact one on 916 of the 2,081 and below on none, a column left on 675 and right on none.
Our decoder's midpoints are exact, so our points sit with the exact ones, below and right of `PLAYONE`'s: the track's row, and column, of § 3.
Moving our eye instead, 1 cm down and 0.5 cm farther from the track, takes the track's pixels agreeing with the capture over the 14 captured ticks 4335 to 4478 from 0.752 to 0.893 and their index agreement from 0.942 to 0.973; pitching our view 0.4 px down raises the first to 0.835, and moving the eye 2 cm along the track to 0.785.
These stand in for the floors on this one low shot and are no rule: `PLAYONE`'s view eye keeps the film's 16.16 words.
The comparison takes `PLAYONE`'s own view matrix `0x80C0` for the exact points, so it does not test whether our view angle equals it.
`[Bounded Observation]`: one shape on one shot of one film, traced on Patch #3; the switches on lavapipe.

On this shape the floors' net effect is up and left, the direction of § 5's lean, but not every floor's: the depth floor alone moves a point away from the screen centre (right, on the 1,818 of the 2,081 points that lie right of it), and a floored midpoint that `NEGV` then negates rounds the other way, so the net direction depends on the shape's ops and view.

_Source: [the railway track's points are `PLAYONE`'s floored midpoints](../../work/2026-12/1564_railway-row/journal.md#2026-12-02-the-railway-tracks-points-are-playones-floored-midpoints)._

On `bomb` the floors lean the reproduced scenery draws mostly the same way, by less: over 442 draws of 53 shapes in two windows (film ticks 224 to 300 and 326 to 329), the 16% of the scenery draws traced whose registers the same integer replay reproduces, `PLAYONE`'s points sit a mean 0.006 to 0.080 columns left and up to 0.077 rows up of the exact ones per shape (one shape 0.001 down), and in whole pixels a column left on 142 of 7,168 points and right on none, a row up on 249 and down on none.
The fire station 1650 leans most, 0.080 columns and 0.077 rows, near the 0.1 px whole-picture shift that balances § 5's lean, the red lot 1737 0.018 and 0.024.
One view-space shift of the whole picture in 1/256 m does not stand in for them (§ Ruled out).
`[Bounded Observation]`: the reproduced scenery draws of two windows of one film; the other draws, actors and `location`'s and `ctry`'s props untested.

_Source: [the floors lean BOMB's props left and up by a few hundredths of a pixel](../../work/2026-12/1587_rounded-midpoints/journal.md#2026-12-02-the-floors-lean-bombs-props-left-and-up-by-a-few-hundredths-of-a-pixel)._

The renderer now draws each shape's polygon vertices moved by their expected floors, in its object's register unit ([`sod-vm-execution.md` § 8.2](../playone-exe/sod-vm-execution.md#82-vector-accumulator)); on lavapipe every reference film rose, by 0.0001 (`bomb`) to 0.0029 (`balloon`), and the targeted props' frames (`bomb` 233 to 420, `location` 4335 to 4467, `ctry` 430 to 771) by 0.0003 in index agreement pooled (`ctry` 0.0001, `bomb` 0.0002, `location` 0.0008).
`[Bounded Observation]`: one sweep on lavapipe.

_Source: [each shape drawn with its own expected floors](../../work/2026-12/1587_rounded-midpoints/journal.md#2026-12-02-each-shape-drawn-with-its-own-expected-floors)._

## Ruled out

Each line's evidence, in full, is in [the Ruled out entries as the note held them](../../work/2026-12/distill-prop-shape-loss/journal.md#2026-12-02-the-ruled-out-entries-as-the-note-held-them), with its source entry.

* **Windows straddling the edges of `bomb`'s street 1756 as most of its loss in place** (2026-11-24): every pixel but the street's removes 11% and 26% of it (§ 2.6).
* **The stadium 613's chalk lines as most of its loss** (2026-11-24): with their band they own 16% at `location` 2729 and 18% of its mean (§ 2.5).
* **The `scale_index` distance cut as the cause of `bomb`'s missing far houses** (2026-11-23): keeping every object it drops draws the same picture at 1585 and 1904.
* **The near branch of every `SP_1NODE`** (2026-11-23): it draws the far houses but lowers `bomb` by 0.0118 and `location` by 0.0178.
* **The `SP_1NODE` gate's choice as the cause of `bomb`'s missing far houses** (2026-11-24): its stand-ins hold the houses as `OP_BLOCK`s, which `vm.rs` did not draw (§ 2.4).
* **Other depths for `bomb`'s list-ordered trees** (2026-11-26 to 27): the placement's foot, a fixed 15 m pull toward the eye, and ranking every shape with a sphere each lost frames elsewhere ([the causes of its falls](../../work/2026-11/1066_sphere-list-order/journal.md#2026-11-26-the-location-falls-are-ground-covering-flattened-canopies-intro-2718-is-the-aircrafts-sort-order), [the adopted form](../../work/2026-11/1066_sphere-list-order/journal.md#2026-11-27-ranking-only-shapes-mostly-of-spheres-clears-every-frame-adopted)).
* **In-shape paint order for the canyon rock 1145 at `location` 7019** (2026-11-24): list order with `SORTON` swaps changes 20 of its 49,095 pixels.
* **Timing as the whole of the canyon run's loss** (2026-11-23): 7019 and 7317 rise by no more than 0.05 at any offset from -10 to +12; the held camera (§ 2.1) was the rest.
* **A per-shot camera offset on `bomb`** (2026-11-24): no shot's offset follows the view slot, the eye or the lens.
* **A shape-1145 rendering defect at `location` 7019** (2026-11-28): with the held camera and pairing fixed, 1145 differs only on edge-adjacent pixels (§ 2.3); `SORTON` branch order, clipping and LOD were not exercised and are not needed there.
* **A whole-frame shift or one sub-tick phase as the loss of `bomb`'s chase frames 2927 to 3059** (2026-12-02): no shift in -3..3 px adds more than 0.023 of matching pixels, and the best phase differs between frames (§ 4).
* **The span walks, the projectors' column formula or a timing phase as the column lean** (2026-12-02): the walks are symmetric about an edge, truncation mirrors about column 160, and the lean holds whichever way the picture moves (§ 5).
* **The look-at lerp between keyframes as the column lean** (2026-12-02): #1573's per-word blend leaves it (§ 5).
* **Whole-tick timing as the main loss of the costliest shapes on the current tree** (2026-12-02): it carries at most 14% of each but `location` 525 and 996 (§ 3).
* **A constant column offset of 0.1 or 0.15 px as the column lean** (2026-12-02): -0.1 px brings it toward 1 to 1 on `bomb` and `location` but lowers their SSIM by 0.0007 and 0.0012 on `fad9ca3`, and -0.15 px lowers every film.
* **The view's yaw and pitch as the column lean on `BOMB`'s traced hero shots** (2026-12-02): on `fad9ca3` they lie within 0.3 BAM of `0x80C0`'s on all 37 traced frames; `location` and `ctry` were not traced.
* **A coarse view eye as `location` 1745's row** (2026-12-02): truncating ours to 1/64 m raises the track's agreement, but the traced view eye `0x2A68` keeps the film's 16.16 words (§ 6).
* **One view-space shift of every point, k/256 m left, up and nearer, as a stand-in for the floors** (2026-12-02): at k = 0.5 the target frames rise but `bomb` falls by 0.0103 and `traintnl` by 0.0039, and k = 1 and 2 lower `bomb` and `traintnl` more.
* **Our rasteriser against `PLAYONE`'s span walks as the actors' column lean on `bomb` and `location`** (2026-12-02): the walks' own rule on our corner pixels keeps it (2.09 and 2.00 to 1).

## Open questions

In order of the loss each would explain:

1. **Why the costliest shapes' edges sit a pixel off on the current tree** (§ 3, § 5): a column lean left on props and actors that neither the span walks, the view angle nor one offset of the whole picture explains, so a per-point term.
   § 6's floors move `location` 1745's points left and up, and the reproduced `bomb` scenery draws' points left and, on all shapes but one, up; drawing each shape with its expected floors raised every film but moved the targeted props' frames by only 0.0003 in index agreement, so most of the lean is still unexplained, and the loaders' own floors, left out, are the next term.
   On the traced `BOMB` hero, `split.py`'s placement step (the origin, with our lift and attitude handling) moves ours a mean 0.040 px left, under half the 0.1 px that balances the lean; also open are the row, which differs by shape, and what `PLAYONE`'s truncation toward the centre leaves on `bomb` 1756's dashes (§ 2.5, § 2.6).
2. **Pages a tick or two off ours while the camera moves** ([#1033](https://github.com/neilsh/stunt-reel/issues/1033)), now under 15% of each costliest shape but `location` 525 and 996.
3. **Crossed non-planar quad `0x0204` on canyon rock 1167 at `location` 7097** (2.3, [`crossed-quad-0204.md`](crossed-quad-0204.md), [#1278](https://github.com/neilsh/stunt-reel/issues/1278)); stays by owner decision: the world path keeps the vertex-0 fan.
