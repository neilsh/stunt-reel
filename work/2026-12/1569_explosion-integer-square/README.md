---
title: "Place OP_ANIMATE sprites by PLAYONE's integer square"
started: 2026-12-02
issue: 1569
outcome: "Ruled out for now: PLAYONE's integer square on our view lowered INTRO's explosion frames by 0.0042 SSIM; the blit's sampling phase raised them by up to 0.0042 but intro:1508 fell 0.037, past the per-frame guard, because the capture's square there sits left of and above ours. Code reverted; sod-animate.md records the blit's phase and the negative."
---

# Place OP_ANIMATE sprites by PLAYONE's integer square

Journal: [`journal.md`](journal.md).

## Handoff

Neither candidate adopted (two rounds, lavapipe).
Sweep either again (`switches/DBG_SPRITE_SQUARE.diff` applies on `fad9ca3`) once our view and slot clock put the square where `PLAYONE`'s is: #1566's unexplained BAM and the capture's slot clock at `intro:1508`.
