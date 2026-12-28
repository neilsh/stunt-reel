---
title: "What did impact dust cost a frame, and what does it cost with indexes?"
started: 2026-12-28
issue: 3759
outcome: "Indexing the ground cover and the placements' bounds took impact_draws from 2.9 to 0.19 ms a frame with dust up, after the first, on SZ3, with the same colours and placements."
---

# What did impact dust cost a frame, and what does it cost with indexes?

The plan is on the issue; [`journal.md`](journal.md) holds the measurement.

| File | What it is |
|---|---|
| [`probe.py`](probe.py) | Adds the scratch timers, and the old paths beside the new ones, to a checkout. |
| [`time.py`](time.py) | Runs the two probe builds and prints the table. |
| [`rounds.csv`](rounds.csv) | Each part's time on each dust tick of the five rounds. |
