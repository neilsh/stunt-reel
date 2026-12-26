---
summary: "BALLOON's low mask IoU at 76872e89 (blank straight-down camera, zenith sky, both fixed), its straight-down ring junctions (lens-zoomed floors), and the canopy's stripes and grey edge."
sidebar_label: "BALLOON's mask IoU"
---
# Parity: BALLOON's Mask IoU

Split from [`attribution.md`](../surveys/attribution.md) § 7, which holds the loss by render layer for the seven VAULT reference films; this note holds the two runs of `balloon` frames that set its mask IoU.

## The two runs

`[Bounded Observation]` for the runs and their figures, one render on the RTX 4070 at `76872e89`.
Before 2026-11-18 (the positional sky rule below), `balloon`'s `mean_iou_scored` was 0.6409 while the other six references scored 0.91 to 0.99.
Of its 107 scored frames, 41 score IoU under 0.5 and every other frame scores 0.965 or more (median 0.980).
The 41 fall in two runs:

* **Ticks 12 to 254 (23 frames): the zenith sky is outside the scorer's sky band.**
  The camera looks up at the balloon, and the capture paints the sky 224, then 225 and 226 as the view comes down; our render paints it 228.
  The mask then counted only 227 to 238 as capture sky (`CAPTURE_SKY_INDICES`, section 2.0 of [`method.md`](../measurement/method.md)), so the capture's whole sky counted as geometry: IoU 0.134 on average while SSIM stays 0.889.
  `PLAYONE` writes entries 224 to 238 as one sky gradient, zenith to horizon ([`palette-fade.md`](../../playone-exe/palette-fade.md) section 3.1, a static reading matched against `CTRY` captures at entries 224, 233 and 238).
  The same frames show the sun disc, 1,746 pixels of index 239, which our render did not draw at the time (it does now); `0x908E` projects it from the variable-13 vector (same note, section 3.2). ([picture](../../../work/2026-11/477_vault-attribution/images/balloon-155-zenith-sky-and-sun.png))
