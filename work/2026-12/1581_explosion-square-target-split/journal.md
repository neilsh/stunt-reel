# Journal: correcting #1569's target-frame attribution (#1581)

## 2026-12-02: #1569's target figures split by film

**Question.**
#1569's entries ([the integer square](../1569_explosion-integer-square/journal.md#2026-12-02-the-integer-square-with-and-without-the-blits-sampling-phase), [the sampling phase alone](../1569_explosion-integer-square/journal.md#2026-12-02-the-blits-sampling-phase-alone)) and its README `outcome` give each variant's target-frame mean as `INTRO`'s explosion frames', but the sweeps' targets also held `ctry:851-885`.
How do the figures split by film?

**Method.**
[`split.py`](split.py) reads #1569's figures files and averages, per film, each variant's SSIM and index-agreement differences from the baseline over the scored frames in the target ranges:
`mise exec -- uv run python work/2026-12/1581_explosion-square-target-split/split.py work/2026-12/1569_explosion-integer-square/sweeps/integer-square.toml work/2026-12/1569_explosion-integer-square/sweeps/sampling-phase.toml`.

**Result.**
Of 8 scored target frames, 5 are `INTRO`'s and 3 `CTRY`'s.

| Variant | `INTRO` dSSIM (dIdx), 5 frames | `CTRY` dSSIM (dIdx), 3 frames | Pooled dSSIM, as #1569 quoted |
|---|---|---|---|
| `1`, the integer square | -0.0085 (-0.0063) | +0.0030 (+0.0035) | -0.0042 |
| `2`, the square sampled from the blit's phase | +0.0001 (-0.0006) | +0.0064 (+0.0059) | +0.0024 |
| `3`, the exact quad sampled from the blit's phase | +0.0053 (+0.0044) | +0.0026 (+0.0019) | +0.0042 |

**Verdict.**
Correction: the pooled figures #1569 quotes are right, but they are both films' target frames, not `INTRO`'s explosion frames alone.
Variant `2`'s gain is `CTRY`'s: on `INTRO`'s explosions it is flat, and only variant `3` raises them.
Both verdicts stand: each variant fails or misses on `intro:1508` as recorded.
#1569's `outcome` also gives `intro:1508`'s fall as 0.037, variant `3`'s; variant `2`'s was 0.038.

**Lives in.**
[`sod-animate.md`](../../../research/playone-exe/sod-animate.md), Ruled out.
