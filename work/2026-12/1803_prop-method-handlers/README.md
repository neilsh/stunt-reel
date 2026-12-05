---
title: "Read the six prop method handlers in STUNT.EXE"
started: 2026-12-05
issue: 1803
outcome: ""
---

# Read the six prop method handlers in STUNT.EXE

**Question**: what each prop method handler behind `STUNT.EXE`'s per-tick mover reads and writes ([#1803](https://github.com/neilsh/stunt-reel/issues/1803)).

- [`journal.md`](journal.md).
- Landed in [`sets.md`](../../../research/stunt-exe/sets.md) § 7.1 and [`set.md`](../../../research/formats/auxiliary/set.md) § 3.1.
- Left open: the `TYPESET` and in-flight flips of Seek, Follow and Attach fields, which need DOSBox-X (journal, Fields a TYPESET flip experiment should test).
