---
title: "Draw each pinned page's labelled rotor and propeller arm"
started: 2026-12-03
issue: 1726
outcome: "Adopted on the evidence track: each labelled LOCATION, TRAINTNL and INTRO page draws its arm from research/parity/arm-labels.toml (7580 relabelled solid), +0.0015597, +0.0008276, +0.0016768; lavapipe repinned."
---

# Draw each pinned page's labelled rotor and propeller arm

Draws each pinned page's rotor or propeller arm from #1679's labels, kept in a hash-pinned sidecar table the parity pipeline reads.
The experiment is in [`journal.md`](journal.md); the temporary switch in [`switches/`](switches/).

## Handoff

Done in this PR.
A recapture of `LOCATION`, `TRAINTNL` or `INTRO` makes parity refuse that film until its pages are labelled again; the labelling script is `work/2026-12/1679_pass-log/label_arms.py`, not yet a task.
