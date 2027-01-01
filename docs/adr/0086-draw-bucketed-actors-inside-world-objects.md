# Draw bucketed actors inside world objects

## Status

Proposed 2026-12-31 for [#3840](https://github.com/neilsh/stunt-reel/issues/3840#issuecomment-8198998211).
Requires owner approval before implementation.
Would amend [ADR 0081](0081-actors-are-painted-over-each-other-in-the-scenery-walks-order.md) and [ADR 0085](0085-the-modern-look-paints-actors-in-the-games-order.md) for the film camera, and the actor-order bullet of [SPEC § 2.1](../SPEC.md#21-explicit-scope-boundaries--non-goals).

## Context

In [CITY](../../research/playone-exe/scene-walk-actors.md#the-barrel-in-city) the enclosure and the barrel reach the same leaf.
The traced object list contains an instruction between polygon commands for the bucket predicted by the probe.
An order over whole actors cannot express that position.
Applying the single-bucket plane rule cannot separate this pair, and always drawing actors behind the eye first would change unrelated lists.

## Decision

Represent a participating world placement as ordered draw ranges separated by the type-4 instructions its active display list executes.
Use the [walk and bucket rules](../../research/playone-exe/scene-walk-actors.md#3-buckets) to insert the pending actors at those instructions, using placement identity to route the push and the operand to take the head.
Resume the object's draw after each insertion.
Paint an inserted actor, and its shadow where the bucket holds it, over the object's earlier ranges and under its later ones, with no depth test against that object.
Share the resulting order between Mode 13h and Modern under the film camera.
Keep unrelated placements on their existing path and preserve depth tests against unrelated scenery.
Do not submit a participating placement or a consumed actor again through the ordinary pass.

## Alternative: order the bucketed actor among actors only

Move a bucketed actor, in the walk's order, to its leaf between the entries drawn before the object and those drawn after it, and split no object.
A throwaway trial of that at CITY 19098 drew the barrel whole (one frame, the wall picked by hand, not compared with the capture).
The actor would stay depth-tested against the object's own polygons, as today.

## Consequences

The decoder must preserve the instruction's position across branches and the renderer must interrupt batching at a consumed head.
The Modern depth pass and colour pass must agree on coverage there.
A film loaded without scenery cannot supply the placement or its list.
Make the island input explicit in frame comparisons and retain the ordinary list fallback when no island is available.
Do not infer a bucket from a shape id or a negative depth.
