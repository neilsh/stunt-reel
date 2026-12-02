---
title: "Find why BALLOON 232's envelope is turned off the capture's"
started: 2026-12-02
issue: 1546
outcome: "The canopy (paraglider 0x7F08, not the balloon) is off because the camera turns fast within one slice and our player lerps its look-at point where PLAYONE lerps each angle word; a per-word prototype takes tick 232 from SSIM 0.601 to 0.936 but fails the adoption guard elsewhere. Fix: #1556."
---

# Find why BALLOON 232's envelope is turned off the capture's

Research only.
The finding is in the [journal](journal.md) and in [`framing-and-actors.md`](../../../research/parity/drawing/framing-and-actors.md#ruled-out), Ruled out; the fix is [#1556](https://github.com/neilsh/stunt-reel/issues/1556).
