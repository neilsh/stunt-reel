---
summary: "Our actor ground shadow against the capture's: the flattened index-0 redraw adopted in #206, its plane, box height, view-slot and facing-gate rules, what each scored, and what is left open."
---

# Parity: Actor Ground Shadow

`[Bounded Observation]`: `CTRY.FLM` (114 scored frames) and `INTRO.FLM` (209), `mean_ssim_scored`, unless another film is named.
Covers the black ground shadow the capture draws below each shadow-casting actor, and how our renderer draws it.
How `PLAYONE` draws it is in [`actor-shadow.md`](../../playone-exe/actor-shadow.md); position and body are in [`hero-aircraft-placement.md`](hero-aircraft-placement.md), orientation in [`hero-aircraft-orientation.md`](hero-aircraft-orientation.md).
Method: [`method.md`](../measurement/method.md).

## 1. What the capture shows

* **Below the hero aircraft** (`CTRY.FLM`).
  A black silhouette on the ground below the aircraft, shaped like a monoplane though the aircraft is a biplane (one actor draw exists at tick 448).
  `PLAYONE` draws it as the actor's own shape flattened straight down onto the ground plane and filled in palette index 0 ([`actor-shadow.md`](../../playone-exe/actor-shadow.md)), so seen from above the two wings overlap into one outline (`[Hypothesis]`; the shadow matches the capture's in shape at CTRY tick 444), and its offset below the actor is the aircraft's height.
  Before the shadow was drawn, the capture held 65,982 black pixels over the 114 scored frames (up to 1,588 in one, present in 83), offset from the actor centroid by median dx -29, dy +41 px; later counts in a window around our actor are upper bounds, since index 0 also draws distant detail.
  _Source: [the capture's index-0 pixels](../../../work/2026-12/distill-hero-shadow/journal.md#2026-11-02-the-captures-index-0-pixels-near-our-actor); [the source, narrowed](../../../work/2026-12/distill-hero-shadow/journal.md#2026-11-05-the-shadows-source-narrowed-statically)._
* **The view slot's footprint** (`BRETT.FLM`, a community film, not a parity reference).
  A black band across the bottom of the view, 4,856 index-0 pixels in rows 150 to 184 on each of the 20 captured frames where the stream's view slot casts a shadow ([`actor-shadow.md` § 6](../../playone-exe/actor-shadow.md#6-the-view-slots-shadow)).
* **A high actor's shadow in view** (`THE.FLM`, one film).
  A thin index-0 mark of 23 to 41 pixels slides down a hillside from tick 837 to 892, the shadows of a formation 129 to 270 m up ([`actor-shadow.md` § 7.2](../../playone-exe/actor-shadow.md#72-in-view-drawn-and-seen)).

## 2. Our draw

* **The rule** ([#206](https://github.com/neilsh/stunt-reel/issues/206), adopted, evidence-backed).
  `casts_shadow` (create flag `SIF_SHADOW`) rides on `ActorTransform`; the scene frame gives each such actor a shadow matrix, the actor matrix flattened straight down onto one plane under its origin and lifted the `[I5]` 1 mm, and the renderer draws the shape again through it, every polygon in index 0, in the decal pass ([`shadow.rs`](../../../crates/stunt-core/src/scene/shadow.rs)).
  One plane under the origin, not the terrain under each vertex, because `0x1C0D` rewrites the matrix once.
  _Source: [the ground shadow drawn](../../../work/2026-12/distill-hero-shadow/journal.md#2026-11-05-the-ground-shadow-drawn)._
* **The plane.**
  The terrain triangle under the actor's `x` and `z` nearest its height, or `y = 0` off the map, as for `PLAYONE`'s null plane.
  In the parity look, a slot without `SIF_MOVES` that the viewer is not flying gets the level plane at `y = 0` instead, with no box height, as `PLAYONE` never probes it ([`actor-shadow.md` § 3](../../playone-exe/actor-shadow.md#3-where-the-plane-and-height-come-from)); the modern and diagnostic looks keep the terrain's ([#3845](https://github.com/neilsh/stunt-reel/issues/3845)).
  Over a code-8 collision box the slot overlaps between the previous tick and this one (an approximation of `PLAYONE`'s previous drawn frame), the plane keeps its tilt but passes through the box top, as the probe `0x240A` stores it ([#727](https://github.com/neilsh/stunt-reel/issues/727), [`probe.rs`](../../../crates/stunt-core/src/world/probe.rs)).
  _Source: [the box-top rule](../../../work/2026-11/727_placement-record/journal.md#2026-11-20-the-box-top-rule-read-statically-and-the-probe-over-the-reference-films)._
* **No winding cull.**
  The shadow goes through a pipeline that culls nothing: a face flattened onto the ground keeps its screen winding, so the actor pipeline's back-face cull dropped every face wound downward and broke the shadow into specks (INTRO tick 1009, a triplane on the ground).
  No image offset says how `PLAYONE`'s shadow draw treats screen winding; the capture is the evidence (heuristic track).
  _Source: [the ground shadow drawn](../../../work/2026-12/distill-hero-shadow/journal.md#2026-11-05-the-ground-shadow-drawn)._
* **Facing gates on the flattened face** ([#840](https://github.com/neilsh/stunt-reel/issues/840)).
  The shape's `REJ` gates test each face as flattened, as `PLAYONE`'s do ([`sod-vm-facing.md`](../../playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis), `[Supported Inference]`), not the real face against the real eye.
  _Source: [the shadow draw's facing gates](../../../work/2026-11/840_brett-view-slot-shadow/journal.md#2026-11-22-the-shadow-draws-facing-gates-test-the-flattened-face)._
* **The view slot** ([#710](https://github.com/neilsh/stunt-reel/issues/710)).
  The player lists a view slot with `SIF_DRAW`, `SIF_SHADOW` and a nonzero shape as an actor marked `view`, and the scene draws its shadow alone (`ActorDraw::shadow_only`), as `PLAYONE` skips the view slot's actor draw but not its shadow.
  _Source: [the view slot's shadow](../../../work/2026-12/distill-hero-shadow/journal.md#2026-11-22-the-view-slots-shadow-from-the-slot-record-to-the-facing-gates)._
* **Order and height.**
  `PLAYONE`'s entry sort paints every shadow before every actor (given the shadow entry's sort bit clear, [`actor-shadow.md` § 1](../../playone-exe/actor-shadow.md#1-the-scene-walk-queues-a-shadow)); our depth test keeps the actor in front of its shadow instead.
  There is no altitude cutoff, as none was found in `PLAYONE`'s draw path: in the films and heights observed (`[Bounded Observation]`, unverified above 270 m) its only cutoff is the view cull of the shadow's ground point ([`actor-shadow.md` § 7](../../playone-exe/actor-shadow.md#7-the-altitude-cutoff-is-the-view-cull)).

## 3. Scores

* **The flattened shadow** (#206): CTRY 0.8642 to 0.8722, INTRO 0.8166 to 0.8217, IoU unchanged; at CTRY tick 444 the shadow matches the capture's in shape and place.
  With no winding cull: CTRY 0.8722 to 0.8725, INTRO 0.8217 to 0.8273, IoU unchanged, and INTRO tick 1009's shadow is solid and matches the capture's outline.
  _Source: [the ground shadow drawn](../../../work/2026-12/distill-hero-shadow/journal.md#2026-11-05-the-ground-shadow-drawn)._
* **The plane source is not scored.**
  The terrain plane and the level plane `y = 0` give the same mean scores on both films: every sampled actor position (CTRY ticks 100, 444, 895; INTRO 48, 1009, 3306) is over a level terrain triangle at `y = 0`.
  No reference film moved with the code-8 box height on lavapipe when it landed (measured with the previous position equal to the current one).
  _Source: [the ground shadow drawn](../../../work/2026-12/distill-hero-shadow/journal.md#2026-11-05-the-ground-shadow-drawn); [the box-top rule](../../../work/2026-11/727_placement-record/journal.md#2026-11-20-the-box-top-rule-read-statically-and-the-probe-over-the-reference-films)._
* **The altitude cutoff is not scored.**
  A cutoff of 3, 8, 15 or 30 m above the plane scores the same as none, and 0.01 m (no shadow) gives back the old scores, so all of the gain comes from an actor within 3 m of the ground.
  _Source: [the ground shadow drawn](../../../work/2026-12/distill-hero-shadow/journal.md#2026-11-05-the-ground-shadow-drawn)._
* **The view slot's footprint** (`BRETT.FLM`, GPU for the pixel count, scores also on lavapipe).
  With the facing gates tested on the flattened face, our render holds 4,809 index-0 pixels in rows 150 to 184 on every one of the 20 frames, against the capture's 4,856, and the seven reference films' scores rise or hold (ctry 0.9377 to 0.9385, intro 0.8825 to 0.8833, no frame down more than 0.005).
  _Source: [the shadow draw's facing gates](../../../work/2026-11/840_brett-view-slot-shadow/journal.md#2026-11-22-the-shadow-draws-facing-gates-test-the-flattened-face)._

## Ruled out

All scores `mean_ssim_scored`, CTRY / INTRO unless a single film is named; each sweep is read against its own baseline.

* **A flat black copy at a constant height**: swept from -1 to 10 m, every height lowered CTRY from 0.769 to between 0.762 and 0.766 ([2026-10-22](../../../work/2026-12/distill-hero-shadow/journal.md#2026-10-22-a-black-copy-flattened-at-a-constant-height)).
* **The actor sheared onto the ground along a sun direction**: five directions, straight down included, each lost on both films ([2026-10-23](../../../work/2026-12/distill-hero-shadow/journal.md#2026-10-23-the-actor-sheared-onto-the-ground-along-sun-directions)).
* **Shadow geometry or an airbrush op in the hero shape**: the engine draws the shadow from the slot flag ([2026-11-05](../../../work/2026-12/distill-hero-shadow/journal.md#2026-11-05-no-shadow-in-the-hero-shape)).
* **A larger decal lift**: against 0.8722 / 0.8217, 1, 3 or 10 cm scored CTRY 0.8738 / 0.8739 / 0.8667, INTRO 0.8214 / 0.8187 / 0.8144; 1 cm is within the noise floor, 3 cm trades CTRY for INTRO, and none was adopted, the 1 mm lift being the `[I5]` displacement ([2026-11-05](../../../work/2026-12/distill-hero-shadow/journal.md#2026-11-05-the-ground-shadow-drawn)).
* **The near plane as the view slot's missing footprint** (`BRETT.FLM`): a 0.05 m or 0.1 m near plane fills the bottom rows with the road but left the shadow at 22 index-0 pixels on 19 of 20 frames; the cause was the facing gates ([2026-11-22](../../../work/2026-12/distill-hero-shadow/journal.md#2026-11-22-the-near-plane-is-not-the-view-slots-missing-footprint)).

## Open questions

* **The plane a slot keeps after it stops moving** (deferred, [#726](https://github.com/neilsh/stunt-reel/issues/726)).
  A record that a moving occupant used earlier keeps that plane in the game and not in ours; [`.out-of-scope/static-slot-shadow-plane.md`](../../../.out-of-scope/static-slot-shadow-plane.md) says when to reopen it.
* **The view slot's footprint at near depths.**
  Untested, the footprint being explained without them: a near-plane clip of the shadow polygon at `0x1C0D`, the winding seen from inside the shape, and the 1 mm lift at near depths.
