---
title: "fix(render): a barrel and a tree are drawn behind what they should cover in Mode 13h"
started: 2026-12-31
issue: 3840
outcome: "Barrel shows whole at CITY 19098: a bucketed actor takes its place at its object's leaf in the actor order."
---

# fix(render): a barrel and a tree are drawn behind what they should cover in Mode 13h

Can a single-bucket plane split fix the barrel in CITY?
No: the [probe](journal.md) found no plane cutting either actor.
A [live run](journal.md#2026-12-31-the-live-run-takes-the-enclosure-inside-object-0x02da) shows `PLAYONE` drawing the enclosure at a bucket inside object `0x02DA`.
The owner chose to [order it among the actors](journal.md#2027-01-01-the-enclosure-takes-its-place-at-the-leaf) and not to split the object ([ADR 0086](../../../docs/adr/0086-draw-bucketed-actors-inside-world-objects.md), not adopted).
The tree belongs to [#3820](https://github.com/neilsh/stunt-reel/issues/3820).
