---
title: "SP_LIST walks past its child-list terminator"
started: 2026-11-29
issue: 1318
outcome: ""
---

# SP_LIST walks past its child-list terminator

The census in [`journal.md`](journal.md) found that the walker's continuation after an `SP_LIST` terminator reaches placements in the retail `SCENERY.scn`.
The triage stop condition on #1318 applies, so the walker and its fixtures are unchanged and the issue waits for plan review.
Both corpus `simap.cpp` copies continue after the terminator, as the Rust walker does; whether PLAYONE's handler at image `0x1FD0` does is unread.
`census.py` reproduces the count.
