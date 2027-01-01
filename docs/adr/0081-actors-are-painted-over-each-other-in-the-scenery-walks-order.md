# Actors are painted over each other in the scenery walk's order

## Status

accepted 2026-12-24 for [#3411](https://github.com/neilsh/stunt-reel/issues/3411), part C of [#3350](https://github.com/neilsh/stunt-reel/issues/3350).
Amends [ADR 0045](0045-flat-ground-is-painted-in-walk-order.md): in the parity look the ground it paints first still writes depth, but that depth never hides a painted actor.
Amends [ADR 0056](0056-sphere-shapes-are-drawn-in-list-order.md): a ranked shape drawn as an actor in the parity look is painted in list order too.
Amends [ADR 0066](0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md): its **Actors still depth-test against each other** line no longer holds under the film's camera.
Amends the **No CPU Software Rasterizer** line of [`SPEC.md`](../SPEC.md) § 2.1: the CPU orders the actors, and the GPU still rasterizes them.
Amended 2026-12-28 by [ADR 0085](0085-the-modern-look-paints-actors-in-the-games-order.md) for [#3809](https://github.com/neilsh/stunt-reel/issues/3809): the Modern look paints actors in the walk's order too.
Amended 2026-12-28 for [#3845](https://github.com/neilsh/stunt-reel/issues/3845): under the film's camera in the parity look flat ground hides no shadow either.
Amended 2026-12-29 for [#3798](https://github.com/neilsh/stunt-reel/issues/3798): the Modern look draws a giant ground shadow (`is_giant_shadow_caster`, caster at least 1,500 m long) in palette index 0 without haze, fog, rim fog or the soft shadow mask.
It uses the level shadow matrix when present and doubles sphere and block radii.
Its depth is lifted just over flat ground where a perspective view from above `y = 0` meets the plane in front of the eye.
A flat sea-coloured shape casts no ground shadow in a frame with a world ([#3790](https://github.com/neilsh/stunt-reel/issues/3790)).
Amended 2026-12-31 for [#3888](https://github.com/neilsh/stunt-reel/issues/3888) and [#3891](https://github.com/neilsh/stunt-reel/issues/3891): under the film's camera the parity and Modern looks draw a giant ground shadow at its place in the scenery walk, over the scenery walked before it whatever its depth (**Giant shadows** below).
Amended 2027-01-01 for [#3840](https://github.com/neilsh/stunt-reel/issues/3840): an actor with a collision bucket takes a place at its object's leaf (**Buckets** below); drawing it among the object's polygons was [not adopted](0086-draw-bucketed-actors-inside-world-objects.md).

## Context

`PLAYONE` paints whole actors, each over the last, in the order its scenery walk reaches them ([`scene-walk-actors.md`](../../research/playone-exe/scene-walk-actors.md)).
The walk hands one list of actors down the scenery tree.
Partition planes and slopes split it, a leaf's object splits it by depth, and what is left in a list is drawn from far to near by the depth of each slot's position (`0x1B8C`).
The parity look depth-tested one actor against another and against the ground.
Films that build a set from one huge shape around or behind the others then showed the wrong thing: a black room in place of a ship, sea in place of black space.

## Decision

* **Which draws.**
  Actor bodies in the parity look, under a perspective camera that is the film's own and carries the game's view words.
  Every other look and camera keeps the depth buffer between actors.
* **The order.**
  [`ActorWalk`](../../crates/stunt-core/src/world/actor_walk.rs) walks the `SCENERY.scn` tree with each actor's queue entry in the game's integer words, splits the list as each node's handler does and sorts each list as `0x1B8C`'s tree does.
  Depth alone is not the order: a list is split by node first.
* **Buckets.**
  A moving slot's probe records up to two objects whose bucket boxes it overlaps ([`scene-walk-actors.md` § 3](../../research/playone-exe/scene-walk-actors.md#3-buckets)).
  At a recorded object's leaf its entry is painted between the entries behind the object and those in front of it.
  No object is split, so the actor is still tested against that object's polygons by depth.
* **Drawing.**
  After the world, each actor is painted in walk order, in its own list order, writing no depth, so it covers every actor painted before it.
  Its fragments are still tested against the world, so a nearer wall or prop hides it.
  The actors' depths are written after all of them, for what is drawn later.
* **The ground.**
  A painted actor's fragment is tested at the nearer of its own depth and just in front of the ground plane's along the same ray (`painted_depth` in `mode13h.wgsl`), so flat ground never hides an actor.
  The ground still writes depth, so it goes on hiding the part of a prop that reaches below it.
* **Shadows.**
  Under the film's camera in the parity look a shadow is tested as a painted actor is, so flat ground never hides it, whether or not the frame paints any actor.
  Hills and props still hide it, unless it is a giant one.
  Every other look and camera keeps the depth test against the ground.
* **Giant shadows.**
  Under the film's camera in the parity and Modern looks, the shadow of a caster at least 1,500 m long takes a place in the walk among the placed props, by the ground point `PLAYONE` queues it at (`0x19FC`), not by its caster's position ([`SceneFrame::giant_shadows`](../../crates/stunt-core/src/scene/frame.rs)).
  It is painted with no depth test and writes no depth: it covers the props and raised terrain walked before it, and those walked after it are drawn over it.
  A giant shadow is wide enough to hold scenery both nearer and farther than the point it is sorted by, which is where depth and the walk disagree.
  A sprite walked before it is drawn over it all the same, as every other actor is: the capture of `THEM2.FLM` shows such sprites ([`actor-shadow.md` § 8](../../research/playone-exe/actor-shadow.md#8-what-a-wide-shadow-covers)).
  A caster the walk gives no place, or whose ground point the game's cull drops, keeps the depth-tested shadow, and so does every other camera.
* **Sprites.**
  A placed `OP_ANIMATE` sprite takes its place among the actors by the same order, not by depth.

## Consequences

* Under the film's camera in the parity look, an actor farther from the eye covers a nearer one when the walk reaches it later, as in `PLAYONE`.
* A prop the walk draws after a placed sprite is painted over the actors walked before it, as `PLAYONE` paints them.
* A bucketed actor's place among its object's own polygons (slot `+0x1C`, `+0x1D`) is not modelled, and its shadow is drawn with the other shadows.
* The port's probe does not enter nested box lists for a slot with a collision list of its own, so it can miss a bucket the game records.
* Actors in different buckets of one object are sorted together, where the object's display list would order the buckets.
* `OP_ANIMATE` sprites are placed against props as if no slot had a bucket ([`slot_order.rs`](../../crates/stunt-core/src/world/slot_order.rs)).
* `PLAYONE` sends an actor with one bucket that a plane cuts to its centre's side; the port sends it to the eye's side, as it does any cut actor.
* A slot that stops moving keeps its last bucket in `PLAYONE`; the port gives it none.
* The probe now runs for every moving slot: about 2.8 ms more a frame on `CITY` and 0.6 ms on `INTRO` on a cloud container ([journal](../../work/2026-12/3840_barrel-order/journal.md#2027-01-01-the-enclosure-takes-its-place-at-the-leaf)).
* Shadows are drawn before every actor, where the game draws each inside its list.
  So an actor or sprite stays over a giant shadow even where the walk draws it first, and over the props walked between the two.
* Scenery a giant shadow covers keeps its depth, so scenery or an actor drawn later and straight behind it on screen stays black where `PLAYONE` would show it.
* Flat ground is drawn before the giant shadow even where the walk places it after.
* An explosion's spheres show over a giant shadow but take no lamp light there at night.
* Actors against props stay depth-tested, which keeps a whole-scene painter out.
* The painted order is computed per frame on the CPU, over the branches of the tree that hold an actor.
* On the seven community films the plan names, every film's mean SSIM rises over part B's recorded mean, `ufoact2-devscn23` from 0.5795 to 0.9980 and `egalloc-egalloc1` from 0.8807 to 0.9538 ([community means](../../work/2026-12/3411_actor-paint-order/community-means.csv); `[Bounded Observation]`, lavapipe).
* On the seven reference films no scored frame falls by more than 0.001 against `main` ([journal](../../work/2026-12/3411_actor-paint-order/journal.md#2026-12-24-actors-painted-in-the-walks-order)).
* On lavapipe the render loop takes up to 3.6% longer on the two spans timed, and opening the renderer about 70 ms longer ([timing](../../work/2026-12/3411_actor-paint-order/intro-timing-summary.md)).
* Two copies of one wall at one position in `egalloc-egalloc5` are not fully explained: the capture at film tick 7316 shows one copy on top and three other frames are closer to the other, while the walk keeps one order ([journal](../../work/2026-12/3411_actor-paint-order/journal.md#2026-12-24-actors-painted-in-the-walks-order)).

## Considered Options

* **Sort actors by depth alone**: it paints `twars2`'s star box, whose position is behind the eye, last and over everything.
* **A ground that writes no depth**, the plan's first choice: the seven reference films' mean SSIM rose by 0.0023, none of it from the actor order, but 17 frames of `intro` and `ctry` fell by more than 0.005.
  In the two `intro` frames looked at, the walk appears to paint ground strips after a mountain that reaches below them, which only the ground's depth keeps in front.
* **A stencil marking ground pixels**, the plan's fallback: it needs a depth-stencil format through the renderer and a depth-only view for every pass that samples depth.
  `painted_depth` does the same for the flat ground plane with one shader.
* **A whole-frame painter**: excluded by `SPEC.md` § 2.1.
