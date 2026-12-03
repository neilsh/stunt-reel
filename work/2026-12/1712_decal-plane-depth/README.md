---
title: "Give shape decals and their bases exact plane depth so a decal ties only its own base"
started: 2026-12-03
issue: 1712
outcome: "Plane depth for shape decal ties adopted in the Modern and Diagnostic looks (ADR 0066); the parity look keeps the bias, since its list order decides intro 2410 and traintnl 705 in opposite directions, and gets a list-order prototype on its own issue."
---

# Give shape decals and their bases exact plane depth so a decal ties only its own base

## Handoff

Plane depth covers shapes drawn per frame in the `Modern` and `Diagnostic` looks.
The parity look keeps the slope bias and the fuselage leak; the list-order prototype for actor shapes is #1734.
World decals and actor shadows keep the slope bias in every look.
The render-time cost in the viewer looks was not measured.
