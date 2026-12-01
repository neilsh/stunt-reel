---
title: "OP_BLOCK draws a cube, not PLAYONE's screen square"
started: 2026-12-01
issue: 1425
outcome: "Adopted: OP_BLOCK draws as 0xBECE's screen square on the sphere path (VERTEX_FLAG_BLOCK); the sweep raised bomb's far-town ticks 0.0118 SSIM over the cube with no frame down past 0.005."
---

# OP_BLOCK draws a cube, not PLAYONE's screen square

## Status

[`0xA405` and `0xBECE` were read](journal.md#2026-12-01-0xa405-and-0xbece-read): the square is `2h + 1` columns by `2h + 1` rows about the register's projected point.
The [sweep](journal.md#2026-12-01-the-block-square-swept-over-the-seven-films) adopted the square over the cube; the switch and the cube are gone and lavapipe is repinned.
The [census](journal.md#2026-12-01-which-models-and-films-hold-an-op_block) lists the films whose archives hold a `BLOCK`.
Left open: what `0x8010` draws for `0xBECE`'s inverted span (a square wholly beside the view), in [`sod-vm-generators.md`](../../../research/playone-exe/sod-vm-generators.md) § 10.
