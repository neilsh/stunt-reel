---
title: "Find why LOCATION's railway track 1745 sits a row below the capture's"
started: 2026-12-02
issue: 1564
outcome: "The track sits a row low in ours because PLAYONE builds its points by INTV midpoints floored on integer view-space registers of 1/256 m (an integer replay gives all 3,360 traced register words), moving them a mean 0.45 rows up and 0.34 columns left of the exact points our decoder draws; a coarse PLAYONE eye is ruled out, and our eye 1 cm lower stands in for the floors on this shot"
---

# Find why LOCATION's railway track 1745 sits a row below the capture's

The finding is [`prop-shape-loss.md` § 6](../../../research/parity/drawing/prop-shape-loss.md#6-the-railway-tracks-points-are-playones-floored-midpoints) and [`sod-vm-execution.md` § 8.2](../../../research/playone-exe/sod-vm-execution.md#82-vector-accumulator); the measurements are in [`journal.md`](journal.md), their output in `raw/`.
The render stores lived under `build/scratch/frame/location/` (not committed).
[`edge_fit.py`](edge_fit.py) and [`bands.py`](bands.py) read the stores `mise run frame` writes (pass the store glob); [`track_registers.py`](track_registers.py) reads the trace and a `stuntreel sod-trace` listing of `0x06D1`.
[`switches/`](switches/) holds temporary switches, never committed to `crates/`.

Handoff: drawing a shape from `PLAYONE`'s integer view-space registers, or an equivalent per-frame floor, is the follow-up; whether other shapes' midpoints carry the column lean of § 5 is open question 1 of the note.
