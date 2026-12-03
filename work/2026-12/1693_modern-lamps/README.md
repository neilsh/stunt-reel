---
title: "Draw OP_DOT lamps as glowing sprites in the modern look"
started: 2026-12-03
issue: 1693
outcome: ""
---

# Draw OP_DOT lamps as glowing sprites in the modern look

In the modern look, each `OP_DOT` lamp is a round disc whose centre mixes toward white, so `--bloom` haloes it; the Mode 13h and diagnostic looks keep the pixel.
Sizes, core mix and flicker are the `LAMP_*` constants in `mode13h.wgsl`, the defaults the issue's plan adopted, for Neil to tune against the pictures in the [journal](journal.md).
