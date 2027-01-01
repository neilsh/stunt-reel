---
title: "Kache 2.6.1 on the Dev Drive"
started: 2026-12-31
outcome: "With incremental compilation disabled and kache executable caching enabled, kache plus the repo seed built a fresh ReFS worktree in 14.1 s and added 1.7 MiB."
---

Compare a fresh local worktree with the repository's target seed, kache 2.6.1, and both.
See the [benchmark journal](journal.md) and [raw measurements](runs.csv).
The [artifact breakdown](artifact-blocks.csv) records the unique blocks added by file type in a repeat of the combined arm.
The [non-incremental run](no-incremental-runs.csv) repeats all three setups with `CARGO_INCREMENTAL=0`.
The [settings runs](kache-settings-runs.csv) compare disabling kache's incremental imports and enabling executable caching with incremental compilation disabled.
The [gate validation](gate-validation.csv) records the real-gate, edit, concurrency, disk and Low-integrity-worktree checks.
