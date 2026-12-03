---
title: "Paint actor shapes in list order in the parity look so decals win as PLAYONE paints them"
started: 2026-12-03
issue: 1734
outcome: "rejected: ranking every actor shape in list order (DBG_ACTOR_ORDER) clears intro 2410's dots but lowers every film; a faithful form needs facing-order SORT, ranked lines and true depth between objects"
---

# Paint actor shapes in list order in the parity look so decals win as PLAYONE paints them

A prototype of [#1734](https://github.com/neilsh/stunt-reel/issues/1734): draw each actor shape in display-list order in the parity look, by ADR 0056's ranking, so that a later polygon covers an earlier one as `PLAYONE`'s painter does.
It was swept and rejected ([journal](journal.md)).

## Handoff

The parity look keeps the `[I5]` slope bias, and `intro` 2410's dots remain.
ADR 0056's form (one near-side depth per shape) cannot carry actors: it draws them over nearer objects and hides their lines.
A form that could would keep true depth between an actor and other objects while painting inside it in list order (for example, a stencil of the actor's depth-tested footprint, then its polygons and lines in list order inside it), and would run its `OP_SORT` branches in facing order, which lowered every film as #1066 prototyped it ([its journal](../../2026-11/1066_sphere-list-order/journal.md#2026-11-27-near-side-depth-clears-locations-forest-sort-in-facing-order-fixes-the-propeller-but-costs-every-film)).
That is an ADR-sized change to [`SPEC.md`](../../../docs/SPEC.md) § 2.1 and the owner's call; no issue is filed for it yet.
