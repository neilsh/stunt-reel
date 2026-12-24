---
title: "Our backdrop's one-row-low shift is unmeasured since #1064, #1553 and #1556"
started: 2026-12-02
issue: 1638
outcome: "control: on current main (fc49d38, canonical lavapipe) a page shift wins or ties on 4 of 69 readout ticks, against 23 on 2026-11-23, so a page shift no longer wins the one-row-low shift (dy -1 on 1 tick, against 13); open question 5 closed"
---

# Our backdrop's one-row-low shift is unmeasured since #1064, #1553 and #1556

Issue #1638, measurement only: #990's `register` run, repeated on current `main` on the canonical lavapipe, plus an `edges` run for the sign per half of the frame.
The method and figures are in [`journal.md`](journal.md), the raw output in [`register-backdrop.txt`](register-backdrop.txt), [`register-with-props.txt`](register-with-props.txt) and [`edges.txt`](edges.txt), and the finding in [`framing-and-actors.md`](../../../research/parity/drawing/framing-and-actors.md) § 4.
To rerun, `mise run parity -- --software-only` with `VK_DRIVER_FILES` set to the lavapipe ICD, then `mise exec -- uv run python work/2026-11/990_bg-misregistration/run_register.py ctry,intro,land,balloon,traintnl,bomb,location [--with-props]`, `python work/2026-11/990_bg-misregistration/classify.py <output>`, `mise exec -- uv run python work/2026-12/1638_backdrop-row-shift/run_edges.py` and `python work/2026-12/1638_backdrop-row-shift/tally_edges.py <edges output>`.
