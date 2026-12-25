---
title: "batch-parity renders community films without their captions"
started: 2026-12-24
issue: 3349
outcome: "The community baseline is re-measured with captions on 629503c: SSIM median 0.9556 (was 0.9215), and all 94 scored films rise"
---

# batch-parity renders community films without their captions

The fix that gives every render the corpus's `PFONT.BIN` landed in [PR 3374](https://github.com/neilsh/stunt-reel/pull/3374).
This folder records the re-measured community baseline, which was also left to do by [the paint-order work](../3411_actor-paint-order/README.md).
The raw scores are [`scores.toml`](../../../research/parity/community/scores.toml); the method and figures are in [`journal.md`](journal.md).
