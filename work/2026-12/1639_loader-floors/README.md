---
title: "Props and actors lean a column left of the capture, and the vertex loaders' floors are not modelled"
started: 2026-12-02
issue: 1639
outcome: "Adopted: each vertex carries its loader's floor (half a unit for OP_VECTORS points and computed cube or quad corners, minus half for negated corners); mean SSIM 0.9586 to 0.9589 on lavapipe. The column lean stays (props 1.51, 2.55 and 1.60 to 1); on BOMB's traced scenery the floors move points only a mean 0.026 px left."
---

# Props and actors lean a column left of the capture, and the vertex loaders' floors are not modelled

## Handoff

[#1639](https://github.com/neilsh/stunt-reel/issues/1639) is done in [`journal.md`](journal.md).
The loaders' rounding is read from their handlers (`[Established]`, static) and checked on `BOMB`'s traced scenery draws, where the integer replay now reproduces 98% of the draws of film ticks 200 to 300.
Counting the loaders' floors in `SodVertex::floor_bias` is adopted, but the column lean on props and actors stays (props 1.51, 2.55 and 1.60 to 1 on `bomb`, `ctry` and `location`).
On `BOMB`'s traced scenery the floors, loaders included, move `PLAYONE`'s points a mean 0.026 columns left of the exact ones, against the roughly 0.1 px that balances the lean; `ctry`'s and `location`'s props and the actors were not traced.
[`prop-shape-loss.md`](../../../research/parity/drawing/prop-shape-loss.md#open-questions) open question 1 stays open.
