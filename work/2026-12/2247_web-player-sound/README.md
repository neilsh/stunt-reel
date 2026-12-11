---
title: "The web player plays no sound"
started: 2026-12-11
issue: 2247
outcome: "The web player plays a film's own type-0 and type-2 samples at their cues (PR for #2247); the kit films stay silent, their archives holding only PC-speaker stubs."
---

# The web player plays no sound

The web player plays the sound cues of a film's own `.ALL` through WebAudio, after the viewer turns Sound on.
How `PLAYONE.EXE` stores and plays the samples was read statically: [`journal.md`](journal.md), recorded in [`all.md` § 3.3](../../../research/formats/all.md#33-audio-sample-chunks-0xc0000xcfff) and [`flm.md` § 3.6](../../../research/formats/flm.md#36-audio-cue-event-dispatch).

Left open: the type-1 banked samples (244 corpus chunks) play silent; music and stand-in sounds for films without samples are out of scope.
