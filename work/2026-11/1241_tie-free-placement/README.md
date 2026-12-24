---
title: "Place vertices so the GPU and lavapipe agree without losing the pixel-centre gain"
started: 2026-11-29
issue: 1241
outcome: "The outline cull on the polygon's own projections landed by the owner's choice over a heuristic none-adopts (every film +0.0000 to +0.0008, no frame falling by 0.005, LAND's hot ticks gone); the vertex bias stays out: with the x-major diagonals it cost the bottom rows of decals and terrain, and its direction INTRO's horizon row."
---

# Place vertices so the GPU and lavapipe agree without losing the pixel-centre gain

## Handoff

The three rules of #1239's candidate placement were built, swept and reverted: `none adopts`, with 22 frames falling by more than 0.005 ([journal](journal.md#2026-11-29-the-seven-film-adoption-sweep), [`switches/placement.diff`](switches/placement.diff)).
A spike split their effects ([journal](journal.md#2026-11-29-what-the-placements-three-rules-each-do-by-spike)): the cull apex on its own projection made LAND's 16 falls, the bias with the x-major diagonals the other six and the bias INTRO's lost horizon row, and an outline cull on all three corners' own projections kept LAND 529's gain with no frame falling by more than 0.005.
The owner chose that cull (2026-11-29); it is renderer behaviour from `72a98c0a` with three GPU tests, swept to `none adopts` on the heuristic track and landed by that choice, and `e37cb513` repins `expected/lavapipe.toml` ([journal](journal.md#2026-11-29-the-outline-cull-on-the-polygons-own-projections-swept)).
The next agreement batch measures it; on the spike's renders it takes LAND from 50.1 to 19.1 pixels a tick with no tick over 500, and every other film down or level, so the `accepted` reason in `expected/agreement.toml`, which names #1241, is restated then.
Left open: why `PLAYONE` draws no row for LAND 529's back-facing slivers, and a placement that brings the classes together without the bias's lost side ([`lavapipe-pixel-centres.md`](../../../research/parity/lavapipe/lavapipe-pixel-centres.md) Open questions 1 and 2).
