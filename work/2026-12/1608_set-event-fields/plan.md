# Plan: map the `.SET` event record from `STUNT.EXE`'s rule formatter

**Issue:** [#1608](https://github.com/neilsh/stunt-reel/issues/1608).
**Goal:** read, in `STUNT.EXE`'s unpacked image, the code that renders a rule through the templates at `0x19532`–`0x1971e`, and record which record bytes feed each `\N` specifier, per rule shape.
**Method:** static disassembly only, on `build/re/stunt.img` from `corpus/stuntisl/STUNT.EXE` (cloud archives via `mise run cloud-session-start`).

## Hypothesis to test first

The templates number their arguments `\1`, `\2`, `\3`, and the record's clause widths line up with those numbers as byte offsets: a THEN slot is `type, target(+1), secondary(+2), operand(+3)`, and `set flag #\2b to \3b`, `cut to \1o`, `award $\3w` fit that.
An AND clause is `type, operand(+1..+2)`, which fits `flag #\1b = \2b` and `event #\1w`.
The IF clause breaks the pattern: `\1p seconds have elapsed` would read a word at +1, while the byte flips placed the time at `if_operand` (+3).
So either `\N` is a byte offset into the clause and the IF clause is laid out differently from [`set.ksy`](../../../research/formats/auxiliary/set.ksy), or `\N` indexes an argument list the formatter builds, and the formatter's loads are the field map.
The disassembly decides which.

## Steps

1. **Unpack and locate.**
   Unpack `STUNT.EXE` to `build/re/stunt.img`; find the template table's DGROUP base and the code that references it (`mise run re-tool -- xref <exe> --string …` on a template, then on the pointer table if the templates are reached through one).
2. **Read the formatter.**
   Disassemble from the reference; identify the specifier parser (the code that reads `\`, a digit and a type letter) and how the digit becomes a record address.
   Record per letter (`O o b w p t m v x r s`) what width it loads and how it prints.
3. **Read each clause's caller.**
   Find where IF, AND and THEN are formatted: which record pointer each passes, and how the template index is chosen from the type byte (this checks the code tables in [`set-events.md` § 3](../../../research/formats/auxiliary/set-events.md#3-encoding) and names the action codes, handbook open question 3).
4. **Cross-check against the byte flips.**
   Compare each derived field offset with `set.ksy` and the flips in [`set-events.md` § 1](../../../research/formats/auxiliary/set-events.md#1-file-layout-the-event-table-at-0x54); a disagreement is a finding, and where possible settle it with a `TYPESET` dump (the `typeset-flip` oracle) if DOSBox-X is in reach, else record it as open.
5. **Record.**
   Journal entry with the commands and addresses; update [`sets.md`](../../../research/stunt-exe/sets.md) § 3–4 and its open question 1, [`set-events.md`](../../../research/formats/auxiliary/set-events.md) (field map per shape), `set.ksy` names if a field moves, [`set.md`](../../../research/formats/auxiliary/set.md) `[BK-SET-05]`, and [`handbook.md`](../../../research/handbook.md) open question 3 if settled.
   Tiers: a field read from the formatter's loads is `[Established]` for `STUNT.EXE`'s reading of it.
6. **Ship.**
   Fresh review of the diff, `mise run check`, PR, merge when green.

## Stop rule

If the formatter is reached only through a path static reading cannot follow (an overlay, a computed far call), record the part read and what stopped the rest, as the issue allows.
