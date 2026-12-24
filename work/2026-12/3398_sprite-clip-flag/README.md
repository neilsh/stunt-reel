---
title: "A very close explosion sprite fills the view where the capture does not show it"
started: 2026-12-24
issue: 3398
outcome: "The parity look draws no sprite whose centre PLAYONE's clip flag rejects"
---

# A very close explosion sprite fills the view where the capture does not show it

In the Mode 13h look under a perspective camera, a sprite whose centre is at or behind the eye, or 256 or more raster pixels from the view centre on either axis, is no longer drawn, as `PLAYONE` skips it (`0xA9E9`).
The plan is [on the issue](https://github.com/neilsh/stunt-reel/issues/3398); the measurements and pictures are in [`journal.md`](journal.md).
