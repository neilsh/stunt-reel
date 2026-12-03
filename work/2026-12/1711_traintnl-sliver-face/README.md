---
title: "TRAINTNL 1189: a sliver face's red outline shows on the biplane's underside where PLAYONE draws the underside"
started: 2026-12-03
issue: 1711
outcome: "Found: column 160 is the tail fin, edge-on behind the underside's centre panel, a decal over no base that writes no depth, so the later fin decal paints over it. Ruled out: flagging a decal only over a polygon it shares area with (bomb -0.0022). No renderer change; the overhang is a new issue."
---

# TRAINTNL 1189: a sliver face's red outline shows on the biplane's underside where PLAYONE draws the underside

Column 160's red at `TRAINTNL` 1189 is the tail fin's face 94, seen edge-on behind the underside's centre panel, face 42.
The decoder flags face 42 a decal of the lower wing's halves, in whose plane it lies, though no polygon lies under it; so it writes no depth and the fin, a later decal, paints over it ([journal](journal.md)).
Drawing face 42 as base geometry gives the capture there; flagging a decal only over a polygon it shares area with does so too, but fails the film-mean guard on `bomb` and is not adopted.
No renderer change here; the overhang is a new issue.
