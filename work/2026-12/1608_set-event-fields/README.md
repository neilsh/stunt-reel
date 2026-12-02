---
title: "Map the .SET event record's fields from STUNT.EXE's rule formatter"
started: 2026-12-02
issue: 1608
outcome: "Field map per condition and action read from STUNT.EXE's rule printer and checked with TYPESET; set.ksy, set-events.md and sets.md updated."
---

# Map the .SET event record's fields from STUNT.EXE's rule formatter

**Question**: which bytes of the 67-byte `.SET` event record feed each specifier of `STUNT.EXE`'s rule templates, per rule shape ([#1608](https://github.com/neilsh/stunt-reel/issues/1608)).

**Outcome**: the printer at image `0xCADE` reads `\N` as byte `+N` of a 5-byte IF clause, two 3-byte AND clauses or a 7-byte THEN slot; the IF time and count sit at `+1`, not `+3`; IF `+3` bit 7 is One Shot off; a `change` value is 32 bits; the sound bytes are bitfields; header `0x52` is the THEN slot count.
`TYPESET` agrees except on zoom's scale and method 7.

- [`plan.md`](plan.md), [`journal.md`](journal.md), [`typeset_events.py`](typeset_events.py).
- Landed in [`set-events.md`](../../../research/formats/auxiliary/set-events.md), [`set.ksy`](../../../research/formats/auxiliary/set.ksy), [`set.md`](../../../research/formats/auxiliary/set.md), [`sets.md`](../../../research/stunt-exe/sets.md) and [`handbook.md`](../../../research/handbook.md).
- Left open: the in-flight rule engine, which alone says what the game does with IF `+4` and with zoom's scale.
