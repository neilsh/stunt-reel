---
title: "Actors PLAYONE culls are still drawn"
started: 2026-12-24
issue: 3410
outcome: "The parity look skips the actors PLAYONE's cull 0x1B0C drops; the reference sweep adopts"
---

# Actors PLAYONE culls are still drawn

Part B of [#3350's plan](https://github.com/neilsh/stunt-reel/issues/3350#issuecomment-8022370700).
In the Mode 13h look under the film's own camera, an actor the game's cull drops is no longer drawn: neither its body nor its sprites.
The measurements and pictures are in [`journal.md`](journal.md).

Handoff to part C: [`ActorCull::queue`](../../../crates/stunt-core/src/world/actor_cull.rs) returns the depth word and its exponent, which the entry sort compares; the frame keeps only the verdict so far (`ActorDraw::culled`).
The seven community means in [`community-means.csv`](community-means.csv) are C's baseline.
