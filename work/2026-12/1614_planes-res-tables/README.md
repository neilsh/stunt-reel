---
title: "Find what PLANES.RES's 55 non-model tables 0x7F39-0x7F6F hold"
started: 2026-12-02
issue: 1614
outcome: "Answered: items 0x7F39..0x7F6F are per-aircraft cockpit scripts STUNT.EXE runs as item m + 0x37 (reader 0x380E); flight-block meaning and other opcodes left open in research/stunt-exe/cockpit-scripts.md."
---

# Find what PLANES.RES's 55 non-model tables 0x7F39-0x7F6F hold

Plan (Opus planner, not committed as plan.md): tabulate the 55 tables against the models, find the reader in `STUNT.EXE` from the RES loader's callers, record it in a `research/stunt-exe/` note, and add a `.ksy` only if a layout walks every table to its end.
One entry in [`journal.md`](journal.md); scripts `tables.py`, `all_scan.py`, `vm_find.py` reproduce its figures.
