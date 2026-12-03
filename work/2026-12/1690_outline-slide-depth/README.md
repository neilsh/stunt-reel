---
title: "BALLOON 749: white ticks show inside the flag's red stripes and its grey pole is missing"
started: 2026-12-03
issue: 1690
outcome: "Adopted: an outline quad's corner keeps its floored point's depth, clearing the canopy's ticks and dark mark (every film up, balloon +0.0069); the grey edge is filed as #1703."
---

# BALLOON 749: white ticks show inside the flag's red stripes and its grey pole is missing

The canopy's ticks and dark mark at `balloon` 749 were outline quads that `playone_vertex`'s slide moved off their edges' depth; outline corners now keep it ([journal](journal.md)).
The grey edge is the canopy's end walls, which our facing gate rejects and our depth test hides: [#1703](https://github.com/neilsh/stunt-reel/issues/1703).
Left open: which face owns an edge two faces share ([`truncated-vertices.md`](../../../research/parity/drawing/truncated-vertices.md#open-questions)).
