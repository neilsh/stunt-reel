---
title: "Draw terrain borders as PLAYONE's inclusive spans do"
started: 2026-12-02
issue: 1578
outcome: "Terrain patches are outlined with lines that take their patch's plane depth, pushed 25% farther and held just in front of the ground plane; every reference film rises (lavapipe mean 0.9534 to 0.9562 on main after #1573); the flat ground's far edge now draws a row high where the capture shows a shore strip"
---

# Draw terrain borders as PLAYONE's inclusive spans do

The finding is [`research/parity/terrain-loss.md` § 4](../../../research/parity/drawing/terrain-loss.md#4-land-166-375-terrain-polygons-a-row-narrower-than-playones-spans); the measurements are in [`journal.md`](journal.md), the sweep's figures in `sweeps/`, the pictures in `images/`.
[`switches/DBG_TERRAIN_EDGE.diff`](switches/DBG_TERRAIN_EDGE.diff) is the sweep's switch, which applies at `79d8ca0` and is never committed.

Handoff: done in one PR. Open: the flat ground's outline draws its far edge a row high along `intro`'s shore (the note's open questions).
