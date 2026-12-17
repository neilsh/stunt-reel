---
title: "Open models: 72 houses and lots draw the wrong house or look"
started: 2026-12-17
issue: 2520
outcome: ""
---

# Open models: 72 houses and lots draw the wrong house or look

The plan is the cluster plan on [#2520](https://github.com/neilsh/stunt-reel/issues/2520#issuecomment-7817633000), approved by Neil on 2026-12-17 (C1-C3 as recommended).

## Handoff

- Three-sample draft: `0x0697` (`low_block` + `lawn`), `0x06B2` (`house` + `lawn`), `0x0675` (`hut` in the `modern` style, an octagon).
  The other rows wait for Neil's go (#2740).
- `lawn` and `plaza` (`recipes/building/ground.rs`) run last in the design, after the other features, so the chequer roof and rising features never land on the ground slab.
  This departs from the plan's "before the rising features".
- `house` no longer carries the hospital `H` sign (S1); the existing `house` rows redraw.
