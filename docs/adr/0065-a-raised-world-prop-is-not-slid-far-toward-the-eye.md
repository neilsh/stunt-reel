# A raised world prop is not slid far toward the eye

## Status

accepted 2026-12-03 for [#1684](https://github.com/neilsh/stunt-reel/issues/1684), on the owner's decision, which waives the adoption bar for this change (Consequences).
The prototype is a throwaway switch ([`DBG_SLIDE_BOUND.diff`](../../work/2026-12/1684_location-mountain-chevron/switches/DBG_SLIDE_BOUND.diff), value `390`).
Narrows, for raised world props, the rule of [`truncated-vertices.md` § 2](../../research/parity/drawing/truncated-vertices.md#2-the-slide-plane) that every world-mesh vertex slides in the horizontal plane through it; the finding is in [`raised-prop-slide.md`](../../research/parity/drawing/raised-prop-slide.md).
It overrides the adoption rule of [`loop-rules.md`](../../.agents/skills/improving-render-parity/loop-rules.md), under which this change is a recorded negative (below).

## Context

`playone_vertex` moves each vertex to the pixel `PLAYONE` truncates it to and slides it along that pixel's ray to a plane through the vertex, the horizontal one for every world-mesh vertex, so the ground, the ocean and flat props keep their depth ties.
A world prop's vertex far off and just below the eye's height lies where that ray grazes the horizontal plane, and truncation toward the centre row, which moves it down when the view is pitched down past it, pulls it far nearer.
On `location` 1222 to 1299 the roof of the tunnel portal on the far side of mountain shape 0x644 (its corners 31.6 to 32.5 m up, 450 to 480 m off, the eye at 34.4 m) slides to about 260 m, in front of the mountain's near face about 365 m off, and draws a white chevron the capture does not show (#1684).
`PLAYONE` paints with no depth buffer and slides nothing, so no rule read out of it decides this; terrain met the same grazing slide in #1197 and takes its depth per fragment instead ([ADR 0059](0059-terrain-takes-its-depth-per-fragment-from-its-own-plane.md)).

## Decision

In every draw of a world prop vertex in the Mode 13h look (`held_prop_slide` in `mode13h.wgsl`):

* **A raised vertex keeps its own depth when the slide pulls it far nearer.**
  A world prop vertex (scenery class `SCENERY_PROP`) in no decal tie, more than 1 m above the ground plane (world height 0), whose slid view depth would be under 90% of its own keeps its snapped pixel at its own clip `z` and `w`.
* **Everything else slides as before**: a vertex within 1 m of the ground plane, one in a decal tie, terrain, the ocean, shapes, shadows, a vertex the slide pushes farther, and every vertex of the viewer looks, which `playone_vertex` leaves unsnapped.

## Considered options

* **Every world prop vertex, bounded at 50%, 70% or 90%** ([journal](../../work/2026-12/1684_location-mountain-chevron/journal.md#2026-12-03-a-world-props-slide-that-pulls-a-vertex-nearer-is-bounded)).
  At 90% it removes the chevron and raises `bomb` by 0.0014, but lowers `ctry` by 0.0009: far flat props kept at their own depth lose their tie with the ground and terrain the slide still pulls in, along the horizon of `ctry` 661.
* **Steep facets only, at 90%** ([journal](../../work/2026-12/1684_location-mountain-chevron/journal.md#2026-12-03-the-bound-narrowed-to-steep-facets-or-to-raised-vertices)).
  Keeps most of `bomb`'s gain (+0.0011) but lowers `ctry` and `traintnl`, `location` 276 falling 0.0141, and leaves the chevron's flat middle face to the slide.
* **Raised vertices only, at 70%.**
  Scores within 0.00006 of 90% on every film, `traintnl` −0.00002 against `main`.
* **A bound on the whole world-mesh slide** (#1197).
  Ruled out there, when terrain still slid horizontally: a far surface in the horizontal plane needs the whole slide.
* **Leave the chevron.**
  Costs nothing and keeps `main`'s scores; the chevron shows over the mountain across ticks 1222 to 1299.

## Consequences

`[Bounded Observation]`, lavapipe, the prototype (`DBG_SLIDE_BOUND=390`) against `main` `a9b2311` ([journal](../../work/2026-12/1684_location-mountain-chevron/journal.md#2026-12-03-the-bound-narrowed-to-steep-facets-or-to-raised-vertices)):

* The chevron is gone at 1233 ([picture](../../work/2026-12/1684_location-mountain-chevron/images/location-1233-prop-slide-bound-390.png)); the target frames' pooled SSIM rises 0.0040 (target index +0.0006), the worst target frame level.
* Film means: `location` +0.0003, `ctry` +0.0001, `land` +0.00005, `traintnl` and `bomb` +0.00004, `balloon` level and `intro` −0.00003; no frame falls by more than 0.005.
* **It does not pass the adoption rule**: no film reaches +0.002 and the target index is under the +0.010 bar, so the rule calls it a negative to revert.
  `[Hypothesis]`: the bars cannot see a defect of 100 to 300 pixels a frame.
  The owner waived the bar for a fix that costs no film more than `intro`'s −0.00003; the score is not read as evidence for the rule.
* The red marks above the chevron are another shape (0x295) and stay ([#1692](https://github.com/neilsh/stunt-reel/issues/1692)).
* A raised vertex kept at its own depth no longer shares the slid depth of a neighbour it is not tied to by a decal; on the films scored that lowers no frame by more than 0.005, `[Hypothesis]` beyond them.
* 16 frames rise by more than 0.005: target frames 1222, 1233 and 1255 by about 0.007, and 13 of `location` 3598 to 3752 by 0.0055 to 0.0335 (3731), not examined; `[Hypothesis]` another far raised prop that the slide had pulled in front.
* The 1 m and 90% are the prototype's values, not tuned further; `draw_order.rs` pins the case with ramps behind a wall.
* The ground-plane test reads the world mesh's model matrix translation `y`, which assumes that matrix is a pure translation, as [ADR 0059](0059-terrain-takes-its-depth-per-fragment-from-its-own-plane.md) does.
