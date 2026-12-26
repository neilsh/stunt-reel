# Journal

## 2026-12-24: community baseline re-measured

**Question.** What do the 96 pixel films score on `main`, with captions drawn?

**Method.** On `629503c` with lavapipe in a 4-core cloud container:
`mise run batch-parity -- --films <batch> --community-evidence --software-only --stages render,score --rerun render --jobs 2 --render-timeout 2400`, then `community-parity collect` and `merge`, then `community-parity compare` with the baseline of 2026-12-23.
The first 72 films ran as twelve batches of six in one background command, which was stopped at its two-hour limit; `twars2-g` and `twars2-h` had also finished before the stop, and the other 22 ran afterwards, two at a time.
`batch-parity` ran without `--data-root`, so `collect` read its output through a temporary link from the data root.

**Result.** [`compare.txt`](compare.txt) has every film's figures.

* Every film has the same `.FLM`, `.ALL`, capture and scored-frame set as in the old baseline.
* All 94 scored films rise in mean SSIM, from +0.0014 (`twars2-j`) to +0.4234 (`ufoact2-devscn23`).
* Five films fall in mean IoU: four by at most 0.00014, and `twars-tw1-2` from 0.9957 to 0.9867.
  A render and score of `twars-tw1-2` with `a5c54c2`, a build from before the paint-order change, has the same IoU 0.9867 and a lower SSIM, 0.9395 against 0.9467 ([`twars-tw1-2.csv`](twars-tw1-2.csv)), so the fall is older than that change; which change made it was not looked into.
* A render takes a median 153 s; the longest, `boz-intro2a`, takes 726 s.

The comparison spans every change since `c22d983`, the captions among them, and does not say which change moved which film.

**Verdict.** Adopted as the advisory baseline.

**Lives in.** [`batch.md`](../../../research/parity/surveys/batch.md#community-baseline).
