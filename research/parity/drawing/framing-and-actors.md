---
summary: "Camera and projection corrections against the capture (256 px projection adopted), the `location` rotor's arm, background misregistration, and fast camera turns per word."
---

# Parity: Framing and Camera

`[Bounded Observation]`: `CTRY.FLM` (114 scored frames) and `INTRO.FLM` (209), `mean_ssim_scored`.
Covers every camera, projection and actor-tick correction tried against the capture.
The hero aircraft residual they point at is split by subject: [`hero-aircraft-placement.md`](../aircraft/hero-aircraft-placement.md) (position and body), [`hero-aircraft-orientation.md`](../aircraft/hero-aircraft-orientation.md) and [`hero-shadow.md`](../aircraft/hero-shadow.md).
Method: [`method.md`](../measurement/method.md); score history: journal entries, and before them the [parity log](../../../work/2026-10/parity-log/log.md); where the rest of the loss sits: [`attribution.md`](../surveys/attribution.md).

## 2. Projection: square raster pixels, focal length 256 (adopted)

`[Supported Inference]`, 2026-11-02.
`PLAYONE.EXE` projects with square pixels on the 320 x 200 raster and a focal length of 256 raster pixels at the default lens, so horizontal and vertical focal lengths are equal; the CRT's 1.2x vertical stretch comes after projection.
We had projected at 4:3 with a 45 degree vertical field of view: 241.4 px vertically and 289.7 px horizontally.
The vertical field of view is now `2 * atan(100 / 256)` = 42.67 degrees ([`PLAYONE_FOV_Y_DEGREES`](../../../crates/stunt-core/src/contracts/trajectory.rs)) at aspect 320 / 200 ([`MODE13H_PROJECTION_ASPECT`](../../../crates/stunt-render/src/camera.rs)). 256 matches the `x 256` screen slopes `0x22A0`/`0x22A2` ([`lod.md`](../../playone-exe/lod.md)), but the rule itself has not been read from the disassembly.

* **Horizon probe.**
  The sky/ground boundary was fitted column by column in every scored frame where it is visible: 49 CTRY and 23 INTRO frames.
  In the rest, mountains or framing hide it.
  The probe then compared that boundary with ours at the same tick.
  Capture minus ours at column 160 was -8.4 px (CTRY slot 3), -4.9 (CTRY slot 2), -5.0 (INTRO slot 2) and -10.8 (INTRO slot 4, eye at 500 m).
  It follows the camera's pitch (R² 0.94) and not its altitude (R² 0.10, coefficient about 0), heading or roll.
  The capture's horizon slope is -1.006 tan(roll) against our -0.833 tan(roll), which is the 4:3 pixel aspect.
  A projection fit to the capture's horizon gives `fy` 256 and centre row 91.9, against the live `0x41CA` = 92, with an rms error of 0.39 px.
  Composing the three angles in any other order fits worse (0.71 and 1.31 px), so our Euler order and roll sign stand.
  PLAYONE's horizon sits at infinity.
  Ours is the edge of finite ground, about 5 px low at a 500 m eye height, which is about half of the INTRO slot 4 offset and is still open.
* **Sweep** (`DBG_PROJ_X`, `DBG_PROJ_Y` scaling our focal lengths; `DBG_CAM_PITCH` in degrees).
  Square 256 px (x 0.884, y 1.0605) scored 0.8274 / 0.7155 against 0.7843 / 0.6902.
  Each scale alone gave about half the gain: x 0.884 alone 0.7986 / 0.7068, y 1.0605 alone 0.7934 / 0.6893.
  Moving either scale by about 3% scored lower on both films.
  The fit also suggested a -0.9 degree pitch offset, but every offset tried (-0.9, -0.4, +0.4, +0.9 degrees) cost 0.02 to 0.05, so none was adopted.
  Adopted at 0.8291 / 0.7154, IoU 0.9897 / 0.9712.

This is why the eye-height sweeps below found no consistent answer: a height offset was partly compensating for a projection error that changes with pitch, so its best value depended on the shot.

## 3. `location`: the rotor's arm, solid on every tick until the page's words chose it

