---
title: "Four aircraft shading frames do not pair with a traced PLAYONE frame"
started: 2026-12-02
issue: 1594
outcome: "traced at other arm ticks and past the capture, BOMB 1277 (91.6%) and LOCATION 1233 (98.9%) pair and match the six frames' result, LOCATION's shade choice being its 8.8 levels; BOMB 1585 and INTRO 1002 stay unpaired over eleven runs each, no run of this plan drawing a frame at their tick"
---

# Four aircraft shading frames do not pair with a traced PLAYONE frame

The finding is [`aircraft-shading.md`](../../../research/parity/aircraft-shading.md) section 1 and open question 5; the measurements are in [`journal.md`](journal.md), their raw output in `raw/`.

[`trace.sh`](trace.sh) `<film> <tick> <before> <after>` runs #1552's plan from `<tick> - before` to `<tick> + after` (after `mise run dosbox-x-build`; about 2 to 3 minutes a run in a cloud session), and [`disagree.py`](disagree.py) scores each traced frame against the capture, under `mise exec -- uv run python -I` from this folder; #1552's [README](../1552_aircraft-face-corners/README.md) gives our side's stores and `compare.py`.

Handoff: open question 5; a trace of BOMB 1585 or INTRO 1002 needs `PLAYONE` to draw a frame at the capture's tick, perhaps with fewer breakpoint hits a frame.
