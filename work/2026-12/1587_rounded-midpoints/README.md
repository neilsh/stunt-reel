---
title: "Round shape midpoints as PLAYONE does and test whether it is the props' column lean"
started: 2026-12-02
issue: 1587
outcome: "Adopted: each shape's polygon vertices are drawn moved by its expected PLAYONE floors in its object's register unit; every reference film rose on lavapipe (mean SSIM 0.9575 to 0.9585)."
---

# Round shape midpoints as PLAYONE does and test whether it is the props' column lean

## Handoff

Step 1 of [#1587](https://github.com/neilsh/stunt-reel/issues/1587) is in [`journal.md`](journal.md): on the 16% of `BOMB`'s traced scenery draws the integer replay reproduces, the floors put each shape's points a mean 0.006 to 0.080 columns left and up to 0.077 rows up (one shape 0.001 down), never a whole pixel right or down, and one view-space shift of the whole picture does not stand in for them.
Step 2 is adopted: the decoder stores each vertex's expected floor deficit (`SodVertex::floor_bias`) and the renderer moves the vertex by it in view space, in the object's register unit; every reference film rose ([journal](journal.md#2026-12-02-each-shape-drawn-with-its-own-expected-floors)).
The targeted props' frames gained only 0.0003 in index agreement, so the column lean is still mostly open; the loaders' own floors (`VECTORS`, `IPG`, `TAP`), left out here, are the next term to test.
