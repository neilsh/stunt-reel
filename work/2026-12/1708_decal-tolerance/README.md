---
title: "Bound the decal tie in metres so a wing decal stops leaking through the fuselage"
started: 2026-12-03
issue: 1708
outcome: "rejected: a bias clamp and a view-ray offset clear intro 2410's dots but leak the wing decal along the fuselage seam; the next round needs decal ownership"
---

# Bound the decal tie in metres so a wing decal stops leaking through the fuselage

Round 2 of [#1689](https://github.com/neilsh/stunt-reel/issues/1689): bound the `[I5]` decal tie in distance instead of in depth slope, so the middle-wing decal of `0x7F04` stops showing through the fuselage on `intro` 2410.
A bias clamp and a view-ray offset were swept against today's bias and none adopts ([journal](journal.md)).

## Handoff

A tolerance lets a decal win over any surface that lies within it, and at 2399 the fuselage near the seam does (`[Bounded Observation]`); a projected-decal test is expected to fail there too (`[Hypothesis]`, not run).
The next round tries ownership: a decal wins only over its own base, as `PLAYONE`'s painter paints it straight after its base.
The two candidates from [#1689's plan](https://github.com/neilsh/stunt-reel/issues/1689#issuecomment-7366147417): cutting each tie base polygon by its decals at decode time (`sod/decal.rs`), or an id per base in a stencil or id target that its decals must match (#489's prototype B).
