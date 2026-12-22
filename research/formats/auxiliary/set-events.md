---
summary: "`.SET` event records ([FMT-SET-HEADER]): 67-byte rules from 0x54 (size law, 129 sets), each clause's operands and `change` scales from `STUNT.EXE`'s printer and rule engine, and type codes."
sidebar_label: ".SET events"
---
# .SET Event Table and Operators

Reference split out of [`set.md`](set.md), the `.SET` specification; § 3.5 and § 3.6 there stand in for the sections below.
Byte layouts are in [`set.ksy`](set.ksy).

## 1. File Layout: the Event Table at `0x54`

The event table comes first, immediately after the 84-byte header, and every event record is the same size:

$$\text{size} = \texttt{0x54} + 67 \times \text{events} + 64 \times \text{props}$$

[`set.ksy`](set.ksy) is the executable definition, including the header field names, the 67-byte record and its eight 7-byte THEN slots; this section does not repeat them.

For `BOMBING.SET` the event table is `0x54`–`0x96` and the props begin at `0x97`, which is exactly the offset the 2004 notes found by deleting a prop. `[Supported Inference]`

**Verification.**
Every set with a printed dump reproduces its own size from its printed counts: BOMBING 8/1 → 663, BOMBING2 7/1 → 599, DRIVING 15/8 → 1580, FIND&HIT 4/2 → 474, FIND&HT2 4/2 → 474, REALISM 39/10 → 3250.
It closes on all 129 sets available locally — 93 under `corpus/` (35 loose, 30 `Maverick`, 21 `Christmas_2025`, 6 `MIC-SETS`, 1 `ClawIsle`) and 36 under `corpus/stuntisl/SETS/` — with no exception, and `0x54 + 67 × num_events` lands on the prop table for each.
Reproduce it with `mise run verify-corpus -- --schema set` and `mise run verify-corpus -- --corpus corpus/stuntisl/SETS --schema set`; `tests/test_set_schema.py` covers the same shape offline.
The sweep stays out of `mise run check`, which is corpus-free by design.

**How this was established.**
`TYPESET.EXE` prints a set, so flipping one byte and re-printing maps a byte to the field it feeds ([§ 6 of the STUNT.EXE note](../../stunt-exe/sets.md)).
Every offset of `BOMBING.SET` was flipped and re-printed, which fixed the record's size and its clause split; the field map below is `STUNT.EXE`'s own reading.

**The field map, from `STUNT.EXE`'s rule printer.**
The printer reads a record as a 5-byte IF clause, two 3-byte AND clauses at `+5` and `+8`, and eight 7-byte THEN slots from `+0x0B`.
Each clause's type byte picks its template by index (§ 3), and a template's `\\N` reads the clause's byte `+N` with the width its letter gives, so a clause's operands overlap by condition or action.
The values tried on one `DUCK.SET` record print the same under `TYPESET`, except the three below.
`[Established]`: read at the printer's code addresses ([`sets.md` § 4](../../stunt-exe/sets.md#4-the-rule-formatter)) and checked against `TYPESET`.

| Clause | Byte | Read as |
|---|---|---|
| IF | `+0` | condition type |
| | `+1` | hits, crashes: first object, signed: −1 any object, −2 any weapon, else a 0-based prop slot |
| | `+2` | hits: the object hit, as `+1` |
| | `+1`–`+2` | seconds elapsed: time in 50 Hz ticks; weapon count: the count |
| | `+3` | bit 7 set clears the editor's One Shot box, so the rule repeats; the editor writes `0x80` or `0`; bits 0–3 are the game's run state (below) |
| | `+4` | read by none of the printer, the editor code read and the rule engine; 0 in all 675 retail records |
| AND | `+0` | qualifier type |
| | `+1`–`+2` | before, after: time in ticks; event happened or not: the event number; speed: `word × 5454 / 65536` mph |
| | `+1`, `+2` | flag `=`, flag `<>`: the flag number and the value, signed bytes |
| THEN | `+0` | action type |
| | `+1` | target object, signed: −1 the IF's first object, −2 its second, else a 0-based prop slot |
| | `+2` | `change`: the property (§ 2 order); set or modify flag: the flag number |
| | `+3`–`+4` | award, fade: a signed word; wait: ticks; set time: the time of day, `(word + 0x8000) × 1440 / 65536` minutes, so 0 is 12:00; finish: the result code; play: the sound |
| | `+3` | set or modify flag: the value, a signed byte |
| | `+3`–`+6` | `change`: the new value, a signed 32-bit word |
| | `+5` | play: bit 7 loop, bit 4 channel (1 or 2), bits 2–3 volume (1–4) |
| | `+6` | play: bit 1 pilot only, else bit 0 tape only |

