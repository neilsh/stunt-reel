---
title: "SP_LIST walks past its child-list terminator"
started: 2026-11-29
issue: 1318
outcome: "Stopped at the census: continuing after an SP_LIST terminator adds placements in the retail SCENERY.scn, so the walker is unchanged and the issue waits for plan review."
---

# SP_LIST walks past its child-list terminator

The census in [`journal.md`](journal.md) found that the walker's continuation after an `SP_LIST` terminator reaches placements in the retail `SCENERY.scn`.
The triage stop condition on #1318 applies, so the walker and its fixtures are unchanged.
`census.py` reproduces the count.
