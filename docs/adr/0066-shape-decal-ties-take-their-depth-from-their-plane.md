# Shape decal ties take their depth from their plane

## Status

accepted 2026-12-03 for [#1689](https://github.com/neilsh/stunt-reel/issues/1689) and [#1712](https://github.com/neilsh/stunt-reel/issues/1712), on the owner's decision, which waives the adoption bar for this change (Consequences).
The prototype is a throwaway switch ([`DBG_PLANE.diff`](../../work/2026-12/1712_decal-plane-depth/switches/DBG_PLANE.diff), value `e5`).
Amends `[I5]` of [SPEC § 2](../SPEC.md#i5-coplanar-decal-resolution) for shapes drawn per frame in the `Mode13h` look: their decals tie their base through the plane, not through the depth bias of [ADR 0054](0054-depth-is-reversed-and-infinite.md).
It overrides the adoption rule of [`loop-rules.md`](../../.agents/skills/improving-render-parity/loop-rules.md), under which this change is a recorded negative (below).

## Context

The `[I5]` pass draws a decal after its base with `GreaterEqual`, no depth write and a hardware bias of 2 depth steps plus twice the triangle's depth slope ([ADR 0046](0046-coplanar-decals-are-drawn-in-an-ordered-pass.md)).
The slope term is what lets a decal tie a base it shares a plane with but not a triangle: two triangles of one plane rasterise depths that part at grazing angles.
It also lets the decal through any other surface within that slope, and seen almost along its plane a triangle's slope is large.
On `intro` 2410 a black decal on the Fokker DR.1's far middle wing (shape `0x7F04`, list ordinal 10), behind the fuselage side the eye sees, shows through it as a dotted line ([#1689 journal](../../work/2026-12/1689_decal-slope-leak/journal.md#2026-12-03-the-dots-are-a-wing-decal-let-through-by-the-slope-bias)).

Every tolerance tried trades that leak for another:

* a slope scale of 1.0 or less lowers every scored target frame ([#1689 journal](../../work/2026-12/1689_decal-slope-leak/journal.md#2026-12-03-sweep-the-decal-slope-scale));
* a bias clamp and an offset along the view ray clear 2410 by eye, and the 0.3% offset leaks at the near wing's seam on 2399, where the fuselage lies within it (`[Bounded Observation]`, one frame; the clamp was not looked at there) ([#1708 journal](../../work/2026-12/1708_decal-tolerance/journal.md#2026-12-03-clamp-and-view-ray-offset-against-todays-slope-bias)).

A tolerance cannot tell its own base from a surface within it; an exact tie needs none.

## Decision

In the `Mode13h` look, a shape drawn per frame that holds any vertex in a decal tie (`SodVertex::decal_tie`, set on the filled polygons of a decal and the base it overlaps) draws through two pipelines of its own, `tie_base_pipeline` and `tie_decal_pipeline`:

* **A tie polygon's fragment writes the depth of its own plane along its pixel's ray.**
  The vertex stage passes the polygon's eye-relative plane, from its normal and position, as a flat varying (`tie_plane`); the fragment intersects the ray through its pixel centre with it (`tie_depth`), as terrain does under [ADR 0059](0059-terrain-takes-its-depth-per-fragment-from-its-own-plane.md).
  A decal and its base then hold the same depth at every pixel, whatever their triangles.
* **A tie decal is a hair nearer, with no hardware bias.**
  Its plane depth is scaled by `1 + 1e-5` (`TIE_DECAL_LEAD`, one `Depth24Plus` step at about 16 m), so a decal whose stored plane rounds a little off its base's still wins, and a surface farther than that in front still covers it.
  Beyond about 16 m the lead is under one depth step, and an exact tie is won by `GreaterEqual` alone.
* **Every other fragment of such a shape keeps today's depth.**
  A fragment off any tie, a line or disc, or a tie whose ray misses its plane writes its rasterised depth, a decal's with today's bias added in the shader (`2 × max(|∂z/∂x|, |∂z/∂y|) + 2 × 2⁻²⁴`), since a pipeline that writes depth cannot take the hardware's.
* **Not for the world, shadows, unsnapped or orthographic views.**
  The world mesh (`attr.z != 0`) and an actor's shadow keep their pipelines and today's bias; so does a view that is not the parity look's perspective, or one `unsnapped()` reports.
* **The viewer looks keep today's pipelines.**
  `Modern` and `Diagnostic` alias the tie pipelines to their base and decal pipelines, so they keep the slope bias and its leak; carrying plane depth there is a separate change.

## Considered options

* **A smaller slope scale** (1.5, 1.0, 0.5).
  Ruled out above: at 1.0 the dots go and every scored target frame falls.
* **A bias clamp or a view-ray offset** (#1708).
  Ruled out above: a tolerance leaks at the near wing's seam.
* **A projected-decal test** (sample the base's depth, compare within a tolerance).
  Not run: it is a tolerance too and is expected to fail at the same seam (`[Hypothesis]`).
* **A stencil id per base, its decals matched with no depth test** (prototype B of #489).
  #489 scored it worse than the bias: a worse worst target frame and twice the frames down by more than 0.005 ([comparison](../../work/2026-11/489_ordered-decal-pass/comparison.md#2026-11-13-prototype-a-depth-bias-wins-the-comparison)).
* **Plane depth through the parity look's own base and decal pipelines** (the prototype).
  Scores alike; every base and decal draw of the parity look writes `frag_depth`, the world's included, where these pipelines confine it to shapes with ties.
* **Leave the leak.**
  Costs nothing; a dotted line crosses the fuselage on `intro` 2399 to 2421 that the capture does not show.

## Consequences

`[Bounded Observation]`, lavapipe, the prototype at `e5` against `main` on the seven films ([journal](../../work/2026-12/1712_decal-plane-depth/journal.md#2026-12-03-tie-polygons-take-their-planes-depth)), and the implementation against `main` ([journal](../../work/2026-12/1712_decal-plane-depth/journal.md#2026-12-03-adr-0066-implemented-as-tie-pipelines)):

* In the prototype the dots on `intro` 2399 and 2410 are gone, 2399's seam does not leak, and 2421's box mismatch falls from 5.8% to 5.6%; `intro`'s target frames 2388 to 2421 rise 0.0004 to 0.0009 in index agreement, 2432 holds (−0.00005).
* Film means, prototype: `ctry` +0.0003, `intro` +0.0003, `bomb` −0.0001, the other four within ±0.00003; no frame falls by more than 0.005.
  The implementation's `mise run parity` against `main`'s lavapipe pins gives the same four places: `ctry` +0.0003, `intro` +0.0003, `bomb` −0.0001, the other four within ±0.00003.
* **After #1716 it costs `traintnl`** −0.0002, five frames (661 to 705) falling by about 0.005, 705 by 0.0053: a red decal on the top wing, seen almost edge-on, loses to a nearer face the painter draws before it, which today's slope bias let it beat ([journal](../../work/2026-12/1712_decal-plane-depth/journal.md#2026-12-03-after-1716-traintnls-top-wing-loses-its-red-decal)).
  The painter's list order decides that case and the fuselage's in opposite directions, so no depth rule matches both.
* **It does not pass the adoption rule**: no film reaches +0.002 and the target index (+0.0002) is under the +0.010 bar, so the rule calls it a negative to revert.
  The defect is a few dozen pixels a frame, so no fix of it alone can reach either bar.
  The owner waived the bar for an exact tie, before #1716 showed the `traintnl` cost above; the score is not read as evidence for the rule.
* **Cost.**
  `intro` ticks 2000 to 2600 headless on lavapipe took 4.6 to 4.8 s against `main`'s 4.1 to 4.3 s (+9 to 13%, +10% on the means), about 0.1 s of it compiling the two pipelines.
  Writing `frag_depth` turns early depth testing off for those pipelines (general GPU behaviour), which on lavapipe shades every covered fragment on the CPU; a hardware GPU was not timed.
* A shape with ties draws its non-tie polygons through the same pipelines, so they lose early depth testing too, though their depth is unchanged.
* `[I5]`'s claim that a decal beats any surface within a few depth steps no longer holds for these shapes in the parity look: a tie decal beats a surface only within `1e-5` of its depth.
  Each polygon's plane is its own (`compute_polygon_normal` through its vertex), and the decoder ties planes that agree within `1e-4` (`decal_ties`), so a decal whose plane lies behind its base's by more than the lead along a grazing ray would lose to it; such pixels were not looked for, `[Hypothesis]`.
* A decal in no tie (one whose bounds only touch its base's) keeps today's bias, and with it the leak.
* The `Modern` and `Diagnostic` looks still show the leak.
