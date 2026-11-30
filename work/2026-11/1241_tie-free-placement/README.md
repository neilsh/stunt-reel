---
title: "Place vertices so the GPU and lavapipe agree without losing the pixel-centre gain"
started: 2026-11-29
issue: 1241
outcome: ""
---

# Place vertices so the GPU and lavapipe agree without losing the pixel-centre gain

## Handoff

The three rules of #1239's candidate placement (`VERTEX_BIAS`, x-major 45-degree outlines, the outline cull on the apex's own projection) were built as renderer behaviour with a GPU test each, every test failing without its rule on the GPU ([journal](journal.md#2026-11-29-the-three-rules-as-renderer-behaviour-and-their-tests)).
The seven-film heuristic sweep on the canonical lavapipe does not adopt them: every film's SSIM moves by -0.0003 to +0.0011, short of the +0.002 bar, and the capture holds one target frame of LAND 525 to 532 where the target branch needs three ([journal](journal.md#2026-11-29-the-seven-film-adoption-sweep), [figures](sweeps/tie-free-placement.toml)).
So the branch reverts the change, keeping it as [`switches/placement.diff`](switches/placement.diff), and does not repin `expected/lavapipe.toml`.

The placement moves lavapipe's render 66.0 to 154.2 pixels a tick and brings the GPU-minus-lavapipe SSIM gap within 0.00008 on every film ([`movement.txt`](movement.txt)); the stills of each film's most-moved captured tick are in [`images/`](images/).

Left for the owner, two options ([`lavapipe-pixel-centres.md`](../../../research/parity/lavapipe-pixel-centres.md) Open question 1):
(a) land the placement as a class-agreement change: drop the revert commit `0be2dee6` and repin `lavapipe.toml` on the canonical lavapipe, and the next agreement batch measures it; its SSIM change stays inside the adoption rule's ±0.002 bars;
(b) keep the higher disagreement `expected/agreement.toml` already pins and accepts (#1243), whose `accepted` reason names #1241 and is restated at the next batch that repins.
