---
title: "Distill docs/harness.md"
started: 2026-12-19
outcome: "Dated observations moved verbatim to journal.md, review policy split to docs/harness/review.md and T3 Code notes to docs/harness/t3-code.md, keeping the Route policy and its examples intact under budget"
---
# Distill `docs/harness.md`

[`docs/harness.md`](../../../docs/harness.md) had grown to 31,677 bytes on `feab9c1` against its 20,480-byte budget (`mise run doc-health`, [#2737](https://github.com/neilsh/stunt-reel/issues/2737)).

This distillation:

- moves dated trials, observations and cost anecdotes verbatim into [`journal.md`](journal.md), each cited with `_Source:`;
- moves the review policy and higher-tier refactor rules to [`docs/harness/review.md`](../../../docs/harness/review.md), leaving a summary bullet in `docs/harness.md`;
- moves the T3 Code host observations to [`docs/harness/t3-code.md`](../../../docs/harness/t3-code.md), matching the other harness pages;
- links [`docs/harness/models.md`](../../../docs/harness/models.md#notes) for OpenCode Go model preferences instead of repeating them;
- keeps the `Route:` policy, its template and all seven filled examples checked by `tests/test_pr_lint.py` intact inside `docs/harness.md`.
