---
title: "Flight-test the Seek, Follow and Attach method fields in STUNT.EXE"
started: 2026-12-05
issue: 1830
outcome: "Seek, Follow and Attach flown with debug-x --stunt-set; findings in sets.md § 7.1 and set.md § 3.1; Attach off-axis pitch and Follow roll left open"
---

# Flight-test the Seek, Follow and Attach method fields in STUNT.EXE

**Question**: what a flight of `STUNT.EXE`'s method handlers shows for `dt`, Seek's fast path, the placement clamp, and the Attach and Follow offsets with a pitched or rolled object ([#1830](https://github.com/neilsh/stunt-reel/issues/1830)).

- [`journal.md`](journal.md).
- Landed in [`sets.md`](../../../research/stunt-exe/sets.md) § 7.1 and [`set.md`](../../../research/formats/auxiliary/set.md) § 3.1.
- Left open: Attach with an offset off the object's pitch axis, Follow with a rolled object, and a fast Seek prop's path ([`sets.md`](../../../research/stunt-exe/sets.md) Open question 2).
