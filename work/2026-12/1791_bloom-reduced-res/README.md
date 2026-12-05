---
title: "perf(render): run modern bloom at reduced resolution"
started: 2026-12-05
issue: 1791
outcome: ""
---

# perf(render): run modern bloom at reduced resolution

## Handoff

The branch `claude/1791-bloom-reduced-res` renders the first bloom level at a quarter of the scene (`BLOOM_FIRST_DIVISOR`); the [journal](journal.md) holds the variants, timings and pictures.
The scripts ran from `build/scratch/`, beside a `mise run build-at` binary of `main` named `main-bin`.
Left: Neil picks the variant from the pictures, and a timing on a quiet machine would confirm the cut on both films.
