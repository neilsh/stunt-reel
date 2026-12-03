---
title: "Give shape decals and their bases exact plane depth so a decal ties only its own base"
started: 2026-12-03
issue: 1712
outcome: "Adopted by owner waiver (ADR 0066): in the parity look a shape's decal ties write their plane's depth through tie pipelines of their own; intro 2399 and 2410 dots gone, film means within 0.0004 (traintnl -0.0002, one frame -0.0053, after #1716), +10% render time on lavapipe."
---

# Give shape decals and their bases exact plane depth so a decal ties only its own base

## Handoff

Plane depth covers shapes drawn per frame in the `Mode13h` look only.
The `Modern` and `Diagnostic` looks, the world mesh's decals and actor shadows keep the slope bias and its leak; carrying plane depth to them is a separate change.
The render-time cost on a hardware GPU was not measured.
