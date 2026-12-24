---
title: "Actors are depth-tested, not painted in PLAYONE's walk order"
started: 2026-12-24
issue: 3411
outcome: "The parity look paints actors in PLAYONE's walk order; all seven named community films rise and no reference frame falls by more than 0.005"
---

# Actors are depth-tested, not painted in PLAYONE's walk order

Part C of [#3350's plan](https://github.com/neilsh/stunt-reel/issues/3350#issuecomment-8022370700).
Under the film's own camera the Mode 13h look paints actors over each other in the order the game's scenery walk reaches them.
The decision is [ADR 0081](../../../docs/adr/0081-actors-are-painted-over-each-other-in-the-scenery-walks-order.md); the measurements and pictures are in [`journal.md`](journal.md).

Handoff: the plan asks for the community baseline ([`scores.toml`](../../../research/parity/community/scores.toml)) to be remeasured over all 96 films after this merges.
The seven community means of this change are in [`community-means.csv`](community-means.csv).
