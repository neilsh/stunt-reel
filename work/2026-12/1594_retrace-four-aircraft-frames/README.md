---
title: "Four aircraft shading frames do not pair with a traced PLAYONE frame"
started: 2026-12-02
issue: 1594
outcome: "traced past the capture, BOMB 1277 pairs (91.6%) and matches the six frames' result; BOMB 1585, LOCATION 1233 and INTRO 1002 cannot pair under this plan, whose breakpoints space PLAYONE's frames 3 to 5 ticks apart at recurring ticks"
---

# Four aircraft shading frames do not pair with a traced PLAYONE frame

The finding is [`aircraft-shading.md`](../../../research/parity/aircraft-shading.md) section 1 and open question 5; the measurements are in [`journal.md`](journal.md), their raw output in `raw/`.

[`trace.sh`](trace.sh) `<film> <tick> <before> <after>` runs #1552's plan from `<tick> - before` to `<tick> + after` (after `mise run dosbox-x-build`; about 2 to 3 minutes a run in a cloud session), and [`disagree.py`](disagree.py) scores each traced frame against the capture, under `mise exec -- uv run python -I` from this folder; #1552's [README](../1552_aircraft-face-corners/README.md) gives our side's stores and `compare.py`.

Handoff: open question 5; a trace of BOMB 1585, LOCATION 1233 or INTRO 1002 needs fewer breakpoint hits a frame (or none until the capture's tick) so `PLAYONE` draws the frame at it.
