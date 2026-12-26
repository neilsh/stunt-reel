# Decals write a pushed-back depth before the decal pass

## Status

accepted 2026-12-24 for [#1728](https://github.com/neilsh/stunt-reel/issues/1728).
The owner chose that day to apply it in the Mode 13h look too, although the change does not pass the adoption rule there ([comment](https://github.com/neilsh/stunt-reel/issues/1728#issuecomment-8026143333)).
Amends [ADR 0046](0046-coplanar-decals-are-drawn-in-an-ordered-pass.md): its decal pass still writes no depth, but a draw before it does, which ends its overhang consequence.
Amends `[I5]` Phase 2 of [`SPEC.md`](../SPEC.md).
Amended 2026-12-25 by [ADR 0082](0082-the-modern-look-takes-32-bit-depth.md): the constant is -32 in the modern look.

## Context

A decal writes no depth, so whatever is drawn later and lies behind one with no base under it passes the depth test: later decals, smoke, fireballs and rotor blur ([the reference films](../../work/2026-12/1728_lone-decal-paint-through/journal.md)).
A polygon can be flagged a decal though nothing lies under it, or overhang its base, so no test on the whole polygon finds every such pixel.

## Decision

* **A depth-only draw before each decal pass.**
  The decals are drawn with depth write on, the `[I5]` bias turned away from the eye (`constant: -2, slope_scale: -2.0`) and every colour target masked.
  Where a base lies under the decal it is nearer than the pushed depth and nothing changes.
  Elsewhere the decal's depth now hides what lies behind it.
  The decal pass after it is unchanged, so its bias toward the eye still lets each decal, and a later one in the same plane, win over that depth.
* **Outlines have their own rule**, because a widened line quad does not lie in its face.
  A line that bounds no face (a `ZLINETO`, a lamp) writes no depth.
  An outline corner takes the farthest depth of the three points of the triangle its edge bounds, as decoded rather than as snapped.
* **Left out:** ground shadows, which are paint on whatever is under them, and actors the parity look paints in list order, which write their own depth ([ADR 0066](0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md)).
  The world's decal outlines are a line list and write none.

## Consequences

* A filled decal over nothing, or past its base's edge, now hides what is behind it in all three looks, for props and actors, and so does the outline of a face in one; a `ZLINETO` or a lamp still hides nothing.
* At a graze, an earlier decal's far edge can show, one pixel row wide, through a later decal in its plane that reaches farther, and a later decal's outline can lose part of its width to an earlier fill (synthetic cases; no lost mark was seen in the reference film frames looked at).
* The decals are drawn twice.

## Considered Options

All but the last were tried on the reference films ([journal](../../work/2026-12/1728_lone-decal-paint-through/journal.md)).

* **Only polygons over no base write depth**: leaves every partial overhang.
* **The depth draw at the decal bias toward the eye**: a later decal loses to an earlier one's outline.
* **Filled faces only**: a face seen edge-on is mostly outline and still shows what is behind it.
* **A 32 times steeper slope bias for outlines**: later decals were painted over.
* **An outline corner a further triangle's depth farther**: it closes the far-edge row above, but the rotor blur then shows through the far edge of a wing, on `traintnl` 880.
* **A stencil bit from base coverage**: a stencil format and extra draws, as ADR 0046's rejected prototype B.
