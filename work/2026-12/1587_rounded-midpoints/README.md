---
title: "Round shape midpoints as PLAYONE does and test whether it is the props' column lean"
started: 2026-12-02
issue: 1587
outcome: ""
---

# Round shape midpoints as PLAYONE does and test whether it is the props' column lean

## Handoff

Step 1 of [#1587](https://github.com/neilsh/stunt-reel/issues/1587) is in [`journal.md`](journal.md): on the 16% of `BOMB`'s traced scenery draws the integer replay reproduces, the floors lean each shape a mean 0.006 to 0.08 px left and up, never a whole pixel right or down, and one view-space shift of the whole picture does not stand in for them.
Step 2, drawing each shape with its own floors (a per-vertex expected bias in view space, in the shape's register unit, or the integer replay itself), is open; it touches the `SodVertex` seam contract (`changing-seam-contracts`).
