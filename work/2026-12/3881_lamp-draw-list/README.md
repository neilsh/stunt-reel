---
title: "perf(render): prototype a dedicated lamp draw list for the modern look"
started: 2026-12-31
issue: 3881
outcome: "Dropped: the lamp draw list saved 0.39 ms of timestamped lamp passes on Radeon and missed #3881's 5%-above-spread wall bar on both adapters; the patch is unlanded."
---

# perf(render): prototype a dedicated lamp draw list for the modern look

The [journal](journal.md) records the prototype, the interleaved stock and prototype runs on both laptop adapters, the film-sun controls and the drop decision.
[`runs.csv`](runs.csv) holds one row per validated run: unprefixed rows are the first matrix from inside the owner's warning window, and `quiet-` rows are the independent quiet comparison used for the verdict.
[`run.py`](run.py) runs the interleaved matrix and [`summarize.py`](summarize.py) writes the CSV.
[`prototype.patch`](prototype.patch) is the unlanded prototype.