* **Ticks 606 to 793 (18 frames): our render draws nothing.**
  The authored camera looks straight down (eye and target share x and z; `render.json` holds that camera from tick 601 to 796, field of view 8.3 degrees).
  The capture shows the balloon from above over grass; our layer plane is empty and every pixel is sky index 238, so IoU is 0 and SSIM 0.480 on average.
  The view matrix took up `Vec3::Y`, undefined for a view parallel to it; since [#615](https://github.com/neilsh/stunt-reel/issues/615) a view along ±Y takes up `+Z` and the frames draw, turned as the capture's are (`[Bounded Observation]`, `balloon` only); the figures in this section are from before that fix. ([picture](../../../work/2026-11/477_vault-attribution/images/balloon-606-straight-down-camera.png))
  Since [#3381](https://github.com/neilsh/stunt-reel/issues/3381) a camera with view words takes the up vector of `PLAYONE`'s view matrix where that differs, so a straight-down shot keeps its heading and `+Z` holds at heading 0.

Of the seven references' cameras only `balloon`'s and `intro`'s point straight down, and `intro`'s only on frames faded to black and unscored.
Widening the capture sky to 224..=238 raises `bomb` 0.9118 -> 0.9540 but lowers `traintnl` 0.9659 -> 0.9608, because shapes paint 224 to 226 too, so the scorer keeps 227..=238 as its index band ([`method.md`](../measurement/method.md) section 2.0).
_Source: [who paints 224 to 226 in the captures](../../../work/2026-11/616_capture-zenith-sky/journal.md#2026-11-18-who-paints-224-to-226-in-the-captures)._
Since 2026-11-18 the zenith sky counts as sky by position, including the sky the balloon cuts off; the figures above are on the scale before that ([`method.md`](../measurement/method.md) section 2.0).
Since 2026-11-20 the renderer draws the sky as the sky drawer `0x8C45` does, with the sun disc and the variable-13 light ([`palette-and-shading.md`](../../formats/concepts/palette-and-shading.md#sky-bands), Sky Bands; [`palette-fade.md` § 3.2](../../playone-exe/palette-fade.md#32-other-readers-of-the-live-variables)).
On the RTX 4070, `balloon`'s SSIM rose from 0.8842 to 0.9057 and its IoU stayed 0.8978, because the scorer still counted the capture's disc as geometry and ours as sky ([#844](https://github.com/neilsh/stunt-reel/issues/844)); scoring the disc and the fill as sky raises it by 0.0522 ([section 2.0](../measurement/method.md#20-sky-mask-and-iou-scale)).
_Source: [draw the read sky, disc and light, scored on the GPU](../../../work/2026-11/617_zenith-bands-sun-disc/journal.md#2026-11-20-draw-the-read-sky-disc-and-light-scored-on-the-gpu)._
_Source: [scoring the sun disc and the sky fill as sky](../../../work/2026-11/844_score-sky-as-sky/journal.md#2026-11-20-scoring-the-sun-disc-and-the-sky-fill-as-sky)._

_Source: [what drives BALLOON's mask IoU](../../../work/2026-11/477_vault-attribution/journal.md#2026-11-16-what-drives-balloons-mask-iou)._

## The straight-down balloon's ring junctions

On the straight-down run (ticks 606 to 793) the balloon `0x412D` is drawn from above, 63.9 m below the eye, with the paraglider `0x7F08` the striped card over its right side.
Its ring junctions sat about a pixel off the capture's while its silhouette matched.
`[Bounded Observation]`, one balloon draw traced live on Patch #3: `PLAYONE`'s exact points lie a mean 0.25 px left and 0.25 px up of our unfloored ones on every ring, so the offset is not a perspective difference.
It is the registers' floors, which `PLAYONE`'s 5.4× lens makes 1.48 times longer across the screen than a default lens's ([`sod-vm.md`](../../playone-exe/sod-vm.md), the register unit); moving our floors in that unit leaves a mean `−0.03` px and raised `balloon` from 0.9502 to 0.9514 on lavapipe, its 18 frames by 0.0068 SSIM on average.
_Source: [PLAYONE's register unit grows with the lens zoom](../../../work/2026-12/1682_balloon-ring-shift/journal.md#2026-12-03-playones-register-unit-grows-with-the-lens-zoom), [floors in the lens's register unit, on the evidence track](../../../work/2026-12/1682_balloon-ring-shift/journal.md#2026-12-03-floors-in-the-lenss-register-unit-on-the-evidence-track)._

## The straight-down canopy's stripes and grey edge

On the same run the canopy's stripes are Gouraud quads of `0x7F08`, two columns of alternating red and white faces.
Short white ticks along the rows where two stripes meet, and a dark mark at the pilot's place, were outline quads slid off their edges' depth: `playone_vertex` slides a vertex along its polygon's plane to its pixel's ray, which on a face seen nearly edge-on runs far ([`truncated-vertices.md` § 2](../drawing/truncated-vertices.md#2-the-slide-plane)).
Since #1690 an outline corner keeps its floored point's depth; on lavapipe every film's mean rises, `balloon` by 0.0069, with two frames down by more than 0.005 (`bomb` 2234 and 2048), and unsliding `ZLINETO` corners too gives the same seven-film mean with 21 frames down.
The capture's grey column along the canopy's right edge is its end walls (ordinals 161 to 170 at 749, shades 32 to 45), about 1 degree off edge-on (cosines 0.0151 for the right wall's face and 0.0193 for the left's): our facing gate rejects them where `PLAYONE`'s draws them, and `PLAYONE` paints them over the top faces' edge column, which ours leaves to the top face (`[Bounded Observation]`, one frame).
_Source: [the canopy at 749](../../../work/2026-12/1690_outline-slide-depth/journal.md#2026-12-03-the-ticks-and-the-dark-mark-are-outline-quads-slid-off-their-depth), [the sweep](../../../work/2026-12/1690_outline-slide-depth/journal.md#2026-12-03-sweep-the-outline-corners-depth)._

`PLAYONE` passes the right wall (ordinals 166 to 170, `REJ` flag 150) because its registers are the floors of the canopy's vector program, not because `REJ` rounds.
`[Bounded Observation]`, six canopy draws traced live on Patch #3 (film ticks 760 to 783): flag 150 is set on every draw and the left wall's flag 149 on none, as the capture draws only the right one.
An integer replay of the shape's 485 vector ops from the traced cube corners (`INTV` floored, `SHRV` an arithmetic shift) gives all 154 registers they write, and `REJ` on them gives the handler's dot; the unrounded replay is up to 12.4 register units off and hides the face.
In the 5.4× lens's unit (5.79 mm across the screen, 31.25 mm deep, measured live in #1682) the floors lean the wall's edge 3 units across over 6 deep on the traced draws, where our exact points at 749 lean 0.93 over 5.11; the canopy's pose does not change over the run, so the ticks' difference does not explain it.
Our decoder runs the program on model-space floats and moves each vertex by its expected floors ([`sod-vm.md`](../../playone-exe/sod-vm.md#vector-accumulator)), so neither our float test nor `REJ` on floored model points passes it.
_Source: [the canopy's vector program sets the walls' facing flag](../../../work/2026-12/1703_canopy-rej-integer/journal.md#2026-12-03-the-canopys-vector-program-sets-the-walls-facing-flag)._

Since #1707 an actor's `REJ` gates take the verdict of its register program replayed in integers per draw ([facing flags](../../playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis)), which passes the right wall.
At 749 the capture's wall covers 110 pixels of rows 60 to 123; ours drew none of them, 44 after #1707 and 55 since list-order painting (ADR 0066), every one where the capture does; after #1707 it filled column 225 from row 64 to 96, and since ADR 0066 it draws 36 of the capture's 38 wall pixels there in rows 60 to 99 (`[Bounded Observation]`, one frame).
The capture's wall is two columns wide there, and its second column is the top face's in ours, as in rows 100 to 123: our wall's vertices fall a column short of `PLAYONE`'s registers there (open questions).
_Source: [an integer register replay decides `REJ`'s gates per draw](../../../work/2026-12/1707_rej-replay/journal.md#2026-12-03-an-integer-register-replay-decides-rejs-gates-per-draw), [#1713's re-measure](https://github.com/neilsh/stunt-reel/issues/1713)._

## Ruled out

* **`balloon`'s low IoU as a placement or framing error** (2026-11-16): outside the zenith-sky and straight-down runs every scored frame scores 0.965 or more, so neither the balloon's placement nor the framing sets the film's 0.6409 ([what drives BALLOON's mask IoU](../../../work/2026-11/477_vault-attribution/journal.md#2026-11-16-what-drives-balloons-mask-iou)).
* **Drawing the sun disc at variable 13 read as a zenith angle** (2026-11-18): a probe drew index 239 at `(sin a, cos a, 0)` with radius 0.048 rad; on `balloon` the disc sat about 31 px left of and 8 to 10 px below the capture's at ticks 155 and 200, SSIM fell from 0.8172 to 0.8143 on lavapipe, IoU stayed 0.6409 and no other film moved.
  Not adopted; the trig read since turns the light by a second angle of about 10 degrees out of that plane, 3.75 degrees off the probe's direction, and the disc drawn from it is adopted (above, [`palette-fade.md` § 3.2](../../playone-exe/palette-fade.md#32-other-readers-of-the-live-variables)).

* **The canopy's end walls as `REJ` rounding a grazing dot product** (2026-12-03): `REJ`'s integer arithmetic on the model points floored through the view hides flag 150 at 749 on each of 2,592 floor combinations of its modelled registers (smallest dot `+3812`, `[Supported Inference]`), so the integer gate #1703's plan proposed would draw nothing more ([`REJ`'s own rounding](../../../work/2026-12/1703_canopy-rej-integer/journal.md#2026-12-03-rejs-own-rounding-cannot-pass-the-end-walls-face)).

* **The canopy's end wall's second column as paint order** (2026-12-07, `5d08f66`, lavapipe): with `0x7F08` painted in list order (ADR 0066) our wall draws 55 of the capture's 110 wall pixels (indices 33 to 41, rows 60 to 123, columns 218 to 231) at 749, against 44 before; flipping every `SORT` flag of the draw leaves those 55 pixels as they were (column 226: 3 of the capture's 48) while the frame's index agreement falls from 0.9772 to 0.9721, so neither the drawn order nor its full flip paints the second column (`[Bounded Observation]`, one tick); our wall polygon does not reach it (open questions) (throwaway switch flipping `PaintOrder::flags`, [#1713](https://github.com/neilsh/stunt-reel/issues/1713)).

* **The ring junction offset as the fill rule or the in-shape paint order** (2026-12-03): every ring facet's edge is already outlined and edge-walked, and painting the shapes in list order or its reverse left the junctions where they were while adding mismatched pixels (3,305 to 3,436 and 3,599 at tick 606) ([the junctions move as vertices](../../../work/2026-12/1682_balloon-ring-shift/journal.md#2026-12-03-the-ring-facets-junctions-move-as-vertices-not-by-fill-order)).

## Open questions

None open on the mask IoU's two causes: the straight-down camera and the zenith sky are both fixed and the sun disc is drawn ([`attribution.md`](../surveys/attribution.md#open-questions) open questions 5 and 6).

* **The canopy's right end wall's second column** ([#2005](https://github.com/neilsh/stunt-reel/issues/2005)).
  At 749 `PLAYONE`'s integer registers put the canopy's top-surface corners on the wall's side at columns 226.03 to 226.21 and its under-surface corners at 225.61 to 225.94, so its inclusive spans fill columns 225 and 226 in rows 62 to 97, as the capture does in rows 60 to 99; ours puts the top corners, from float positions and the mean floor bias, left of 226.0, and the wall painted alone fills column 225 only (`[Supported Inference]`, one frame; our vertex positions inferred from that render, not read out).
  So coverage keeps it out, from the vertices and not the span rule, which our outline already follows.
  Open: whether placing painted actors' vertices on the replayed registers raises the films.
  _Source: [the wall's corners in the registers](../../../work/2026-12/1713_canopy-wall-column/journal.md#2026-12-08-the-walls-top-corners-sit-003-to-021-px-right-of-column-226s-edge-in-playones-registers)._
* **Which face owns an edge two faces share** (#1690).
  `PLAYONE` gives the shared row to the face it paints later; ours gives it by depth, to the earlier face on 749's rows 97 and 110.
* **Frames the lens-zoomed floors lower** (#1682).
  Moving the floors in the lens's register unit lowers three frames of other zoomed shots by more than 0.005: `location` 4170 (−0.0082), `intro` 1310 (−0.0074) and `location` 1805 (−0.0051).
  At 4170 a platform's far edge and at 1310 the biplanes' wing edges move a row where the capture keeps the old one; 1805 was not looked at.
  Open: whether those shapes' floor counts, not the unit, move them too far.
  _Source: [floors in the lens's register unit](../../../work/2026-12/1682_balloon-ring-shift/journal.md#2026-12-03-floors-in-the-lenss-register-unit-on-the-evidence-track)._
