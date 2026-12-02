---
summary: "Explains BALLOON's low mask IoU on the RTX 4070 render at 76872e89: 18 frames of a straight-down camera we drew blank and 23 of a zenith sky outside the scorer's band, both since fixed."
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
  The same frames show the sun disc, 1,746 pixels of index 239, which our render does not draw; `0x908E` projects it from the variable-13 vector (same note, section 3.2). ([picture](../../../work/2026-11/477_vault-attribution/images/balloon-155-zenith-sky-and-sun.png))
* **Ticks 606 to 793 (18 frames): our render draws nothing.**
  The authored camera looks straight down (eye and target share x and z; `render.json` holds that camera from tick 601 to 796, field of view 8.3 degrees).
  The capture shows the balloon from above over grass; our layer plane is empty and every pixel is sky index 238, so IoU is 0 and SSIM 0.480 on average.
  The view matrix took up `Vec3::Y`, undefined for a view parallel to it; since [#615](https://github.com/neilsh/stunt-reel/issues/615) a view along ±Y takes up `+Z` and the frames draw, turned as the capture's are (`[Bounded Observation]`, `balloon` only); the figures in this section are from before that fix. ([picture](../../../work/2026-11/477_vault-attribution/images/balloon-606-straight-down-camera.png))

Of the seven references' cameras only `balloon`'s and `intro`'s point straight down, and `intro`'s only on frames faded to black and unscored.
Widening the capture sky to 224..=238 raises `bomb` 0.9118 -> 0.9540 but lowers `traintnl` 0.9659 -> 0.9608, because shapes paint 224 to 226 too, so the scorer keeps 227..=238 as its index band ([`method.md`](../measurement/method.md) section 2.0).
_Source: [who paints 224 to 226 in the captures](../../../work/2026-11/616_capture-zenith-sky/journal.md#2026-11-18-who-paints-224-to-226-in-the-captures)._
Since 2026-11-18 the zenith sky counts as sky by position, including the sky the balloon cuts off; the figures above are on the scale before that ([`method.md`](../measurement/method.md) section 2.0).
Since 2026-11-20 the renderer draws the sky as the sky drawer `0x8C45` does, with the sun disc and the variable-13 light ([`palette-and-shading.md`](../../formats/concepts/palette-and-shading.md#sky-bands), Sky Bands; [`palette-fade.md` § 3.2](../../playone-exe/palette-fade.md#32-other-readers-of-the-live-variables)).
On the RTX 4070, `balloon`'s SSIM rose from 0.8842 to 0.9057 and its IoU stayed 0.8978, because the scorer still counted the capture's disc as geometry and ours as sky ([#844](https://github.com/neilsh/stunt-reel/issues/844)); scoring the disc and the fill as sky raises it by 0.0522 ([section 2.0](../measurement/method.md#20-sky-mask-and-iou-scale)).
_Source: [draw the read sky, disc and light, scored on the GPU](../../../work/2026-11/617_zenith-bands-sun-disc/journal.md#2026-11-20-draw-the-read-sky-disc-and-light-scored-on-the-gpu)._
_Source: [scoring the sun disc and the sky fill as sky](../../../work/2026-11/844_score-sky-as-sky/journal.md#2026-11-20-scoring-the-sun-disc-and-the-sky-fill-as-sky)._

_Source: [what drives BALLOON's mask IoU](../../../work/2026-11/477_vault-attribution/journal.md#2026-11-16-what-drives-balloons-mask-iou)._

## Ruled out

* **`balloon`'s low IoU as a placement or framing error** (2026-11-16): outside the zenith-sky and straight-down runs every scored frame scores 0.965 or more, so neither the balloon's placement nor the framing sets the film's 0.6409 ([what drives BALLOON's mask IoU](../../../work/2026-11/477_vault-attribution/journal.md#2026-11-16-what-drives-balloons-mask-iou)).
* **Drawing the sun disc at variable 13 read as a zenith angle** (2026-11-18): a probe drew index 239 at `(sin a, cos a, 0)` with radius 0.048 rad; on `balloon` the disc sat about 31 px left of and 8 to 10 px below the capture's at ticks 155 and 200, SSIM fell from 0.8172 to 0.8143 on lavapipe, IoU stayed 0.6409 and no other film moved.
  Not adopted; the trig read since turns the light by a second angle of about 10 degrees out of that plane, 3.75 degrees off the probe's direction, and the disc drawn from it is adopted (above, [`palette-fade.md` § 3.2](../../playone-exe/palette-fade.md#32-other-readers-of-the-live-variables)).

## Open questions

None open on the two runs: the straight-down camera and the zenith sky are both fixed and the sun disc is drawn ([`attribution.md`](../surveys/attribution.md#open-questions) open questions 5 and 6).
