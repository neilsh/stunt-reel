---
title: "INTRO 2410: a dotted black line shows on the biplane's fuselage near the cockpit"
started: 2026-12-03
issue: 1689
outcome: "cause found on intro 2410 and recorded: a triplane wing decal (0x7F04) let through the fuselage by the decal pass's slope bias; a smaller slope scale was swept and rejected, the dots remain"
---

# INTRO 2410: a dotted black line shows on the biplane's fuselage near the cockpit

On `intro` 2410 (one frame, one shape: `[Bounded Observation]`) the dots are a black decal on the middle wing of the Fokker DR.1 triplane, shape `0x7F04` (list ordinal 10), pulled in front of the nearer fuselage side by the `[I5]` decal pass's slope-scaled depth bias where the eye looks along the wing's plane.
A smaller slope scale removes them but lowers index agreement on every scored target frame, and was rejected ([journal](journal.md)).

## Handoff

The dots remain on `main`.
A fix has to let a decal win the tie with its own base without the slope term reaching a nearer surface of the same shape.
Untried candidates, each its own round: a depth-bias clamp on the decal pass (`DepthBiasState::clamp`, today 0, unlimited), or, for an actor's decal, a test against its own base's depth only, as #489's prototype B did (rejected there on its worst target frame).
