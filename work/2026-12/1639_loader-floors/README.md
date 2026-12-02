---
title: "Props and actors lean a column left of the capture, and the vertex loaders' floors are not modelled"
started: 2026-12-02
issue: 1639
outcome: "Adopted: each vertex carries its loader's floor (half a unit for OP_VECTORS points and computed cube or quad corners, minus half for negated corners); mean SSIM 0.9586 to 0.9589 on lavapipe. Ruled out as the props' column lean, which stays 1.51, 2.55 and 1.60 to 1."
---

# Props and actors lean a column left of the capture, and the vertex loaders' floors are not modelled

## Handoff

[#1639](https://github.com/neilsh/stunt-reel/issues/1639) is done in [`journal.md`](journal.md).
The loaders' rounding is read from their handlers (`[Established]`, static) and checked on `BOMB`'s traced scenery draws, where the integer replay now reproduces 98% of them (#1587's reproduced 16%).
Counting the loaders' floors in `SodVertex::floor_bias` is adopted, but the column lean on props and actors stays (props 1.51, 2.55 and 1.60 to 1 on `bomb`, `ctry` and `location`).
On `BOMB`'s traced scenery the floors, loaders included, move `PLAYONE`'s points only 0.026 columns left of the exact ones on average, so a per-point floor term does not account for the lean there; `ctry`'s and `location`'s props and the actors were not traced.
[`prop-shape-loss.md`](../../../research/parity/drawing/prop-shape-loss.md#open-questions) open question 1 stays open.
