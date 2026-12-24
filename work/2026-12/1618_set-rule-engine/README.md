---
title: "Read STUNT.EXE's in-flight rule engine to settle zoom's scale, method 7 and the unexplained .SET bytes"
started: 2026-12-02
issue: 1618
outcome: "Read STUNT.EXE's rule engine and prop loader: zoom is 8192 per unit, method 7 is a view name with no prop handler, IF +3 holds run state, the stale change bytes are a truncated high word, and three of BK-SET-02's unknowns are game state."
---

# Read STUNT.EXE's in-flight rule engine to settle zoom's scale, method 7 and the unexplained .SET bytes

**Question**: what `STUNT.EXE` does with a `.SET` rule's fields while flying, and with the prop bytes `TYPESET` prints nothing for ([#1618](https://github.com/neilsh/stunt-reel/issues/1618)).

- [`plan.md`](plan.md), [`journal.md`](journal.md).
- Landed in [`set-events.md`](../../../research/formats/auxiliary/set-events.md), [`set.md`](../../../research/formats/auxiliary/set.md), [`sets.md`](../../../research/stunt-exe/sets.md) § 7 and the [`set.ksy`](../../../research/formats/auxiliary/set.ksy) docs.
- Left open: whether a mid-flight `change zoom` shows on a camera without auto zoom (a DOSBox-X run), what methods 6–13 do on the stunt plane, IF `+4`, what prop `+0x18` draws, and prop `+0x35`–`+0x3D`.
