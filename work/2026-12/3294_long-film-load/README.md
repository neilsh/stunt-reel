---
title: "Web player: a long film's own load still takes 1.3 to 2.6 s when cached"
started: 2026-12-24
issue: 3294
outcome: "The first scene load and outline plan cut 36-41% on ACCIDENT and 25-27% on BACKSTAB (wasm under Node, one cloud container), with the same worlds; a laptop reading is still open."
---

# Web player: a long film's own load still takes 1.3 to 2.6 s when cached

A long film's own load on the open models, left over from [#3252](https://github.com/neilsh/stunt-reel/issues/3252).
The plan is [on the issue](https://github.com/neilsh/stunt-reel/issues/3294#issuecomment-8021153085).

[`journal.md`](journal.md) holds the measurements, timed and checked by [`long-film-bench/`](long-film-bench/run.sh); the current facts are in [`open-model-load.md`](../../../research/render-perf/open-model-load.md).

Still open: a laptop reading of `playerStats` on `ACCIDENT`, several cached loads before and after the deploy.
If that load does not fall clearly or is still too long, the plan's next step is its own issue: show the film from its first stretch and build the rest behind it.
