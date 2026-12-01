---
title: "The modern look draws actor shadows solid black"
started: 2026-12-01
issue: 1473
outcome: "Landed: the modern look darkens the ground under PLAYONE's shadow shape by half with a 1 to 2 Mode 13h pixel soft edge, leaves a caster's own pixels undarkened, keeps Mode 13h stores byte-identical, and costs a median +7.5% of the modern lavapipe loop."
---

# The modern look draws actor shadows solid black

Draws the modern look's actor shadows as a soft-edged darkening of the ground under PLAYONE's shadow shape, per the plan on [#1473](https://github.com/neilsh/stunt-reel/issues/1473).
The record is [`journal.md`](journal.md): the comparison pictures, the clip, and the timings in [`timings.txt`](timings.txt).
