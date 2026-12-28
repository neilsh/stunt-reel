# A raised world prop is not slid far toward the eye

## Status

accepted 2026-12-03 for [#1684](https://github.com/neilsh/stunt-reel/issues/1684), on the owner's decision, which waives the adoption bar for this change (Consequences).
The prototype is a throwaway switch ([`DBG_SLIDE_BOUND.diff`](../../work/2026-12/1684_location-mountain-chevron/switches/DBG_SLIDE_BOUND.diff), value `390`).
Narrows, for raised world props, the rule of [`truncated-vertices.md` § 2](../../research/parity/drawing/truncated-vertices.md#2-the-slide-plane) that every world-mesh vertex slides in the horizontal plane through it; the finding is in [`raised-prop-slide.md`](../../research/parity/drawing/raised-prop-slide.md).
It overrides the adoption rule of [`loop-rules.md`](../../.agents/skills/improving-render-parity/loop-rules.md), under which this change is a recorded negative (below).

Amended 2026-12-03 for [#1692](https://github.com/neilsh/stunt-reel/issues/1692), on the owner's decision, which waives the adoption bar again: the hold also takes a raised vertex the slide pushes farther than 102% of its own depth (Decision, second bullet), prototyped as `DBG_PUSH=102` ([`DBG_PUSH.diff`](../../work/2026-12/1692_location-tower-marks/switches/DBG_PUSH.diff)).

Amended 2026-12-28 for [#3766](https://github.com/neilsh/stunt-reel/issues/3766), on the owner's decision, which waives the adoption bar again: the owner chose "Yes, waive the bar" on the question ["Accept the church roof fix (#3766) although it misses the score bar?"](https://claude.ai/code/project/chan_01VnoHCVrEw6USZe2CqVCpfG?thread=cmsg_01VnoHCVrEw6USZe2CqVCpfG1tEhQvaFuAsZE3zqZGqEj5).
The hold also takes a vertex within 1 m of the ground plane when its facet is steep, more than about 26 degrees from level; a line or a zero normal counts as flat (Decision, third bullet).

## Context

`playone_vertex` moves each vertex to the pixel `PLAYONE` truncates it to and slides it along that pixel's ray to a plane through the vertex, the horizontal one for every world-mesh vertex, so the ground, the ocean and flat props keep their depth ties.
A world prop's vertex far off and just below the eye's height lies where that ray grazes the horizontal plane, and truncation toward the centre row, which moves it down when the view is pitched down past it, pulls it far nearer.
On `location` 1222 to 1299 the roof of the tunnel portal on the far side of mountain shape 0x644 (its corners 31.6 to 32.5 m up, 450 to 480 m off, the eye at 34.4 m) slides to about 260 m, in front of the mountain's near face about 365 m off, and draws a white chevron the capture does not show (#1684).
`PLAYONE` paints with no depth buffer and slides nothing, so no rule read out of it decides this; terrain met the same grazing slide in #1197 and takes its depth per fragment instead ([ADR 0059](0059-terrain-takes-its-depth-per-fragment-from-its-own-plane.md)).

## Decision

In every draw of a world prop vertex in the Mode 13h look (`held_prop_slide` in `mode13h.wgsl`):

* **A raised vertex keeps its own depth when the slide pulls it far nearer.**
  A world prop vertex (scenery class `SCENERY_PROP`) in no decal tie, more than 1 m above the ground plane (world height 0), whose slid view depth would be under 90% of its own keeps its snapped pixel at its own clip `z` and `w`.
* **It keeps its own depth when the slide pushes it far farther, too.**
  The same vertex whose slid view depth would be over 102% of its own keeps its snapped pixel at its own clip `z` and `w`.
  Far off and just above the eye's height, truncation toward the centre moves it down under a view pitched down past it, and its ray meets the horizontal plane far beyond it (`draw_order.rs` reproduces this).
  On `location` at 1233 and 1266 mountain 0x644's near face draws behind bridge tower 0x295, 268 m beyond the mountain's centre, whose legs show through it as red marks, and holding pushes removes them (#1692); which of the mountain's vertices is pushed was not printed, `[Hypothesis]` an upper corner just above the eye.
* **A steep facet's vertex keeps its own depth near the ground, too.**
  The same two bounds hold a world prop vertex in no decal tie, at any height, whose facet is steep.
  From near the ground, the snapped ray to a wall's foot grazes the ground plane, which can push the foot far off and lean the wall back behind what stands behind it: BOMB's church nave showed over its tower (#3766; `[Supported Inference]`, the foot depths were not printed; `draw_order.rs` reproduces the mechanism).
* **Everything else slides as before**: a flat facet's vertex within 1 m of the ground plane, any vertex in a decal tie, terrain, the ocean, shapes, shadows, a vertex the slide moves to between 90% and 102% of its own depth, and every vertex of the viewer looks, which `playone_vertex` leaves unsnapped.

## Considered options

* **Every world prop vertex, bounded at 50%, 70% or 90%** ([journal](../../work/2026-12/1684_location-mountain-chevron/journal.md#2026-12-03-a-world-props-slide-that-pulls-a-vertex-nearer-is-bounded)).
  At 90% it removes the chevron and raises `bomb` by 0.0014, but lowers `ctry` by 0.0009: far flat props kept at their own depth lose their tie with the ground and terrain the slide still pulls in, along the horizon of `ctry` 661.
* **Steep facets only, at 90%** ([journal](../../work/2026-12/1684_location-mountain-chevron/journal.md#2026-12-03-the-bound-narrowed-to-steep-facets-or-to-raised-vertices)).
  Keeps most of `bomb`'s gain (+0.0011) but lowers `ctry` and `traintnl`, `location` 276 falling 0.0141, and leaves the chevron's flat middle face to the slide.
* **Raised vertices only, at 70%.**
  Scores within 0.00006 of 90% on every film, `traintnl` −0.00002 against `main`.
* **A bound on the whole world-mesh slide** (#1197).
  Ruled out there, when terrain still slid horizontally: a far surface in the horizontal plane needs the whole slide.
* **A push bound at 105%, 111%, 120% or 150%** ([journal](../../work/2026-12/1692_location-tower-marks/journal.md#2026-12-03-a-raised-world-props-slide-that-pushes-a-vertex-farther-is-bounded)).
  105% and 111% raise six films and lower none, 120% and 150% lower `land` by under 0.0001; 105% clears the marks at 1233 and 1266 and scores within 0.0001 of 102% on every film but `land`, 0.0002 lower, 111% leaves a pixel of them and 150% leaves them all.
* **A push bound at 100%** ([journal](../../work/2026-12/1692_location-tower-marks/journal.md#2026-12-03-the-push-bound-tightened-to-100-and-102)).
  Higher means than 102% on `ctry`, `land`, `traintnl` and `bomb`, lower on `intro` and `location`, and 24 `location` frames fall by 0.0050 to 0.0101.
* **Leave the chevron.**
  Costs nothing and keeps `main`'s scores; the chevron shows over the mountain across ticks 1222 to 1299.

## Consequences

`[Bounded Observation]`, lavapipe, the prototype (`DBG_SLIDE_BOUND=390`) against `main` `a9b2311` ([journal](../../work/2026-12/1684_location-mountain-chevron/journal.md#2026-12-03-the-bound-narrowed-to-steep-facets-or-to-raised-vertices)):

* The chevron is gone at 1233 ([picture](../../work/2026-12/1684_location-mountain-chevron/images/location-1233-prop-slide-bound-390.png)); the target frames' pooled SSIM rises 0.0040 (target index +0.0006), the worst target frame level.
* Film means: `location` +0.0003, `ctry` +0.0001, `land` +0.00005, `traintnl` and `bomb` +0.00004, `balloon` level and `intro` −0.00003; no frame falls by more than 0.005.
* **It does not pass the adoption rule**: no film reaches +0.002 and the target index is under the +0.010 bar, so the rule calls it a negative to revert.
  `[Hypothesis]`: the bars cannot see a defect of 100 to 300 pixels a frame.
  The owner waived the bar for a fix that costs no film more than `intro`'s −0.00003; the score is not read as evidence for the rule.
* The red marks above the chevron are another shape (0x295), and the push bound removes them at 1233 and 1266 ([#1692](https://github.com/neilsh/stunt-reel/issues/1692)).
* The push bound, `[Bounded Observation]`, lavapipe, `DBG_PUSH=102` against `main` `db9feda` ([journal](../../work/2026-12/1692_location-tower-marks/journal.md#2026-12-03-the-push-bound-tightened-to-100-and-102)): `bomb` +0.0014, `ctry` +0.0011, `traintnl` +0.0008, `land` +0.0004, `intro` +0.0003, `location` +0.0002, `balloon` level; no frame falls by more than 0.005 (worst −0.0024).
  No film reaches +0.002 and the marks' few pixels give a target index gain of +0.0001, so it too misses the bars and adopts on the owner's waiver.
  55 frames rise by more than 0.005 (`bomb` 31, `ctry` 7, `intro` 7, `traintnl` 8, `location` 2), not examined; `[Hypothesis]` other far raised props whose faces the slide had pushed behind what they hide.
* A raised vertex kept at its own depth no longer shares the slid depth of a neighbour it is not tied to by a decal; on the films scored that lowers no frame by more than 0.005, `[Hypothesis]` beyond them.
* 16 frames rise by more than 0.005: target frames 1222, 1233 and 1255 by about 0.007, and 13 of `location` 3598 to 3752 by 0.0055 to 0.0335 (3731), not examined; `[Hypothesis]` another far raised prop that the slide had pulled in front.
* The 1 m and 90% are the prototype's values, not tuned further; `draw_order.rs` pins the case with ramps behind a wall, and the push with ramps rising just above the eye in front of a tower.
* The ground-plane test reads the world mesh's model matrix translation `y`, which assumes that matrix is a pure translation, as [ADR 0059](0059-terrain-takes-its-depth-per-fragment-from-its-own-plane.md) does.
* The steep-facet hold, `[Bounded Observation]`, lavapipe, against `main` `8e47cb9` ([journal](../../work/2026-12/3766_church-roof-tower/journal.md#2026-12-28-steep-faces-near-the-ground-keep-their-own-depth)): `bomb` +0.0021, `ctry` and `traintnl` +0.0002, `land` +0.00004, the others level; `location` 276 falls 0.0140 and 298 0.0074, why is not known.
  It misses the bars and adopts on the owner's waiver.