The finish results are `success`, `general failure`, `too high`, `too low`, `off to the right`, `off to the left`, `too far away`, `too close`, `too early`, `too late`, `missed mark`, `hospital` and `crash OK`, codes 0 to 12, all used by the retail sets.
A time prints as `ticks × 2` hundredths of a second in a 16-bit shift, so 32,767 ticks (655.34 s) is the longest that prints right, the handbook's 655-second limit.

**The `change` value is scaled by the property.**
The printer converts the 32-bit value per property:

| Property | Printed |
|---|---|
| WE, SN position | $(v / 65536 + 10000) \times 10$, editor units, all 32 bits |
| altitude | $-v / 65536 \times 10$ |
| roll, heading pitch | $v_{16} \times 360 / 65536$ degrees; pitch folds to ±180 |
| yaw, heading yaw | the same, negated |
| roll, pitch and heading pitch anim | $v_{16} \times 18000 / 65536$, degrees per second at 50 Hz |
| yaw and heading yaw anim | the same, negated |
| speed | $v_{16} \times 5454 / 65536$, the mph of the AND speed tests |
| acceleration | $v_{16} \times 17045 / 65536$ |
| distance | $v_{16} \times 1280 / 65536$ |
| zoom | $(v_{16} \times 100 + 4096) / 8192$ hundredths, so 8192 per unit; the editor parses input with the inverse |
| watch obj, method obj | $v_{16} + 1$, the printed object number |
| visibility, collideability, auto zoom | 1 if the low byte is nonzero, else 0 |
| method | `Face`, `Free`, `Seek`, `Spot`, `Follow`, `Attach`, empty, `Pilot CP`, `Pilot no CP`, `Left side`, `Right side`, `Rear`, `Bomb`, `Spotter` (0–13) |
| shape | the shape's name |

So positions and altitude carry the prop record's 16.16 coordinates ([`set-props.md` § 1](set-props.md#1-prop-record-table-exact-64-byte-stride-0x40)), watch obj and method obj print `+5`–`+6` as a high word too (0 in all 13 retail slots), and the other properties read only `+3`–`+4`.
Speed, acceleration and distance share the prop record's scales.

**Where `TYPESET` differs.**
It prints zoom `0x4000` as 2.5 where `STUNT.EXE`'s printer gives 2, which is the prop record's 8192 per unit; it names method 7 `general failure`, a finish result name; and it prints 256 ticks as 5.1 seconds where `STUNT.EXE` gives 5.12.
`[Bounded Observation]`: one set and one `TYPESET` build.

