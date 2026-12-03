# Shape decal ties take their depth from their plane in the viewer looks

## Status

accepted 2026-12-03 for [#1689](https://github.com/neilsh/stunt-reel/issues/1689) and [#1712](https://github.com/neilsh/stunt-reel/issues/1712), on the owner's decision to split the fix by look: plane depth for the `Modern` and `Diagnostic` looks, and for the `Mode13h` look a list-order prototype ([#1734](https://github.com/neilsh/stunt-reel/issues/1734)).
Amends `[I5]` of [SPEC § 2](../SPEC.md#i5-coplanar-decal-resolution) for shapes drawn per frame in the viewer looks: their decals tie their base through the plane, not through the depth bias of [ADR 0054](0054-depth-is-reversed-and-infinite.md).
The parity look is unchanged: every film's lavapipe score equals `main`'s pin to its seven places, so no adoption rule applies.

## Context

The `[I5]` pass draws a decal after its base with `GreaterEqual`, no depth write and a hardware bias of 2 depth steps plus twice the triangle's depth slope ([ADR 0046](0046-coplanar-decals-are-drawn-in-an-ordered-pass.md)).
The slope term is what lets a decal tie a base it shares a plane with but not a triangle: two triangles of one plane rasterise depths that part at grazing angles.
It also lets the decal through any other surface within that slope, and seen almost along its plane a triangle's slope is large.
On `intro` 2410 a black decal on the Fokker DR.1's far middle wing (shape `0x7F04`, list ordinal 10), behind the fuselage side the eye sees, shows through it as a dotted line in the parity look ([#1689 journal](../../work/2026-12/1689_decal-slope-leak/journal.md#2026-12-03-the-dots-are-a-wing-decal-let-through-by-the-slope-bias)).
The viewer looks share the bias, and a synthetic tied decal seen 3° above its plane leaks through a nearer wall in `Modern` on `main` (Consequences); at this tick the modern look shows no dots.

Every tolerance tried trades that leak for another:

* a slope scale of 1.0 or less lowers every scored target frame ([#1689 journal](../../work/2026-12/1689_decal-slope-leak/journal.md#2026-12-03-sweep-the-decal-slope-scale));
* a bias clamp and an offset along the view ray clear 2410 by eye, and the 0.3% offset leaks at the near wing's seam on 2399, where the fuselage lies within it (`[Bounded Observation]`, one frame; the clamp was not looked at there) ([#1708 journal](../../work/2026-12/1708_decal-tolerance/journal.md#2026-12-03-clamp-and-view-ray-offset-against-todays-slope-bias)).

A tolerance cannot tell its own base from a surface within it; an exact tie needs none.

The two kinds of look want different answers.
`PLAYONE` paints a shape's polygons in list order with no depth test, so in the parity look the later polygon must win whatever its depth.
That covers the fuselage case (its sides come later than the wing decal) and also `traintnl` 705, where a red decal on the top wing, seen almost edge-on, comes out over a nearer face: there plane depth hid the decal and lost five frames about 0.005 each ([journal](../../work/2026-12/1712_decal-plane-depth/journal.md#2026-12-03-after-1716-traintnls-top-wing-loses-its-red-decal)).
No depth rule takes the painter's side in both, so the parity look's fix is list order, not depth.
The viewer looks draw correct 3D, where a decal belongs on its base and behind anything nearer: an exact tie through the plane is right in both cases.

## Decision

In the `Modern` and `Diagnostic` looks, a shape drawn per frame that holds any vertex in a decal tie (`SodVertex::decal_tie`, set on the filled polygons of a decal and the base it overlaps) draws through two pipelines of its own, `tie_base_pipeline` and `tie_decal_pipeline`:

* **A tie polygon's fragment writes the depth of its own plane along its pixel's ray.**
  The vertex stage passes the polygon's eye-relative plane, from its normal and position, as a flat varying (`tie_plane`); the fragment scales its interpolated eye-relative point onto that plane along the ray from the eye (`tie_depth`), much as terrain takes its plane's depth under [ADR 0059](0059-terrain-takes-its-depth-per-fragment-from-its-own-plane.md).
  A decal and its base then hold the same depth at every pixel, whatever their triangles.
* **A tie decal is a hair nearer, with no hardware bias.**
  Its plane depth is scaled by `1 + 1e-5` (`TIE_DECAL_LEAD`, one `Depth24Plus` step at about 16 m), so a decal whose stored plane rounds a little off its base's still wins, and a surface farther than that in front still covers it.
  Beyond about 16 m the lead is under one depth step, and an exact tie is won by `GreaterEqual` alone.
* **Every other fragment of such a shape keeps today's depth.**
  A fragment off any tie, a line, disc or sphere, a list-ranked polygon ([ADR 0056](0056-sphere-shapes-are-drawn-in-list-order.md)), or a tie whose ray misses its plane writes its rasterised depth, a decal's with today's bias added in the shader (`2 × max(|∂z/∂x|, |∂z/∂y|) + 2 × 2⁻²⁴`), since a pipeline that writes depth cannot take the hardware's.
* **Not for the world, shadows or orthographic views.**
  The world mesh (`attr.z != 0`) and an actor's shadow keep their pipelines and today's bias; so does an orthographic view.
* **The parity look keeps today's pipelines.**
  `Mode13h` aliases the tie pipelines to its base and decal pipelines, so it keeps the slope bias and its leak until a list-order rule replaces it.
* The `Diagnostic` look's tie pipelines run a vertex entry of their own (`vs_diagnostic_tie`): its outline stage has no inter-stage slot left for the plane.

## Considered options

* **A smaller slope scale** (1.5, 1.0, 0.5).
  Ruled out above: at 1.0 the dots go and every scored target frame falls.
* **A bias clamp or a view-ray offset** (#1708).
  Ruled out above: a tolerance leaks at the near wing's seam.
* **A projected-decal test** (sample the base's depth, compare within a tolerance).
  Not run: it is a tolerance too and is expected to fail at the same seam (`[Hypothesis]`).
* **A stencil id per base, its decals matched with no depth test** (prototype B of #489).
  #489 scored it worse than the bias: a worse worst target frame and twice the frames down by more than 0.005 ([comparison](../../work/2026-11/489_ordered-decal-pass/comparison.md#2026-11-13-prototype-a-depth-bias-wins-the-comparison)).
* **Plane depth in the parity look too**, by the owner's waiver of the adoption bar (the first form of this ADR).
  Before #1716 it cleared `intro`'s dots and moved the film means by at most 0.0003 (`ctry` +0.0003, `intro` +0.0003, `bomb` −0.0001); after it, `traintnl` fell 0.0002 with frame 705 down 0.0053, for the painter-order reason above ([journal](../../work/2026-12/1712_decal-plane-depth/journal.md#2026-12-03-after-1716-traintnls-top-wing-loses-its-red-decal)).
* **Leave the leak in the viewer looks.**
  Costs nothing; the viewer looks keep the leak the synthetic test shows.

## Consequences

* The parity look renders as before: `mise run parity` on lavapipe equals `main`'s pins on all seven films.
* In the `Modern` and `Diagnostic` looks a tied decal no longer shows through a nearer surface of its shape: `a_tied_shape_decal_seen_at_a_grazing_angle_stays_behind_a_nearer_wall` fails on `main` in `Modern` at 3° above the decal's plane, near, and passes at 3° to 45° in both looks, near and far.
* The fuselage leak stays in the parity look until the list-order prototype lands.
* **Cost.**
  The viewer looks' tie pipelines were not timed; the parity look's earlier form of them (`fs_main_tie`, since removed) cost 9 to 13% of `intro`'s render time on lavapipe ([journal](../../work/2026-12/1712_decal-plane-depth/journal.md#2026-12-03-adr-0066-implemented-as-tie-pipelines)).
  Writing `frag_depth` turns early depth testing off for those pipelines (general GPU behaviour), and a shape with ties draws its non-tie polygons through them too.
* `[I5]`'s claim that a decal beats any surface within a few depth steps no longer holds for these shapes in the viewer looks: a tie decal beats a surface only within `1e-5` of its depth.
  Each polygon's plane is its own (`compute_polygon_normal` through its vertex), and the decoder ties planes that agree within `1e-4` (`decal_ties`), so a decal whose plane lies behind its base's by more than the lead along a grazing ray would lose to it; such pixels were not looked for, `[Hypothesis]`.
* A decal in no tie (one whose bounds only touch its base's), the world's decals and shadows keep today's bias, and with it the leak.
