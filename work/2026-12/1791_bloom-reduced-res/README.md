---
title: "perf(render): run modern bloom at reduced resolution"
started: 2026-12-05
issue: 1791
outcome: "modern bloom's first level runs at a quarter of the scene (#1819); a quiet-machine timing was not recorded"
---

# perf(render): run modern bloom at reduced resolution

## Handoff

The branch `claude/1791-bloom-reduced-res` renders the first bloom level at a quarter of the scene (`BLOOM_FIRST_DIVISOR`); the [journal](journal.md) holds the variants, timings and pictures.
The scripts ran from `build/scratch/`, beside a `mise run build-at` binary of `main` named `main-bin`.
PR #1819 merged the quarter-resolution first level; no pick by Neil between the variants is recorded on #1791 or #1819.
Not recorded: a timing on a quiet machine to confirm the cut on both films.