_Source: [the rule formatter in STUNT.EXE and a TYPESET check](../../../work/2026-12/1608_set-event-fields/journal.md#2026-12-02-the-rule-formatter-in-stuntexe-and-a-typeset-check)._

**What the game does with a rule.**
`STUNT.EXE` fires the rules itself while flying ([`sets.md` § 7](../../stunt-exe/sets.md#7-the-rule-engine)), from the records in memory, and changes them as it goes:

- **IF `+3` holds the rule's run state.**
  Bit 0 is set when the rule fires and is what `event #N has happened` tests; bit 1 marks a rule paused on a `wait`; bit 2 is set on the tick it fires and moves to bit 3 on the next, so a collision that lasts does not fire a repeating rule again.
  The flight start clears bits 0–6, so the stored ones have no effect: 4 retail records store `0x01`, a has-happened bit left from a flight.
- **A one-shot rule switches itself off** by setting its own IF type to 0, `never`; with bit 7 set the rule stays armed.
- **A seconds-elapsed rule counts its `+1`–`+2` down** by the ticks elapsed and fires when it goes negative; a `wait` copies its ticks to its own `+5`–`+6` and counts them down, then runs the slots after it.
- **A `play` action feeds the film's sound cue**: the id at `+3` and the byte at `+5` are the cue's id and flag byte; bit 1 of `+6` (pilot only) plays it and records nothing, and bit 0 (tape only) records it and does not play it in flight ([`sound-triggers.md`](../audio/sound-triggers.md)).
- **`change` writes one word of the target's actor**, the word at `+3`, except that WE, altitude and SN write `+3`–`+6`; the actor offset per property is the prop record's own field for that property, so speed and distance are one field.
  Visibility, collideability and auto zoom combine the value as bits: the bits in the high byte are cleared, then those in the low byte set, so the retail values `0x0202` and `0x0200` show and hide a prop, and `0x0808` and `0x0800` switch its collision on and off.
  A watch obj change also turns the prop's watch switch on, or off when bit 1 of the value's high byte is set, as it is for −1.
- **The game reads only the low word for every property but the positions and altitude.**
  The 63 retail non-position `change` slots with nonzero `+5`–`+6` hold the high word of a 32-bit value: a negative value's sign in 51, and in 12 a yaw or heading yaw whose 32-bit value lies below −32,768, the same angle once truncated.
- **Zoom is 8192 per unit.**
  `change zoom` writes the actor word the prop record's zoom (`+0x20`) loads into, which the editor's prop panel prints and parses at 8192 per unit, the scale `STUNT.EXE`'s rule printer uses; `TYPESET`'s 2.5 for `0x4000` is its printer's error.
  In flight a camera's zoom is copied from that word at the flight start, except the stunt plane's, which starts at 1.0, and auto zoom caps the zoom it computes at it each tick.
- **Method 7 is not a prop method.**
  The per-tick mover has handlers for methods 0–5 only, and `change method` turns a value above 5 into 1, Free, on every prop but the stunt plane (slot 0); the loader copies a stored method word unchanged, so a prop record with method 7 would jump through a word that is not a handler.
  `STUNT.EXE`'s names for 7–13 (`Pilot CP` to `Spotter`) are the views `TYPESET` lists as `Pilot w/Cockpit` to `Spotter`; `TYPESET`'s `general failure` comes from its method names `Face` to `Attach` running on into the finish results, the next strings in its image.
  No retail prop record or `change method` slot uses a method above 5.

`[Established]` for the code's reading; the corpus counts are over the 36 retail sets.

_Source: [the rule engine and the prop loader in STUNT.EXE](../../../work/2026-12/1618_set-rule-engine/journal.md#2026-12-02-the-rule-engine-and-the-prop-loader-in-stuntexe)._

**The header's `0x52` byte is the THEN slot count.**
`STUNT.EXE`'s loader reads it as the THEN slots per record, 0 read as 4, and reads `11 + 7 × slots` bytes per record into a 67-byte stride; it reads a `num_events` of 0 as 16.
Every known set stores 8, so a record is 67 bytes on disk; whether any build wrote 4-slot sets is unknown.
`[Established]` for the loader's reading.

_Source: [the rule formatter in STUNT.EXE and a TYPESET check](../../../work/2026-12/1608_set-event-fields/journal.md#2026-12-02-the-rule-formatter-in-stuntexe-and-a-typeset-check)._

## 2. Event Operators

`TYPESET.EXE` is the tool that prints a set (`SETINFO.BAT` runs `TYPESET %1.SET > %1.TXT`), so these are the operator names the retail build itself emits.
It renders each rule through printf templates, which makes each operand's width part of the evidence: `\\1O` is an object index, `\\1b` a byte, `\\1w` a word, `\\3t` a time, `\\1m` miles per hour.
`[Established]` as vocabulary; the numeric encodings are in the tables below.

**IF** — `\\1O hits \\2O`, `\\1O crashes`, `\\1p seconds have elapsed`, `weapon count = \\1w`, `never`.

**AND** — `it's before \\1p seconds`, `it's after \\1p seconds`, `event #\\1w has happened`, `event #\\1w hasnt happened`, `flag #\\1b = \\2b`, `flag #\\1b <> \\2b`, `plane's speed < \\1m mph`, `plane's speed > \\1m mph`.

**THEN** — `do nothing`, `award $\\3w`, `play \\s`, `cut to \\1o`, `set time to \\3t`, `finish - \\r`, `change \\1o's \\2v to \\x`, `wait \\3p seconds`, `start recording`, `stop recording`, `stop \\1o`, `kill \\1o`, `explode \\1o`, `fade to \\3w%`, `set flag #\\2b to \\3b`, `modify flag #\\2b by \\3b`, `stop recording if autoediting`.

**The `change` property set (`\\2v`)** — shape, WE position, altitude, SN position, roll, pitch, yaw, roll anim, pitch anim, yaw anim, heading pitch, heading yaw, heading pitch anim, heading yaw anim, speed, acceleration, zoom, watch obj, method, method obj, visibility, collideability, auto zoom, distance.


## 3. Encoding

`STUNT.EXE`'s printer uses each type byte as the index of a template in its clause's table, and the editor's menus offer IF `0`–`4`, AND `0`–`8` and THEN `0`–`16`; a larger value reads on into the next table.
Writing each value into one type byte of `BOMBING.SET` and re-printing with `TYPESET` gave the same tables.
`[Established]`.

_Source: [the rule formatter in STUNT.EXE and a TYPESET check](../../../work/2026-12/1608_set-event-fields/journal.md#2026-12-02-the-rule-formatter-in-stuntexe-and-a-typeset-check)._

**IF condition type** (`if_type`): `0` never, `1` hits, `2` crashes, `3` seconds elapsed, `4` weapon count, `5` nothing, `6` it's before, `7` it's after.

**AND qualifier type** (`and_type`): `0` nothing, `1` it's before, `2` it's after, `3` event happened, `4` event hasn't happened, `5` flag =, `6` flag <> (`STUNT.EXE` prints its font's `0x1E` glyph between the operands), `7` speed <, `8` speed >.
Values above `8` fall through into the action table below, which is how the two tables sit next to each other in the image.

**THEN action type** (`action_type`, in every slot): `0` do nothing, `1` award $, `2` play sound, `3` cut to, `4` set time, `5` finish, `6` change, `7` wait, `8` start recording, `9` stop recording, `10` stop, `11` kill, `12` explode, `13` fade, `14` set flag, `15` modify flag, `16` stop recording if autoediting.
Values `17` and above print the `change` property names (shape, WE position, altitude, …), again an out-of-range read into the adjacent table rather than a valid action.

The handbook names the authoring actions this table encodes: `CutTo`, `Change` (with roughly twenty sub-parameters — shape, position, altitude, roll/pitch/yaw, speed, acceleration, zoom, watch target, visibility, collideability, autozoom), `Explode`, `Kill`, `Fade`, `Finish`, `Set Flag`, `Set Time`, `Start Rec`, `Stop Rec`, `Start Sound`, `Wait` and `Award $` (*handbook* pp.92–95), behind the triggers `Collision`, `Crash`, `Time` (maximum 655 seconds), `Weapon Count` and the `Never` placeholder (pp.89–90).
Matched by name, each handbook action has one code: `Award $` 1, `Start Sound` 2, `CutTo` 3, `Set Time` 4, `Finish` 5, `Change` 6, `Wait` 7, `Start Rec` 8, `Stop Rec` 9, `Kill` 11, `Explode` 12, `Fade` 13 and `Set Flag` 14; the binary adds `do nothing` 0, `stop` 10, `modify flag` 15 and `stop recording if autoediting` 16, which these pages do not list.
`[Supported Inference]`: the codes are the binary's, the pairing with the handbook's names is by wording.
A `change` action carries its property in `secondary_operand` and its new value in the 32-bit `change_value` (§ 1), so the record carries the sub-parameter directly.

## Ruled out

- *The record as a 55-byte base plus 67 per further event, as 12-byte blocks, or as a table after the props*: the prop-count arithmetic fits those splits equally, and only the flips distinguish them.
- *The four `EVT_*` codes an earlier version of this section listed*: no source in the corpus reproduces them, and the templates in § 2 are the vocabulary the binary actually uses.
- *The IF time or count at `+3`*: `STUNT.EXE` reads it at `+1`, the retail sets store it there, and writing `+3` or `+4` changes no printed time ([journal](../../../work/2026-12/1608_set-event-fields/journal.md#2026-12-02-the-rule-formatter-in-stuntexe-and-a-typeset-check)).
- *A 16-bit `change` operand*: positions and altitude print from all 32 bits of `+3`–`+6` ([journal](../../../work/2026-12/1608_set-event-fields/journal.md#2026-12-02-the-rule-formatter-in-stuntexe-and-a-typeset-check)).
- *`+5` and `+6` as a sound volume and a routing byte*: `+5` packs loop, channel and volume, and `+6` the pilot-only and tape-only switches ([journal](../../../work/2026-12/1608_set-event-fields/journal.md#2026-12-02-the-rule-formatter-in-stuntexe-and-a-typeset-check)).
- *Zoom at `TYPESET`'s scale*: the game stores the change in the prop's zoom word, which `STUNT.EXE` prints and parses at 8192 per unit ([journal](../../../work/2026-12/1618_set-rule-engine/journal.md#2026-12-02-the-rule-engine-and-the-prop-loader-in-stuntexe)).
- *Method 7 as a finish result or a valid prop method*: `TYPESET` reads past its method names, the per-tick mover has handlers for 0–5 only, and `change method` turns a prop's method above 5 into Free ([journal](../../../work/2026-12/1618_set-rule-engine/journal.md#2026-12-02-the-rule-engine-and-the-prop-loader-in-stuntexe)).
- *The stale `+5`–`+6` as a second operand*: the game reads only the low word for those properties, and the bytes are the value's high word ([journal](../../../work/2026-12/1618_set-rule-engine/journal.md#2026-12-02-the-rule-engine-and-the-prop-loader-in-stuntexe)).
- *Header `0x52` as a magic constant*: the loader reads it as the THEN slot count ([journal](../../../work/2026-12/1608_set-event-fields/journal.md#2026-12-02-the-rule-formatter-in-stuntexe-and-a-typeset-check)).

## Open questions

1. **Whether a mid-flight `change zoom` shows on a camera without auto zoom.**
   It writes the actor's zoom word, and no in-flight copy of that word to the camera's zoom was found other than the flight start and auto zoom's cap; a DOSBox-X run on a set that changes a camera's zoom would show it.
2. **What methods 6–13 do on the stunt plane**, the one actor that keeps them; no retail set uses them.
3. **What IF `+4` is for.**
   No code found reads it, and every retail record stores 0.
