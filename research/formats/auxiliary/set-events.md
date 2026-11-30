---
summary: "`.SET` event records ([FMT-SET-HEADER]): 67-byte rules from 0x54 (size law, closes on 129 sets), `TYPESET.EXE` operator vocabulary, type-byte encodings, and `change` operand scales read by byte flips."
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
Every offset of `BOMBING.SET` was flipped and re-printed.

**Event fields, by flip.**
Each row is a single-byte flip that changes exactly one printed value; the field names are the ones in [`set.ksy`](set.ksy):

| Field | Flip changes |
|---|---|
| `if_type` | the whole `Event#1` block disappears, or its IF clause changes form |
| `if_object_1` | `If Any Weapon` → `If Any Object` |
| `if_object_2` | `hits …(12)` → `(11)` |
| `if_operand` | the time or count operand when the condition takes one |
| `and_1_type` | `And nothing` → `And it's before 0 seconds` |
| `action_type` (slot 1) | `Then explode` → `Then fade to` |
| `target` (slot 1) | `explode …(11)` → `(12)` |
| `action_type` (slot 2) | `And play` → `And cut to` |
| `sound_routing` (slot 2) | appends `, tape only` |
| `action_type` (slots 3–8) | each turns one `And do nothing` into `And award $0` |

The slot operand columns were read by writing a value into each byte under a known action type.

The `wait` operand (`operand` in a THEN slot) is in 50 Hz ticks, not seconds: 256 reads back as `5.12 seconds`, which is 256/50, and 5 reads back as `0.1 seconds`.
So the authored timebase in the file is the same 50 Hz clock as `[I4]`.

**The `change` operand is scaled by the property.**
Writing `0x4000` — a quarter turn in BAM — into a `change` action's 16-bit operand prints differently for each property in that slot's `secondary_operand` byte:

| Property | Printed for `0x4000` |
|---|---|
| `roll` | `90` |
| `yaw anim` | `-4500` |
| `zoom` | `2.5` |
| `speed` | `1364` |
| `acceleration` | `4261` |

So the operand is a signed 16-bit whose unit belongs to the property, not to the record:

- **Angles** (`roll`, `pitch`, `yaw` and the heading pair) are BAM at 65536 per turn, printed as degrees: `0x4000` is 90°.
- **Anim properties** are that same BAM value read as a per-tick rate and printed in degrees per second at 50 Hz with the sign flipped: `printed = -angle × 50`.
  This holds on 11 of 11 samples from `0x0000` to `0xFFFE`; the single boundary case, `0x8000`, prints `-9000` rather than `+9000` because −180° is normalised to +180° before the sign flip.
- **Scalar properties** carry their own scale, of which only `zoom` is pinned here (`0x4000` → 2.5).
  Enumerating the rest is property work, not event work.

An 11-byte clause header plus eight 7-byte slots is 67 bytes, the record size, and the last slot ends where the prop table starts.
The second AND qualifier's type printed no change when flipped, so `and_2_type` is inferred from the record's spacing rather than observed. `[Supported Inference]`


## 2. Event Operators

`TYPESET.EXE` is the tool that prints a set (`SETINFO.BAT` runs `TYPESET %1.SET > %1.TXT`), so these are the operator names the retail build itself emits.
It renders each rule through printf templates, which makes each operand's width part of the evidence: `\\1O` is an object index, `\\1b` a byte, `\\1w` a word, `\\3t` a time, `\\1m` miles per hour.
`[Established]` as vocabulary; the numeric encodings are in the tables below.

**IF** — `\\1O hits \\2O`, `\\1O crashes`, `\\1p seconds have elapsed`, `weapon count = \\1w`, `never`.

**AND** — `it's before \\1p seconds`, `it's after \\1p seconds`, `event #\\1w has happened`, `event #\\1w hasnt happened`, `flag #\\1b = \\2b`, `flag #\\1b <> \\2b`, `plane's speed < \\1m mph`, `plane's speed > \\1m mph`.

**THEN** — `do nothing`, `award $\\3w`, `play \\s`, `cut to \\1o`, `set time to \\3t`, `finish - \\r`, `change \\1o's \\2v to \\x`, `wait \\3p seconds`, `start recording`, `stop recording`, `stop \\1o`, `kill \\1o`, `explode \\1o`, `fade to \\3w%`, `set flag #\\2b to \\3b`, `modify flag #\\2b by \\3b`, `stop recording if autoediting`.

**The `change` property set (`\\2v`)** — shape, WE position, altitude, SN position, roll, pitch, yaw, roll anim, pitch anim, yaw anim, heading pitch, heading yaw, heading pitch anim, heading yaw anim, speed, acceleration, zoom, watch obj, method, method obj, visibility, collideability, auto zoom, distance.


## 3. Encoding

The numeric values were read off `BOMBING.SET` by writing each value into one type byte and re-printing (§ 1).
`[Supported Inference]` for each table, since every entry was observed rather than inferred.

**IF condition type** (`if_type`): `0` —, `1` hits, `2` crashes, `3` seconds elapsed, `4` weapon count, `5` nothing, `6` it's before, `7` it's after.

**AND qualifier type** (`and_1_type`, `and_2_type`): `0` nothing, `1` it's before, `2` it's after, `3` event happened, `4` event hasn't happened, `5` flag =, `6` flag <>, `7` speed <, `8` speed >.
Values above `8` fall through into the action table below, which is how the two tables sit next to each other in the image.

**THEN action type** (`action_type`, in every slot): `0` do nothing, `1` award $, `2` play sound, `3` cut to, `4` set time, `5` finish, `6` change, `7` wait, `8` start recording, `9` stop recording, `10` stop, `11` kill, `12` explode, `13` fade, `14` set flag, `15` modify flag, `16` stop recording if autoediting.
Values `17` and above print the `change` property names (shape, WE position, altitude, …), again an out-of-range read into the adjacent table rather than a valid action.

The handbook enumerates the authoring actions this table encodes: `CutTo`, `Change` (with roughly twenty sub-parameters — shape, position, altitude, roll/pitch/yaw, speed, acceleration, zoom, watch target, visibility, collideability, autozoom), `Explode`, `Kill`, `Fade`, `Finish`, `Set Flag`, `Set Time`, `Start Rec`, `Stop Rec`, `Start Sound`, `Wait` and `Award $` (*handbook* pp.92–95), behind the triggers `Collision`, `Crash`, `Time` (maximum 655 seconds), `Weapon Count` and the `Never` placeholder (pp.89–90).
A `change` action carries its property in `secondary_operand` and its new value in the 16-bit `operand` (§ 1), so the record carries the sub-parameter directly.

## Ruled out

- *The record as a 55-byte base plus 67 per further event, as 12-byte blocks, or as a table after the props*: the prop-count arithmetic fits those splits equally, and only the flips distinguish them.
- *The four `EVT_*` codes an earlier version of this section listed*: no source in the corpus reproduces them, and the templates in § 2 are the vocabulary the binary actually uses.

## Open questions

- The sign flip for anim properties in § 1 was measured on `yaw anim`; the prop records print roll and pitch anims unnegated ([`set.md` § 3.1](set.md#31-prop-record-table-exact-64-byte-stride-0x40)), so whether a `change roll anim` or `change pitch anim` operand prints negated is open.
- `[BK-SET-03]`, the `change` operand scales of the scalar properties, and `[BK-SET-05]`, the handbook-action to `action_type` catalogue, are tracked in the backlog of [`set.md` § 4](set.md#4-open-questions--analysis-backlog).
