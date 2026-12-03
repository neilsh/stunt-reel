---
title: "TRAINTNL 1189: a scenery prop's red line shows through the biplane's underside"
started: 2026-12-03
issue: 1691
outcome: "The prop is not ordered wrong: it shows where our plane draws nothing, six pixels of it where the span clip drops the underside's walked fragments; the rest went to #1702."
---

# TRAINTNL 1189: a scenery prop's red line shows through the biplane's underside

The scenery walk draws the tunnel portal before the biplane, and no actor fragment at TRAINTNL 1189 loses the depth test to a world prop, so walking 3D actors against props would not change these pixels: [journal](journal.md).
The gaps in the underside's coverage, and the red column, are [#1702](https://github.com/neilsh/stunt-reel/issues/1702).
