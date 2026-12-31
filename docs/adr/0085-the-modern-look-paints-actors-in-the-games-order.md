# The modern look paints actors in the game's order

## Status

accepted 2026-12-28 for [#3809](https://github.com/neilsh/stunt-reel/issues/3809).
The owner answered "Yes, in the modern look too" to "Paint actors in the game's order in the modern look too?" that day ([record](https://github.com/neilsh/stunt-reel/issues/3809#issuecomment-8167325562)).
Amends [ADR 0081](0081-actors-are-painted-over-each-other-in-the-scenery-walks-order.md): its **Every other look and camera keeps the depth buffer between actors** line no longer holds for the Modern look under the film's camera.
Amends [ADR 0066](0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md): the owner's choice of the painter for the parity look only now covers the Modern look too, for actors with a place in the walk's order.
Amends [ADR 0056](0056-sphere-shapes-are-drawn-in-list-order.md): a ranked shape drawn as such an actor in the Modern look is painted in list order.

## Context

`PLAYONE` paints the ground first, then whole actors over each other in the scenery walk's order, each in its own list order.
The Modern look depth-tested actors against each other and against the ground, so films whose sets only look right painted showed faults:

* flat ground hid whatever part of a set piece or a person lay below it ([#3777](https://github.com/neilsh/stunt-reel/issues/3777), [#3788](https://github.com/neilsh/stunt-reel/issues/3788), [#3800](https://github.com/neilsh/stunt-reel/issues/3800));
* a huge shape built around the scene hid what the game paints over it ([#3799](https://github.com/neilsh/stunt-reel/issues/3799), [#3809](https://github.com/neilsh/stunt-reel/issues/3809)).

## Decision

* **Which draws.**
  Actors with a place in the walk's order, in the Modern look under the film's perspective camera.
  An actor without a place, one the game culls among them, and every other camera keep the depth buffer.
  Unlike the parity look, the Modern look still draws a culled actor, since its view can be wider than the game's.
* **Depth first.**
  After the ground and sky, every painted actor is drawn in walk order, depth only, comparing `Always`.
  The last actor painted at a pixel leaves its own true depth there, over the ground's.
  World props, decals, particles and depth-tested actors then test against it.
* **Colour later.**
  At the places the parity look paints them, the same triangles are drawn in the same order comparing `GreaterEqual` and writing no depth, so a later actor covers an earlier one and a nearer wall or particle still hides it.
  The two pipelines share `vs_modern`, whose position is `@invariant`, and the same discards.
* **The other passes.**
  The shadow mask, sun map, lamp glow and occlusion passes draw the painted actors too.
  The cel ink's decal depth does not: the lay already wrote it, and a hidden actor's decals must not overwrite it.

## Consequences

* The Modern look takes over the walk order's faults that the parity look already has ([#3840](https://github.com/neilsh/stunt-reel/issues/3840)).
* A replaced actor's open model carries no paint list, so it keeps the depth test and the ground can still hide it.
* A road decal nearer than a painted actor's part below the ground still covers that part.
* The lamp glow and shadow passes read the last painted actor's depth, so a lamp on, or the shadow test of, a nearer actor painted earlier can show through the one that covers it (read from the code, not rendered).
* Painted decoding stops an actor's polygons welding to each other, so its shapes have more vertices.
* Where a later coplanar piece's side runs along an edge and ends part-way (two of its corners on the edge), the Modern look adds its corner to every polygon with that edge, or true positions leave a hairline gap ([#3893](https://github.com/neilsh/stunt-reel/issues/3893), `sod/seams.rs`).
  Actor shapes alone: the world's copies of a shape, open models and a film's shapes that run `OP_TAP` keep any such gap, as does a shape that would need more than 4096 added corners.
  So does a piece touching an edge at one corner, and every edge of a polygon that cannot take its corners: a Gouraud one, or one no corner of which fans it without an empty or turned triangle.

## Considered Options

* **The parity look's ground lift** (`painted_depth`): it drew an ink line and a shadow band across people where they cross the ground plane.
* **Repaint comparing `Equal`**: where a wall stands between a near actor and a far one painted after it, the wall's depth replaces the far actor's, both repaints fail, and the wall shows through the near actor.
* **Keep the depth buffer**: the faults above stay.
