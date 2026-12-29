# Actor shapes are painted in list order in the parity look

## Status

accepted 2026-12-04 for [#1751](https://github.com/neilsh/stunt-reel/issues/1751); the owner chose to adopt it on 2026-12-04, in the parity look only and without a GPU timing first ([comment](https://github.com/neilsh/stunt-reel/issues/1751#issuecomment-7419647137)).
The prototype is the throwaway switch [`DBG_ACTOR_PAINT.diff`](../../work/2026-12/1736_actor-painter/switches/DBG_ACTOR_PAINT.diff), value 3 ([#1736](https://github.com/neilsh/stunt-reel/issues/1736)).
Amends [ADR 0056](0056-sphere-shapes-are-drawn-in-list-order.md): its **`OP_SORT` is unchanged** bullet and its "A `ZLINETO` line stays unranked" line no longer hold for an actor's shape drawn in the parity look.
Amends [ADR 0046](0046-coplanar-decals-are-drawn-in-an-ordered-pass.md) and `[I5]` Phase 2 of [`SPEC.md`](../SPEC.md): in the parity look an actor's decals are painted at their list place, and the bias decides ties only against other objects.
Amends the **No CPU Software Rasterizer** line of `SPEC.md` § 2.1: inside such a shape the CPU orders the triangles, and the GPU still rasterizes and depth-tests them.
The other decisions of ADRs 0046, 0054 and 0056 stand.
`SPEC.md`, [`render-model.md`](../../research/parity/drawing/render-model.md) and the site guide change in the pull request that changes the renderer.
Amended 2026-12-24 by [ADR 0081](0081-actors-are-painted-over-each-other-in-the-scenery-walks-order.md) for [#3411](https://github.com/neilsh/stunt-reel/issues/3411): under the film's camera, actors are painted over each other in the scenery walk's order, and ADR 0056's ranked actor shapes are painted too.
Amended 2026-12-28 by [ADR 0085](0085-the-modern-look-paints-actors-in-the-games-order.md) for [#3809](https://github.com/neilsh/stunt-reel/issues/3809): the Modern look paints an actor with a place in the walk's order in list order too.

## Context

`PLAYONE` paints a shape's polygons in display-list order, and `SORTON` runs its two branches in the order its facing flag picks ([`render-model.md`](../../research/parity/drawing/render-model.md#2-stage-by-stage) § 2, [`sod-vm-facing.md`](../../research/playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis)).
We draw an actor's shape in the depth buffer, with its coplanar decals in `[I5]`'s biased pass, and three traced frames show where that differs ([`render-model.md`](../../research/parity/drawing/render-model.md#3-where-we-imitate-the-painter) § 3, Near surfaces and Overhangs):

* `intro` 2410: a black decal on the triplane's middle wing shows as dots through the nearer fuselage side, let through by the bias's slope term.
* `traintnl` 705: a red top-wing decal, seen almost edge-on, that the painter draws over a nearer face.
* `traintnl` 1189: the biplane's underside panel, overhanging its base, painted over by the later tail fin behind it.

Each depth rule tried fixed one of these and broke another, because list order decides them in opposite directions:

* a smaller slope scale ([#1689](../../work/2026-12/1689_decal-slope-leak/journal.md#2026-12-03-sweep-the-decal-slope-scale));
* a bias clamp or a view-ray offset ([#1708](../../work/2026-12/1708_decal-tolerance/journal.md#2026-12-03-clamp-and-view-ray-offset-against-todays-slope-bias));
* plane depth for ties ([#1712](../../work/2026-12/1712_decal-plane-depth/journal.md#2026-12-03-after-1716-traintnls-top-wing-loses-its-red-decal));
* a decal only over an area it shares with its base ([#1711](../../work/2026-12/1711_traintnl-sliver-face/journal.md#2026-12-03-a-decal-only-over-a-polygon-it-shares-area-with-swept));
* ADR 0056's ranking applied to actors ([#1734](../../work/2026-12/1734_actor-list-order/journal.md#2026-12-03-rank-every-polygon-of-an-actor-shape)).

ADR 0056 left `OP_SORT` in facing order out because, prototyped without a per-actor painter, it lowered every film; with the painter, inline-first order is what loses (Considered Options).
The #1736 prototype paints each actor in list order inside its true depth against other objects ([journal](../../work/2026-12/1736_actor-painter/journal.md#2026-12-04-a-per-actor-painter-with-facing-order-sort)).

## Decision

* **Which draws.**
  An actor's body draw in the parity look with a perspective camera, of a shape that ADR 0056 does not rank.
  ADR 0056's ranked shapes keep their ranked depth; shadows, per-frame props, the world, orthographic views and the Modern and Diagnostic looks keep the depth buffer, and their decals keep `[I5]`.
* **What the decode keeps.**
  A painted shape's IR carries each triangle's display-list place and each `OP_SORT`'s branch ranges and flag gate.
  Its polygons never share vertices, so each polygon keeps its own outline.
  A `ZLINETO` line takes its list place.
* **The order.**
  Per draw: the visible triangles by list place, each polygon's outline after its fill, and each `SORT`'s two branches swapped where its flag is clear.
  The flag is the draw's register verdict where the register tape models the face, and otherwise the face tested at the eye.
  The fixed part of the order is built when the shape is uploaded; a draw only picks each `SORT`'s branch order by its flag, with no per-draw sort.
* **Depth.**
  These triangles are drawn `Greater` against the depth drawn so far, writing none, so the actor's polygons cover each other in list order and other objects keep true depth.
  Its decal runs go through `[I5]`'s decal pipeline (`GreaterEqual`, the bias, no depth write), so a decal still wins a tie with another object's surface.
  Then the actor's base and decal slices are drawn again, depth only, so later objects test against it; the decals' depth is written too, or objects behind show through a decal whose base is gated off.
* **A posed actor.**
  A `Lit` actor whose new pose keeps its mesh layout takes the new decode's `SORT` gates.

## Consequences

* On lavapipe every reference film's mean SSIM is higher under the prototype than under `main`: `balloon` +0.0051, `intro` +0.0044, `traintnl` +0.0037, `land` +0.0023, `ctry` +0.0014, `bomb` +0.0010 and `location` +0.0004, the last three under the 0.002 noise floor; no frame falls by more than 0.005, the worst by 0.0011, and the judge marks the winner as about within noise ([sweep](../../work/2026-12/1736_actor-painter/sweeps/actor-painter-decal-bias.toml); `[Bounded Observation]`).
  The target frames' pooled index agreement rises by 0.0030, short of the 0.010 bar, so it adopts on the heuristic film-mean branch.
* The three traced frames come out as the capture shows them (`[Bounded Observation]`, by eye).
* The prototype costs 35% more render loop time on `intro` 2380-2440, a close-up, on lavapipe ([summary](../../work/2026-12/1736_actor-painter/actor-painter-summary.md)); the production form's cost is measured in [#1751's work folder](../../work/2026-12/1751_actor-painter-adoption/README.md), and the GPU cost is unmeasured, by the owner's choice.
* Inside a painted shape a polygon's depth no longer decides which of its own polygons shows: a later polygon covers an earlier, nearer one, as in `PLAYONE`.
* An object lying between an actor's earlier near polygon and its later far polygon is covered by the later polygon; a stencil footprint would prevent that, but was not built, and no frame was seen with the case.
* Painted shapes have more vertices, since their polygons no longer weld to each other.
* Faces off the register tape, `REJVEC` and `REJ2D` flags among them, take the float test at the eye.
* Actors still depth-test against each other and against the world; the depth buffer still orders everything between shapes.
* The parity look and the Modern look now order an actor's own polygons differently.

## Considered Options

* **ADR 0056's ranking for actors** (#1734): every film falls under both variants, and one depth per actor draws it over nearer objects.
* **A smaller decal slope scale** (#1689), **a bias clamp or view-ray offset** (#1708), **plane depth for ties** (#1712), **a decal only over a shared area** (#1711): each clears one traced frame and breaks another or a film (Context).
* **The painter with every `SORT` inline first** (variant 1): the target frames' index agreement falls by 0.0024, so facing order is part of the form ([first sweep](../../work/2026-12/1736_actor-painter/sweeps/actor-painter.toml)).
* **The painter with unbiased decals** (variant 2): nine `bomb` frames, 3389 to 3477, fall by up to 0.0164 where an actor's decal loses its tie with a road.
* **A stencil footprint per actor** (the prototype plan's variant 2): not built, since variant 1 passed the gate and the case it separates was not seen.
* **A whole-frame painter**: excluded by `SPEC.md` § 2.1, and on `ctry` a painter of the base geometry with no depth test scored below the depth buffer ([`painter-order.md`](../../research/parity/drawing/painter-order.md)).
* **The painter in the Modern look too**: the owner chose the parity look only; the Modern look keeps the depth buffer and the `[I5]` bias.
