---
title: "perf(render): prototype a dedicated lamp draw list for the modern look"
started: 2026-12-31
issue: 3881
outcome: "Dropped: the lamp draw list saved 0.43 ms of timestamped lamp passes on Radeon and did not clear 5% of wall time on either adapter; the patch is unlanded."
---

# perf(render): prototype a dedicated lamp draw list for the modern look

The [journal](journal.md) records the prototype, the interleaved stock and prototype runs on both laptop adapters, the film-sun controls and the drop decision.
[`runs.csv`](runs.csv) holds one row per validated run.
[`run.py`](run.py) runs the interleaved matrix and [`summarize.py`](summarize.py) writes the CSV.
[`prototype.patch`](prototype.patch) is the unlanded prototype.