`[Established]` that the black trapezoid over `location`'s foreground at ticks 717 to 903 is the solid-blade arm of shape `0x3E57`'s main rotor in its rest pose, by the shape's stream and a render that takes the other arm; the live bank read behind the `PLAYONE` rule below is `[Bounded Observation]`, one film, run with a `.ALL` that differs from the reference capture's ([#504](https://github.com/neilsh/stunt-reel/issues/504)).
The rotor's angle (`ROTY` on bank `0x14`) and its arm (`BVGT` on bank `0x12`) both come from the angle bank ([`angle-bank.md`](../../playone-exe/angle-bank.md) § 4), whose words our VM read as 0 for both until [#271](https://github.com/neilsh/stunt-reel/issues/271): the angle stayed at 0, the blades pointing at the camera.
The rotor now turns by bank `0x14` ([`sod-vm-generators.md`](../../playone-exe/sod-vm-generators.md#model-frame-cube-corners-and-op_vectors)), and `BVGT` reads the bank word and records its operand in `DecodeRecord::bank_operands` ([#624](https://github.com/neilsh/stunt-reel/issues/624)), while `PREVIOUS_FRAME_TICKS = 0` keeps word `0x12` at 0 at bank span 0, so the solid blades draw on every tick of a page without previous-frame words; since #1353 a span-1 page takes word `0x12` over the tick before (below).
`PLAYONE` spins the rotor and draws line blades whenever var 10 moved by 16 or more since its previous frame.
The trapezoid persists after #495 (`location` at its expected score).

The capture agrees: rows 100 to 184 hold 63 to 69 index-0 pixels at ticks 826, 848, 859, 870 and 892, and large index-0 and index-23 shapes at 837 (7,454 pixels of index 0, 197 of 23) and 881 (4,785 and 201), whose counts differ from each other and, in the capture-beside-render panels of `mise run frame` at those ticks (journal), whose silhouettes differ from our trapezoid.
`[Bounded Observation]` (#1167) that they are the solid blades: #1167's arm table labels both solid, its pixel count and forced-arm render check agreeing ([`angle-bank.md`](../../playone-exe/angle-bank.md#41-the-arm-the-reference-recording-draws) § 4.1).
Not wrong geometry: with `BVGT` forced to branch, our render draws short lines and no trapezoid.

So at 837 and 881 word `0x12` was below `0x0FA0` at the composing call, var 10 having moved by less than 16 since the call before ([`angle-bank.md`](../../playone-exe/angle-bank.md) § 4's `[Established]` `BVGT` handler); which pass composed each page is `[Hypothesis]`.
Under DOSBox-X every frame from 836 to 901 took the line arm, but under the capture harness drawn frames there are 0 ticks apart in 81% of the measured frames with var 10 moving and 1 tick in the rest ([`angle-bank.md`](../../playone-exe/angle-bank.md) § 2), so most frames see no change of var 10.
Since #693 our render takes word `0x14` from this frame's var 10 (`PREVIOUS_FRAME_TICKS` = 0), which turned the blades at 881 near the capture's shape.
Since [#1353](https://github.com/neilsh/stunt-reel/issues/1353) a page's words choose the arm (below).

`[Bounded Observation]` (#1167, one recording, Windows lavapipe): the film-only spacing rule tried, word `0x12` one tick back, was not adopted.
On `location`'s full-rate recording 837 and 881 are solid and 1035 is line, and the arm of each picture follows the slot pass that composed it, which the film tick does not name ([`angle-bank.md`](../../playone-exe/angle-bank.md#41-the-arm-the-reference-recording-draws) § 4.1).
Word `0x12` taken one tick back would raise `location` by +0.0012414, under the one-film bar, with six pages in #1167's target ranges falling by more than the 0.025 per-frame guard, so it was not adopted; the page's words pick the arm better (+0.0028745 estimated with the previous emulated frame's words).
_Source: [what each arm rule would score](../../../work/2026-11/1167_rotor-arm/journal.md#2026-11-29-what-each-arm-rule-would-score-on-locations-pinned-pages)._

`[Bounded Observation]` (#1353, one recording, Windows lavapipe): drawn with the arm its slot words and the previous emulated frame's name, a page's render tick at bank span 1 takes word `0x12` over the tick before ([`angle-bank.md`](../../playone-exe/angle-bank.md#41-the-arm-the-reference-recording-draws) § 4.1), and `location` rises by +0.0028714 with no scored frame falling by more than 0.025 and no target frame falling.
The largest fall is 507 (-0.0210), one of four line pages #1167's table labels solid; the largest rise is 903 (+0.1477).
_Source: [LOCATION drawn with the arm its words name](../../../work/2026-11/1353_rotor-arm-per-page/journal.md#2026-11-29-location-drawn-with-the-arm-its-words-name-rises-by-00028714)._

Since [#1726](https://github.com/neilsh/stunt-reel/issues/1726) a page #1679 labelled draws its labelled arm instead (`research/parity/arm-labels.toml`, [`angle-bank.md`](../../playone-exe/angle-bank.md#41-the-arm-the-reference-recording-draws) § 4.1), the rotor's and the propellers' of `traintnl` and `intro` alike: `location` +0.0015597, `traintnl` +0.0008276 and `intro` +0.0016768 on the canonical lavapipe (`[Bounded Observation]`).
_Source: [drawing the labelled arms](../../../work/2026-12/1726_rotor-arm-labels/journal.md#2026-12-03-drawing-the-labelled-arms)._

_Source: [the trapezoid is the rotor's slow arm at rest](../../../work/2026-11/504_rotor-trapezoid/journal.md#2026-11-16-the-trapezoid-is-the-rotors-slow-arm-at-rest); [OP_BVGT reads the angle bank](../../../work/2026-11/624_sod-bvgt-angle-bank/journal.md#2026-11-19-op_bvgt-reads-bankwordvar-at-draw-time-and-location-rescores-unchanged)._

## 4. Background misregistration is neither one time offset nor one page shift

`[Bounded Observation]`, 2026-12-02, the twelve readout ticks of each of the seven reference films (84), canonical lavapipe render of `fc49d38`, `parity_probe.py register` ([`probes.md` § 11](../measurement/probes.md#11-backdrop-registration-register)), each captured tick paired with the page ADR 0057 dates it to ([#1638](https://github.com/neilsh/stunt-reel/issues/1638)).
The error readout's `background-misregistration` grade rises under both a planted frame advance and a planted page shift, so the grade alone cannot say which one our render has.
Searching render ticks `t - 4` to `t + 4` and page shifts up to 6 px on our backdrop's edge pixels (sky, ocean and terrain away from props and actors) gives, per film, with the 2026-11-23 counts (GPU render of `3e53f767`, ticks paired by tag, [#990](https://github.com/neilsh/stunt-reel/issues/990)) in brackets:

| Film | Ticks compared | Neither (both gains under 0.02) | Time wins | Page wins | Tie |
|---|---|---|---|---|---|
| ctry | 11 | 11 (7) | 0 (1) | 0 (3) | 0 (0) |
| intro | 9 | 6 (4) | 1 (2) | 1 (2) | 1 (1) |
| land | 9 | 9 (4) | 0 (3) | 0 (1) | 0 (1) |
| balloon | 10 | 9 (5) | 0 (0) | 1 (5) | 0 (0) |
| traintnl | 8 | 8 (3) | 0 (0) | 0 (2) | 0 (3) |
| bomb | 11 | 10 (7) | 0 (0) | 1 (3) | 0 (1) |
| location | 11 | 10 (10) | 1 (0) | 0 (1) | 0 (0) |

On current `main` 53 of the 69 ticks agree at 0.95 or more as rendered (16 on 2026-11-23) and 6 sit below 0.90 (41); BOMB 2850 and LOCATION 5611, the 2026-11-22 baseline's two grade 2+ `neither` ticks, agree at 1.000.
Only 3 of the 63 `neither` ticks sit below 0.90 (LAND 584 0.870, BALLOON 1068 0.883, LOCATION 3972 0.892), where no single time offset or page shift gains 0.02.
The six ticks a move helps share no sign: INTRO 3125 ties a page shift of `dx` -5, `dy` -3 (+0.112) with a render tick 2 on (+0.101), INTRO 3477 takes `dx` +2, `dy` -1 (+0.145), BALLOON 441 and BOMB 331 a column (+0.027, +0.020), INTRO 1002 a tick back (+0.020) and LOCATION 3422 two on (+0.042).
With props, 79 of 81 ticks gain from neither; INTRO 1355 takes a page shift of `dx` +4, `dy` -4 (+0.216) and TRAINTNL 1013 a column (+0.108).
_Source: [a page shift no longer wins the one-row-low shift](../../../work/2026-12/1638_backdrop-row-shift/journal.md#2026-12-02-a-page-shift-no-longer-wins-the-one-row-low-shift-on-the-readout-ticks)._

On 2026-11-23 `neither` held 40 of the 69 ticks, 14 of them below 0.90, and two parts recurred:

* **A one-row vertical shift, ours low, no longer won by a page shift on current `main`.**
  On 13 of the 23 ticks a page shift helped on 2026-11-23, the capture's edges sat one row above ours; 3 sat one row below, and the horizontal shift had no common sign.
  On current `main` a page shift wins or ties on 4 ticks, `dy` -1 on one (INTRO 3477), and with props on 2, against 23 with `dy` -1 on 12 on 2026-11-23.
  The run does not separate which change ended the page-shift wins: the renderer draws vertices truncated toward the projection centre as `PLAYONE` does ([`sod-vm-spans.md`](../../playone-exe/sod-vm-spans.md#projected-points-are-truncated-toward-the-centre), since [#1064](https://github.com/neilsh/stunt-reel/issues/1064)), #1553 and #1556 changed how the camera's angles are computed, [ADR 0057](../../../docs/adr/0057-a-captured-page-is-paired-by-the-slot-pass-before-the-one-that-drew-it.md) changed the pairing, and the render moved from the GPU to lavapipe.
  Per half of the frame (`parity_probe.py edges`, which applies no pad, on the 84 ticks plus LAND 540 and BOMB 2971), the vertical four-neighbours where the capture shows our index lie away from the centre on both halves for the backdrop (0.61 above, 0.57 below), the reverse of truncation's toward-the-centre flip, and below ours on both for the props (0.65, 0.60); a whole-class shift a row up gains 0.02 or more only on 10 class lines of 1 to 145 mismatched pixels, 255 in all.
  The edge mismatches still lean ours-low: 0.56 of the backdrop's four-neighbours put ours a row low, 0.74 on CTRY and 0.68 on INTRO.
  On LAND 540, a row low in #1168's run, the padded backdrop agrees at 0.990 as rendered and no page shift or render tick gains on it, though its sky's 23 mismatched edge pixels all find the capture's index a row above; BOMB 2971 has no backdrop edge beyond the 8 px pad, and with props no move gains on it either.
  _Source: [a page shift no longer wins the one-row-low shift](../../../work/2026-12/1638_backdrop-row-shift/journal.md#2026-12-02-a-page-shift-no-longer-wins-the-one-row-low-shift-on-the-readout-ticks); [the register projectors truncate toward the centre](../../../work/2026-11/1027_projection-truncation/journal.md#2026-11-24-the-register-projectors-truncate-toward-the-centre)._
* **Per-tick time offsets of either sign.**
  The best render tick on the 12 ticks where time won or tied lay before the captured tick on 5 and after it on 7, up to the search's reach of 4 either way (LAND 177's wider profile peaks 7 after); only LAND's four all fall after.
  LAND 419 sits on a cut: paired by its tag, as this 2026-11-23 measurement was, the capture already showed the next shot, which our render reached at 420 (agreement 0.437 to 0.438 for every earlier tick, 0.963 to 0.965 from one tick later).
  ADR 0057's slot words date that page to state 419, the cut's tick, where our render shows the new shot too.
  They date BOMB 3302 to 3300, the tick before its cut at 3301, where our render shows the old shot the capture shows; its tag paired it with 3301 ([`timeline-and-ticks.md` § 3.2](../../formats/concepts/timeline-and-ticks.md#the-view-switches-at-its-slices-tick)).
  #826 asks why CTRY's pages are drawn at a varying tick, so the time side is a per-page lag, not a film-wide one.
  On LOCATION, where a capture with other settings holds a page differing by over 100 pixels at the same tag, a frame's best offset in -2..+2 recurs on few such frames outside the canyon run (4 of 32, 4 of 61, 4 of 53), so those offsets follow the capture's settings ([`page-timing.md` § 4](../../playone-exe/page-timing.md#4-offsets-that-follow-the-captures-settings)).

_Source: [time offset against page shift on the readout ticks](../../../work/2026-11/990_bg-misregistration/journal.md#2026-11-23-time-offset-against-page-shift-on-the-readout-ticks)._

**Every BOMB frame, by shot** (`[Bounded Observation]`, 2026-11-24, all 316 scored `bomb` ticks, GPU render of `bc166452`, `register --with-props`, [#1031](https://github.com/neilsh/stunt-reel/issues/1031)).
Joined to the camera at each tick, the best page shift follows no camera input as a per-shot rule: every frame has the default lens and no roll, and shots with the same eye height (0.2 m on ticks 12 to 420, 0.2 to 1 m on 1915 to 2740) take different shifts.
* **The two static opening shots** (ticks 12 to 420, eye 0.2 m above the ground, pitched 13° and 17° up) shift a row on all 38 frames and gain nothing from any render tick.
  Searched per layer and per half of the frame, the props below the projection centre sit a row low while those above it sit level or a row high, the sign flip that truncation toward the centre gives (on 2026-11-24; see the row shift above).
  The sky's band edges sit a row low on both halves at tick 155 and on the upper half at 320; the lower half at 320 is level.
* **The larger offsets** (2961, 3191, 3268, and 1013 to 1200, from 2 to 4 px) fall on frames where the camera turns or moves fast, and a render tick or two either way gains about as much as the page shift (2961: +0.266 at one tick back against +0.197; 3191: +0.209 at one tick on against +0.129), while the shot's neighbouring frames gain from neither: the per-page lag above, not the camera.

_Source: [the offset per shot, against the camera](../../../work/2026-11/1031_bomb-world-offset/journal.md#2026-11-24-the-offset-per-shot-against-the-camera)._

**The worst frames after the pairing of [ADR 0057](../../../docs/adr/0057-a-captured-page-is-paired-by-the-slot-pass-before-the-one-that-drew-it.md)** (`[Bounded Observation]`, 2026-11-28, seven frames on the canonical lavapipe at `57c59687`, `parity_probe.py register --with-props` and `edges` ([`probes.md` § 12](../measurement/probes.md#12-edge-offsets-edges)), [#1168](https://github.com/neilsh/stunt-reel/issues/1168)).
On five of the seven frames #1168 names, a page one to three ticks later than the one the scorer pairs has 30% to 61% fewer mismatched pixels: `location` 2003 and 2080 and `intro` 1343, paired with the tag minus one, score 0.889, 0.890 and 0.901 against the tag's own page instead of 0.691, 0.695 and 0.773, and `intro` 1508 and 2696 0.867 at two ticks on and 0.880 at three instead of 0.768 and 0.810.
Over the seven frames the page with the fewest mismatched pixels has 38% fewer than the paired one.
Few frames behave so: a later page raises 3 of `location`'s 732 scored frames and 5 of `intro`'s 209 by more than 0.05, and none of `bomb`'s or `land`'s.
#1232's reading (`[Supported Inference]`, 2026-11-29, one full-rate recording each and a Windows lavapipe render; [`page-timing.md` § 3](../../playone-exe/page-timing.md#3-a-read-after-its-own-passs-copy)): `location` 2003 and 2080 repeat the previous frame's slot words, a read after their own pass's copy to `A000`, so they show the slot clock; `intro` 1343 and 2696 lie in runs where most pictures match our render later whatever their words, and `intro` 1508 shows a state no slot pass had reached, its cause open.
#1168's index-map counts equal ours at the page of the tag on six frames, and come within 16 px on `land` 540, so the sheets it read showed that page, not the paired one.
On `land` 540 and `bomb` 2971 no later page lowers the mismatched pixels (`land` 540 scores 0.8001 two ticks on, against 0.7920); what is left there has one sign on both sides of the projection centre on every world layer: `land` 540 a row up in the capture (its sky 708 four-neighbours up against none down), `bomb` 2971 a column left (props 1,098 against 279 left of the centre, 1,091 against 226 right), a whole-page shift gaining 0.332 and 0.013 in backdrop agreement.
_Source: [the worst frames lose to the page they are paired with](../../../work/2026-11/1168_edge-offsets/journal.md#2026-11-28-the-worst-frames-lose-to-the-page-they-are-paired-with-not-to-edge-placement)._

## 5. A fast camera turn: our look-at point against `PLAYONE`'s per-word angles

`[Bounded Observation]`, 2026-12-02, canonical lavapipe at `f264cd5`, an approximating switch, all seven reference films ([#1547](https://github.com/neilsh/stunt-reel/issues/1547)).
TRAINTNL 232 to 254's train and track sit 10 px or more high of the capture's, and BALLOON 232 to 254 score low too, because the camera turns fast within one slice: our player lerps the eye and a look-at point 1000 m ahead across the slice, where `PLAYONE`'s `0x3E6C` lerps each angle word on its own ([`timeline-and-ticks.md` § 3.2](../../formats/concepts/timeline-and-ticks.md#a-slot-moving-far-within-one-slice-is-not-a-cut)).
The two directions part by up to 2.13 degrees in TRAINTNL's slice 233 to 245, 9.5 px at the 256 px focal length.
The train and its track move together, and of the captured ticks 155 to 353 only on these, and lerping the view's heading and elevation instead of the look-at point takes TRAINTNL 243 from SSIM 0.7356 to 0.9075 and BALLOON 232, the lowest scored frame of the 2026-12-01 survey, from 0.6014 to 0.9359, so it is the camera as this switch approximates it, not the train's placement.
TRAINTNL 221, the first tick of the slice pairs, falls from 0.9265 to 0.8997 under the switch, which is unexplained.
The switch reads the angles back from the float look-at point, not from the slot's words, and moves the other films' frames too: it raises BALLOON by 0.0079 and TRAINTNL by 0.0051, lowers CTRY, LAND and LOCATION by 0.0010 to 0.0014 (within the film-mean guard) and drops 124 frames by more than 0.005 (BOMB 2983 -0.0404).
It also raises BALLOON 221, BALLOON 265 and TRAINTNL 265, outside the census's slice pairs, which is unexplained.
It was not adopted because target frame TRAINTNL 221 falls by 0.0269, past the per-frame guard.
_Source: [the offset is the camera's turn, interpolated per word](../../../work/2026-12/1547_traintnl-camera-offset/journal.md#2026-12-02-the-offset-is-the-cameras-turn-interpolated-per-word)._

`[Bounded Observation]`, 2026-12-02, canonical lavapipe ([#1556](https://github.com/neilsh/stunt-reel/issues/1556)): the switch lacked the 12-bit lookup of each blended word; our camera now blends the slot's raw words per word and masks them, which takes TRAINTNL 243 from 0.7339 to 0.9480, BALLOON 232 from 0.6024 to 0.9469 and TRAINTNL 221 from 0.8963 to 0.9448, and raises every film.
_Source: [the view's words blended per word, then through the 12-bit lookup](../../../work/2026-12/1556_camera-per-word/journal.md#2026-12-02-the-views-words-blended-per-word-then-through-the-12-bit-lookup)._

## Ruled out

All scores `mean_ssim_scored`, CTRY / INTRO unless a single film is named.
Baselines moved between rounds (0.771 / 0.676 on 2026-10-22, 0.7708 / 0.6762 at `d90a047`, 0.7732 / 0.6799 after page timing); each sweep is read against its own baseline.
Nothing below was adopted.

* **TRAINTNL 243's offset as the train's placement, or as #1553's 12-bit camera angle words** (2026-12-02, [#1547](https://github.com/neilsh/stunt-reel/issues/1547)): the train and its track move together where the camera turns fast, and the approximated per-word camera alone lifts tick 243's SSIM from 0.7356 to 0.9075; clearing 4 bits of a word moves the view by at most 15 BAM, 0.082 degrees, 0.37 px; see § 5. [Journal](../../../work/2026-12/1547_traintnl-camera-offset/journal.md#2026-12-02-the-offset-is-the-cameras-turn-interpolated-per-word).
* **Wrong geometry for the `location` trapezoid** (2026-11-16, [#504](https://github.com/neilsh/stunt-reel/issues/504)): the other `BVGT` arm of the same shape draws the capture's line blades; see § 3. [Journal](../../../work/2026-11/504_rotor-trapezoid/journal.md#2026-11-16-the-trapezoid-is-the-rotors-slow-arm-at-rest).
* **A per-shot camera offset on BOMB** (2026-11-24, [#1031](https://github.com/neilsh/stunt-reel/issues/1031)): no shot's page shift follows the view slot, the eye or the lens; see § 4. [Journal](../../../work/2026-11/1031_bomb-world-offset/journal.md#2026-11-24-the-offset-per-shot-against-the-camera).
* **One time offset or one page shift per film behind `background-misregistration`** (2026-11-23, [#990](https://github.com/neilsh/stunt-reel/issues/990)): on 84 readout ticks, 40 of the 69 with enough edge pixels move under neither (16 of them already agree at 0.95 or more, 14 sit below 0.90), and the best time offsets change sign within INTRO and TRAINTNL; see § 4. [Journal](../../../work/2026-11/990_bg-misregistration/journal.md#2026-11-23-time-offset-against-page-shift-on-the-readout-ticks).
* **A montage tick-skipping rule** (2026-11-05, `[Bounded Observation]`, [#73](https://github.com/neilsh/stunt-reel/issues/73)).
  Offset search over -200..+10 on `captures/vault-intro`: the best-matching render tick follows the capture tick at slope 0.99 (largest deviation 7 ticks), so the 0.9-lag reading was a search saturating at -180.
  See [`film-segments.md`](../film-scenes/film-segments.md#23-montage-frames).
* **BALLOON 232's "envelope" error as the canopy's own: a tick offset of the actors, a turn of the canopy or camera roll** (2026-12-02, `[Bounded Observation]`, [#1546](https://github.com/neilsh/stunt-reel/issues/1546)): the striped canopy is the paraglider's, slot 0, shape `0x7F08`, one rigid body with its pilot (no rotation or animate op), and the pilot sits 9 rows low of the capture's with it.
  Moving the actors alone by −2 to +2 ticks leaves index agreement at or below its 0.716 at every offset, and turning `0x7F08` about its own x axis by ±3 or ±6 degrees lowers it; turning it about its own z axis lines the stripes up but drops the pilot further.
  Lerping the view's heading and elevation instead of the look-at point takes index agreement to 0.973, the canopy's IoU from 0.764 to 0.970 and the pilot's centroid to 0.1 px across and 0.2 px down from the capture's, so the camera's fast turn accounts for tick 232's canopy and pilot offsets, and [#1556](https://github.com/neilsh/stunt-reel/issues/1556) built the fix (§ 5).
  [Journal](../../../work/2026-12/1546_balloon-canopy-camera/journal.md#2026-12-02-the-canopy-is-the-cameras-per-word-turn).

**Vertical placement, CTRY-only gains** (2026-10-22, [log row](../../../work/2026-10/parity-log/log.md)).
Each helps CTRY and costs INTRO, so no global rule:
* Camera eye height `dy` (CTRY): -0.2 m 0.778, **-0.3 m 0.784**, -0.4 m 0.781, -0.6 m 0.777, -0.8 m 0.772, -2 m 0.767, +0.4 m 0.760.
  INTRO (baseline 0.676): -0.3 m 0.668, +0.3 m 0.667, -0.6 m 0.654.
* Camera pitch (CTRY): -2 degrees 0.760 (IoU 0.883 from 0.856), +2 degrees 0.727.
  Finer `DBG_CAM_PITCH` (2026-10-23): -2 0.7598 / 0.6542, -1.5 0.7696 / 0.6601, -1 0.7746 / 0.6620, -0.5 0.7784 / 0.6672, 0 0.7718 / 0.6754, +0.5 0.7566 / 0.6682, +1 0.7475 / 0.6618.
  CTRY peaks at -0.5 degrees (+0.007), INTRO at 0.
  Pitch -0.5 to -4 degrees with a hero ground-offset multiplier of -2 to 4 gave no consistent gain (offset 0 +0.005, pitch -2 +0.002).
* Terrain `base_y` (CTRY): +0.3 m 0.774, +0.6 m 0.773, -0.3 m 0.767.
  `DBG_TERRAIN_BASE` lifting terrain and props together: 0 0.7713 / 0.6775, +0.3 m 0.7733 / 0.6673, +0.6 m 0.7728 / 0.6446, +1.0 m 0.7731 / 0.6575.
* Hero lift (CTRY): +0.3 m **0.780**, +0.6 m 0.775, +1.0 m 0.768, -0.3 m 0.766; by `k * ground_y_offset` k = 1 0.780, k = 2 0.774.
  INTRO, every actor lifted one extra `ground_y_offset` 0.668, two 0.656.
* Second `ground_y_offset` per shape, `DBG_GROUND_LIFT` k times (2026-10-23): 1 **0.7732 / 0.6799**, 1.5 0.7652 / 0.6799, 2 0.7623 / 0.6789, 2.5 0.7576 / 0.6775.
  Only k = 1 is near the peak; the CTRY hero's ~0.3 m is per-actor, not a shape-wide convention.

**Eye height per view slot** (2026-11-01, `fix/gvpoly-colour` at 0.7843 / 0.5189, [log row](../../../work/2026-10/parity-log/log.md)).
The hypothesis: each camera is a prop slot, so the eye might sit at a per-prop lens point, which would explain why one global `dy` helped CTRY and cost INTRO.
Every view slot in both films is an undrawn rig (no shape, [`flm.md` § 3.5](../../formats/flm.md#35-camera-channel-architecture--director-cuts-i4)), so a lens point could only be keyed by slot.
`DBG_EYE_DY_SLOT`/`DBG_EYE_DY` moved the eye (aim unchanged) for one slot at a time, -1.0 to +1.0 m, scored as the mean SSIM over that slot's frames only:
* CTRY slot 3 (70 frames) and slot 2 (51): best at 0; -0.3 m costs 0.012 and 0.005.
  The 2026-10-22 -0.3 m gain is gone since the aircraft fixes.
* INTRO slot 2 (132 frames): +0.022 at both -1.0 and +0.6 m, -0.006 at -0.3 m: not monotonic, and against CTRY's slot 2 optimum of 0.
  The crop at tick 899 moves the horizon 2-4 px; the ground below it differs more.
* INTRO slot 4 (45): +0.004 at +0.3 m, within its noise; slot 1 (35): +0.018 at +0.3 m, few frames.
  INTRO slot 3 (134): no change at any height; it is the title card (film-segments.md § 2.4).

No offset is shared by one slot across films or by the slots of one film: neither a per-slot nor a global eye offset.

**Field of view** (`DBG_FOV_SCALE`, 2026-10-23): 0.9 0.7638 / 0.6641, 0.95 0.7716 / 0.6708, 1.0 0.7713 / **0.6775**, 1.05 0.7627 / 0.6748, 1.1 0.7541 / 0.6689.
Flat between 0.95 and 1.0 on CTRY, peak at 1.0 on INTRO: not the residual.
(The per-frame lens zoom adopted later is in [`lod.md` § 2.2](../../playone-exe/lod.md#22-how-the-lens-scales-the-projection), and its score in [`lod.md` § 4.3](../../playone-exe/lod.md#43-the-lens-sets-the-field-of-view-adopted).)

**Single framing offset.**
Normalised cross-correlation over 23 sample frames peaks at median dy -4 px, dx 0, but spread -10 to +5 px and peak correlation only 0.28 to 0.83: geometry error that varies with the camera, not a rigid shift.
Capture-shift scores are in [`attribution.md`](../surveys/attribution.md#ruled-out).

**Tick phase** (not a lag):
* Camera, capture at `film_tick` t against render at t+d, d -20..+4: 0.762 to 0.774 (baseline 0.771, best d = -4 at 0.774); no consistent lag.
* Actors only, `DBG_ACTOR_TICKS` (camera fixed): -6 0.7645 / 0.6777, -4 0.7677 / 0.6750, -2 0.7705 / 0.6751, 0 **0.7708 / 0.6762**, +2 0.7685 / 0.6753, +4 0.7652 / 0.6747, +6 0.7617 / 0.6744.
  The 0 to 18 px horizontal shift is not a wrong sample tick.
* Actors only on the page-timed baseline: -1 0.7732 / 0.6791, -0.5 0.7733 / 0.6795, 0 **0.7732 / 0.6799**, +0.5 0.7728 / 0.6798.
  The +10 px horizontal residual is not a tick offset.

_Found 2026-10-22 and 2026-10-23 at `d90a047`; see the [parity log](../../../work/2026-10/parity-log/log.md)._

## Open questions

1. Closed 2026-11-05: the montage needs no tick-skipping rule; see Ruled out. ([#73](https://github.com/neilsh/stunt-reel/issues/73))
2. Closed 2026-12-02: the coastline band (capture sand where we drew airfield green) is no longer a misplaced band on current `main`; 142,023 of CTRY's 146,651 capture sand pixels are sand in ours, and 4,256 of the 4,628 that are not lie within one pixel of our sand; see [`attribution.md` § 5](../surveys/attribution.md#5-coastline-and-sea). ([#71](https://github.com/neilsh/stunt-reel/issues/71), [#1644](https://github.com/neilsh/stunt-reel/issues/1644))
3. Two things the projection change of § 2 leaves open.
   First, the projection centre: our 185-row viewport centres it at row 92.5, while the horizon fit gives 91.9 and `0x41CA` reads 92; row 92's centre is our 92.5, so the centre alone moves nothing vertically, and moving our axis half a column right, to column 160's centre, lowered six films ([`truncated-vertices.md` § 1](truncated-vertices.md#1-where-our-pixels-and-playones-differ)).
   Second, the finite ground: at a 500 m eye height our sea edge sits about 5 px below PLAYONE's horizon, which is at infinity.
   That accounts for about half of the INTRO slot 4 offset.
4. Closed 2026-11-29: under the capture profile `PLAYONE` draws the solid arm on 1,613 of 2,384 labelled `location` pictures, 837 and 881 among them; see § 3 and [`angle-bank.md`](../../playone-exe/angle-bank.md#41-the-arm-the-reference-recording-draws) § 4.1. ([#1167](https://github.com/neilsh/stunt-reel/issues/1167))
5. Closed 2026-12-02: § 4's one-row backdrop shift no longer wins a page shift on current `main`'s readout ticks (a page shift wins or ties on 4 of 69, `dy` -1 on one, against 23 of 69, `dy` -1 on 13, on 2026-11-23), and LAND 540's padded backdrop agrees at 0.990; which of #1064, #1553, #1556, ADR 0057's pairing or the move to lavapipe ended those wins is not separated, and the edge mismatches still lean ours-low on CTRY and INTRO (§ 4). ([#1638](https://github.com/neilsh/stunt-reel/issues/1638))
6. Closed 2026-12-02: LAND 419's and BOMB 3302's opposite cut mismatches (§ 4) were the tag pairing; ADR 0057 dates each page to a state whose shot it shows, and `PLAYONE` switches the view at the cut slice's tick, as our sampler does ([`timeline-and-ticks.md` § 3.2](../../formats/concepts/timeline-and-ticks.md#the-view-switches-at-its-slices-tick)). ([#1624](https://github.com/neilsh/stunt-reel/issues/1624))
7. Closed 2026-12-02: per-word slot-angle interpolation of the view, as `0x3E6C` does, is built (§ 5, [#1556](https://github.com/neilsh/stunt-reel/issues/1556)); actor slots still slerp.
