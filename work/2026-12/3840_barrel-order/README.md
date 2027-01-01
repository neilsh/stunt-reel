---
title: "fix(render): a barrel and a tree are drawn behind what they should cover in Mode 13h"
started: 2026-12-31
issue: 3840
outcome: ""
---

# fix(render): a barrel and a tree are drawn behind what they should cover in Mode 13h

Can a single-bucket plane split fix the barrel in CITY?
The [probe](journal.md) found no plane cutting either actor.
A [live run](journal.md#2026-12-31-the-live-run-takes-the-enclosure-inside-object-0x02da) shows `PLAYONE` drawing the enclosure at a bucket inside object `0x02DA`, as the ADR describes.
The next step is owner review of [ADR 0086](../../../docs/adr/0086-draw-bucketed-actors-inside-world-objects.md) and the [implementation plan](plan.md).
The tree belongs to [#3820](https://github.com/neilsh/stunt-reel/issues/3820).
