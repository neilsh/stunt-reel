---
title: "Read the six prop method handlers in STUNT.EXE"
started: 2026-12-05
issue: 1803
outcome: "Handler readings in sets.md § 7.1 (#1827); TYPESET flips of Seek, Follow and Attach recorded (#1829); in-flight checks moved to #1830"
---

# Read the six prop method handlers in STUNT.EXE

**Question**: what each prop method handler behind `STUNT.EXE`'s per-tick mover reads and writes ([#1803](https://github.com/neilsh/stunt-reel/issues/1803)).

- [`journal.md`](journal.md).
- Landed in [`sets.md`](../../../research/stunt-exe/sets.md) § 7.1 and [`set.md`](../../../research/formats/auxiliary/set.md) § 3.1.
- Left open: the in-flight checks of Seek, Follow and Attach fields, which need a DOSBox-X flight ([#1830](https://github.com/neilsh/stunt-reel/issues/1830)), and the `typeset-flip` default `--bits` failure ([#1831](https://github.com/neilsh/stunt-reel/issues/1831)).
