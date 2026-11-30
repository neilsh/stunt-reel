---
title: "Classify the six films adversarial now reports as unparseable, and the three silent skips"
started: 2026-11-29
issue: 1276
outcome: "Landed: JASON, MOVIE, PITTS, ROD and TUTORIAL are complete films with filler after their 0xFF epilogue, which the adversarial suite now stops at before calling FilmParser; SR71FLM is truncated on disk and is the suite's one expected truncation (flm.md section 2.3). The three silent skips are reported, and the slice and fidelity lines show parsed and skipped films."
---

# Classify the six films adversarial now reports as unparseable, and the three silent skips

The classification and its evidence are in [`journal.md`](journal.md); the measurement is [`census.py`](census.py), its output [`census.txt`](census.txt).
Left open: how `PLAYONE.EXE` plays the truncated `SR71FLM.FLM` (`flm.md` Q-FLM-11).
