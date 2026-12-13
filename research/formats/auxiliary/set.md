---
summary: "`.SET` stage ([FMT-SET-HEADER]): 84-byte header (time of day, initial view), 67-byte events, one 64-byte record per occupied prop slot; prop flags; collision windows are shapes."
sidebar_label: ".SET scenery & world layout"
---
# Specification: .SET Scenery & World Layout Format

## 1. Overview & File Identification

A `.SET` file is a complete *Stunt Island* scene: the stage's global settings, its props and its scripted events.
Of the game's three executables only `STUNT.EXE` reads and writes it (`TYPESET.EXE`, a retail utility, also reads it); the string evidence is in [`research/stunt-exe/sets.md`](../../stunt-exe/sets.md).
Neither `makeone.img` nor `playone.img` contains the `.SET` string — both reference only `VAULT\*.TKE`, `VAULT\*.FLM`, `VAULT\SPOOL.$$$` and `VAULT\*.*` — so the film linker and the player reach a set through the `.ALL` archive rather than by opening the file.

- **Magic bytes:** none.
  A set begins with an ASCII stunt name (`0x00`–`0x1D`), and every known set stores `0x08` at `0x52`, the THEN slot count (§ 2.1).
- **Storage:** loose files in `SETS\` or `VAULT\`; the contest sets are wrapped in the entries of `SCENES.RES` ([`res.md` § 3.7](../res.md#37-the-contest-scenes-in-scenesres)).
- **Endianness:** little-endian.
- **Contents:** a header (time of day, initial view, the player vehicle's state and weapon, the take rules), the events ([`set-events.md`](set-events.md)), and the props ([`set-props.md`](set-props.md)): scenery, aircraft, vehicles and cameras placed in world space.

**Governing invariants:** [`[I1]`](../../../docs/SPEC.md#i1-metric-right-handed-coordinates-attribute-preserving-vertex-welding--anglefov-normalization).
**Contract and code:** [`contracts/shape/mod.rs`](../../../crates/stunt-core/src/contracts/shape/mod.rs) and [`contracts/vfs.rs`](../../../crates/stunt-core/src/contracts/vfs.rs).
A synthetic scene ([`synthetic_minimal.set`](../../../tests/fixtures/README.md)) exercises the schema offline through [`tests/test_set_schema.py`](../../../tests/test_set_schema.py).

---

## 2. Header & Memory Layout

A set begins with an 84-byte (`0x54`) header; [`set.ksy`](set.ksy) is the executable layout for the header, the event records and the prop stride, and this note gives their meaning.

### 2.1 Global Environment Header (`0x0000`–`0x0053`) (`# [FMT-SET-HEADER]`)

Offsets and widths live in [`set.ksy`](set.ksy); the table gives each field's meaning and its evidence.

| Field | Meaning | Evidentiary Tier |
| :--- | :--- | :--- |
| `stunt_name` | ASCII stunt or mission title, space-padded or null-terminated | `[Established]` |
| `reserved1` | Header alignment padding (typically zeroed) | `[Bounded Observation]` |
| `recording_mode` | Film recording flag: `0x00` = Off, `0x01` = Auto, `0x02` = On; `0xFF` also occurs (see below) | `[Established]` |
| `first_take_bonus` | Cash award for completing stunt on the first take | `[Established]` |
| `crash_penalty` | Cost deducted from budget upon aircraft or prop destruction | `[Established]` |
| `vehicle_flags` | Initial player vehicle state: bit 0 gear up, bit 1 flaps down, bit 2 brakes on; bits 3–7 reserved, 0 | `[Established]` |
| `reserved2` | Structural alignment byte | `[Bounded Observation]` |
| `time_of_day` | Time of day, offset by half a day, so `0x002D` is 12:00 (§ 2.4) | `[Established]` |
| `initial_view_mode` | Initial view, the editor's `Camera` list and TYPESET's `Init Play View` (§ 2.3) | `[Established]` |
| `default_camera` | Default active camera rig index (`cam_id - 1`) | `[Established]` |
| `weapon_type` | Primary player vehicle armament: `0` = None, `1` = Machine Gun, `2` = Missiles, `3` = Bombs | `[Established]` |
| `max_takes` | Maximum allowed filming retakes (default: `99`) | `[Established]` |
| `take_penalty` | Budget deduction per retake | `[Established]` |
| `reserved_settings`, `reserved4` | `0x36`–`0x51`: no `STUNT.EXE` instruction found reads them by offset, TYPESET prints none of them, and they are 0 in the 36 retail sets (§ 2.4) | `[Bounded Observation]` |
| `then_slot_count` | THEN slots per event record, 8 in every known set; `STUNT.EXE`'s loader reads 0 as 4 and sizes a record `11 + 7 × slots` ([`set-events.md` § 1](set-events.md#1-file-layout-the-event-table-at-0x54)) | `[Established]` |
| `num_events` | Number of event records; the loader reads 0 as 16. Agrees with the printed event count of six of the seven sets that have a dump (1, 1, 8, 2, 2, 10); `REMOTE.SET` stores 1, an all-zero record, and its dump prints no event | `[Bounded Observation]` |

`num_events` is a single byte at `0x53`, so the encoding admits 255 events while the authoring tools expose 64: an **authored limit**, not a field bound ([`GLOSSARY.md`](../../../GLOSSARY.md)).
No header byte stores the prop count — the seven dumped sets carry 3 to 39 props and no header byte matches them; [`set.ksy`](set.ksy) derives it from the remaining length.
The 12 bytes at `0x54`–`0x5F` are the first event record's leading fields, not a table header (§ 3.5).

The recording byte is the authoring screen's Global-Rec setting: the handbook names the three values Off, Auto and On, and states that an event's `Start Rec` or `Stop Rec` overrides this byte and every other recording setting (*handbook* p.97).
It records authored policy rather than per-frame data; whether `PLAYONE.EXE` reads it is not established.
Two corpus sets that both print `Initial Recorder :On` store different bytes — `0x02` in `BOMBING.SET` and `0xFF` in `DRIVING.SET` — so `0xFF` is not reliably an unset sentinel and its meaning is open.

### 2.3 Viewpoint Modes (`initial_view_mode`, Offset `0x30`)

The initial view is the editor's `Camera` list, in its order: `0` Pilot CP (cockpit drawn), `1` Pilot no CP, `2` Left side, `3` Right side, `4` Rear, `5` Bomb, `6` Spotter; TYPESET's own name table runs past 6 (7 prints `1st Object`).
The flight start reads it: 1 turns the cockpit off, 6 starts in the spotter view, and 2 to 5 pick the pilot's look direction. `[Established]`
The retail sets store 0 in 24, 6 in 10 and 1 in 2.
_Source: [header fields and flag bits](../../../work/2026-12/1798_set-remaining-fields/journal.md#2026-12-05-time-of-day-initial-view-tuning-bytes-and-the-shadow-and-explode-bits)._

### 2.4 Time of Day and the Unread Header Bytes

The time of day is a fraction of the day offset by half a day: `STUNT.EXE` reads `((word + 0x8000) mod 0x10000) × 1440 / 65536` minutes and writes `h × 60 + m` minutes as `(minutes × 65536 + 0xFFFF) / 1440 − 0x8000`, so 12:00 is `0x002D` and 0:00 `0x802D`; the event `set time` operand uses the same reading ([`set-events.md`](set-events.md#1-file-layout-the-event-table-at-0x54)). `[Established]`
TYPESET prints the decoded time as `Time of Day`, and every flip of the word that changes the print changes it to the decoded value.
The flight start hands the word on unchanged; how it lights the scene is [`palette-and-shading.md`](../concepts/palette-and-shading.md)'s question.

Header `0x1E`–`0x26`, `0x2D` and `0x36`–`0x51` print nothing in TYPESET under any single-bit flip or fill, and `0x2D` and `0x36`–`0x51` are read by no `STUNT.EXE` instruction found by DS offset; `0x36`–`0x51` are 0 in all 36 retail sets.
So the handbook's flight tuning is not shown to live in the header; `[BK-SET-01]` stays open for a whole-header reader. `[Bounded Observation]`
_Source: [header fields and flag bits](../../../work/2026-12/1798_set-remaining-fields/journal.md#2026-12-05-time-of-day-initial-view-tuning-bytes-and-the-shadow-and-explode-bits)._

---

## 3. Data Structures & Opcode Table

### 3.1 Prop Record Table (Exact 64-Byte Stride `0x40`)

Prop records follow the events, one 64-byte record per occupied prop slot and for slot 1 always, to end of file; the field map is [`set-props.md` § 1](set-props.md#1-prop-record-table-exact-64-byte-stride-0x40).

### 3.2 Prop Behavior Flags (`behavior_flags`, `+0x02`)

Watch, autozoom, collision and explosion bits, and the moved-this-tick mark: [`set-props.md` § 2](set-props.md#2-prop-behavior-flags-behavior_flags-0x02).

### 3.3 Prop Placement Flags (`placement_flags`, `+0x03`)

Placed and shadow bits, and the bits the loader rebuilds: [`set-props.md` § 3](set-props.md#3-prop-placement-flags-placement_flags-0x03).

### 3.4 Prop Display Flags (`display_flags`, `+0x34`)

Hidden and locked bits: [`set-props.md` § 4](set-props.md#4-prop-display-flags-display_flags-0x34).

### 3.5 File Layout: the Event Table at `0x54`

The event table follows the 84-byte header: `67 × num_events` bytes of events from `0x54`, so the props start at `0x54 + 67 × num_events`, 64 bytes each.
The size law, its closure on all 129 sets, the byte-flip evidence for each event field and the `change` operand scales are in [`set-events.md`](set-events.md#1-file-layout-the-event-table-at-0x54).

### 3.6 Event Operators

The IF, AND and THEN vocabulary `TYPESET.EXE` prints, the `change` property set, the numeric type encodings and the action-code catalogue are in [`set-events.md`](set-events.md#2-event-operators) and [`set-events.md`](set-events.md#3-encoding).

### 3.7 Collision Windows

A collision window's size and orientation are its shape: `PRODTOOL.RES` (`0x3A`) holds one shape per size, so prop `+0x04` alone stores them. `[Supported Inference]`
Items `0x3A02`–`0x3A25` and `0x3A7B`–`0x3A7F` are vertical rectangles facing north and south, named `00010X00002` to `36000X36000`; `0x3A81`–`0x3AA4` (`vt`) are vertical rectangles facing east and west, to 6,000×6,000; `0x3A28`–`0x3A4B` (`hz`) are horizontal, to 6,000×6,000; and `0x3A4C`–`0x3A7A` are 47 spheres of radius 1 to 15,000.
The names are in editor units (§ 3.8), which the handbook calls feet (*handbook* p.96).
A rectangle's collision list is one box a few units thick ([`sod.md` § 2.3](../sod.md#23-collision-list)), and a sphere has none; its `bounding_size`, at its scale, is its radius.
The box matches the name in 108 of the 113 rectangles, and the radius in all 47 spheres, to 3%; `36000X36000` carries `6000X6000`'s box at a coarser scale, 47,990 units square, and the four `vt 0250X…` boxes are permuted among their names. `[Bounded Observation]`
All 113 rectangles' game shapes have no triangles (`tris` 0 in `data/open/shapes.csv`), so they draw as lines.
The `--tile 300` prop sheet shows the full white outline, where `--tile 160` drops the side edges (#2352).
Our stand-in is an outline frame of 12 edge bars, not a flat rectangle ([`open_model_gen`](../../../crates/stunt-core/src/world/open_model_gen/mod.rs), generator `plate:outline`). `[Supported Inference]`
_Source: [collision windows](../../../work/2026-12/1798_set-remaining-fields/journal.md#2026-12-05-collision-window-size-is-the-shape)._

### 3.8 Editor-to-World Coordinate Conversion (`[I1]`)

Set Designer positions run from $0$ to $200{,}000$ editor units, the island center at $(100000, 0, 100000)$; a record stores $x = (x_{\text{editor}} - 100000)/10$ and $z = (z_{\text{editor}} - 100000)/10$ meters as 16.16 fixed point ($\text{raw}/65536$) `[Established]`, and $y = -\text{altitude}_{\text{editor}}/10$ ([`set-props.md` § 1](set-props.md#1-prop-record-table-exact-64-byte-stride-0x40)) `[Supported Inference]`.
These are meters in DOS axes, the frame of a film slot: `STUNT.EXE`'s loader moves record `+0x02`–`+0x19` to actor `0x00`–`0x17` ([`set-props.md` § 1](set-props.md#1-prop-record-table-exact-64-byte-stride-0x40)), which puts the position at actor `+0x04`–`+0x0F`, the roll, pitch and yaw at `+0x10`–`+0x15` and `+0x18` at `+0x16`, the layout of `PLAYONE.EXE`'s film slot, whose position the view eye `DS:0x2A68` copies in axes with x and y negated against `[I1]` ([`memory-map.md`](../../playone-exe/memory-map.md)).
So a prop maps to `[I1]` as a film slot does ([`coordinates-and-units.md` § 1.2](../concepts/coordinates-and-units.md#12-right-handed-metric-basis-i1)), its angles through the same turn:

$$X_{\text{world}} = -x, \quad Y_{\text{world}} = -y, \quad Z_{\text{world}} = z$$

`[Supported Inference]`: from the shared layout, not yet from a film recorded from a set.

_Source: [a prop record is in DOS axes](../../../work/2026-12/1801_set-prop-axes/journal.md#2026-12-05-a-prop-record-is-in-dos-axes)._

---

## 4. Open Questions & Analysis Backlog

| Item ID | Topic | Description | Evidentiary Tier |
| :--- | :--- | :--- | :--- |
| `[BK-SET-01]` | Vehicle Tuning Bytes (`reserved_settings`) | Header `0x36`–`0x51` are read by no `STUNT.EXE` instruction found by offset, printed by no TYPESET flip and 0 in the retail sets (§ 2.4). Open: whether a whole-header copy hands them to the game, and where the handbook's flight tuning lives. | `[Bounded Observation]` |
| `[BK-SET-02]` | Unknown Prop Bytes | `STUNT.EXE` names bit 0 of `+0x02` and bits 1, 3 and 4 of `+0x03`, and puts `+0x18` in an actor state word ([`set-props.md` § 1–3](set-props.md)). Open: what `+0x18` draws, and `+0x35`–`+0x3D`, which no `STUNT.EXE` instruction found reads by offset; `PLAYONE.EXE`'s reads of a film's actors may name them. | `[Bounded Observation]` |

`[BK-SET-03]` (the `change` operand scales), `[BK-SET-04]` (the prop record field map) and `[BK-SET-05]` (the event action-code catalogue) are closed: their answers are [`set-props.md` § 1](set-props.md#1-prop-record-table-exact-64-byte-stride-0x40) and [`set-events.md` § 1](set-events.md#1-file-layout-the-event-table-at-0x54) and [§ 3](set-events.md#3-encoding).
_Source: [journal](../../../work/2026-12/distill-set/journal.md#2026-12-02-the-change-operand-scales-and-the-action-code-catalogue-closed-bk-set-03-bk-set-05)._

---

## 5. Attribution & Provenance

- **Neil Halelamien (2004):** `.SET` structure, binary diffs of Set Designer output (`100000.SET`, `NOPROP1.SET`), vehicle and prop flag decoding, and the 2004 SIFA email thread (`corpus/siarchive/Developer/Notes_SETFile/`: `Stunt_Island_SET_fileformat_notes.txt`, `SET_File_Email_Thread.txt`).
- **Dave Palmowski (1999–2004):** prop list insertion for custom shockwave generators and prop catalog indices (`SET_File_Email_Thread.txt`).
- **Dean Newbury (2004):** SIFA correspondence and prop slot constraint analysis.
- **Doug Armknecht (2000–2002):** world coordinate space and island centre offset, in film trajectory analyses (`corpus/siarchive/Developer/SI_FLM_Format/FLM_NOTES.md`).
- **The Assembly Line / Disney (1992):** the retail handbook (`corpus/siarchive/Docs/Manual/`), a primary source for authoring semantics; see [`research/handbook.md`](../../handbook.md).
- **Disney tutorial sets (1993):** six sets printed by `TYPESET` in four `.TXT` files under `corpus/siarchive/Misc/Sets/` (`BOMBING`, `BOMBING2`, `DRIVING`, `FIND&HIT`, `FIND&HT2`, `REALISM`; `Printed at :Thu Jan 21 15:56:19 1993`), printed again with `REMOTE` in the revised handbook `corpus/siarchive/Docs/Disney_Support/SIUPDATE.TXT`; each dump names every header and prop setting.
- **Stunt Reel contributors (2026):** the 64-byte stride, the 16.16 fixed-point reading, and contract alignment.

---

## Ruled out

- *An 80-byte prop stride (Halelamien's 2004 notes)*: record deltas are `0x40` ([journal](../../../work/2026-12/distill-set/journal.md#2026-10-18-the-80-byte-prop-stride-corrected-to-64)).
- *Contest sets that differ from their `SETS\` replicas, or that live in `STUNT.EXE`*: all 32 sit in `SCENES.RES` and match a replica byte for byte ([journal](../../../work/2026-12/1799_contest-sets/journal.md#2026-12-05-the-contest-scenes-in-scenesres)).
- *Initial view at header `0x3E`*: `STUNT.EXE` reads and writes it at `0x30`, and `0x3E` is read by no instruction found and printed by no TYPESET flip ([journal](../../../work/2026-12/1798_set-remaining-fields/journal.md#2026-12-05-time-of-day-initial-view-tuning-bytes-and-the-shadow-and-explode-bits)).
- *A prop's x as `[I1]` X unchanged ($X_{\text{world}} = x$)*: the record shares a film slot's DOS axes, so X is $-x$ ([journal](../../../work/2026-12/1801_set-prop-axes/journal.md#2026-12-05-a-prop-record-is-in-dos-axes)).
- *A collision window's size in a prop field*: each size is its own `PRODTOOL.RES` shape ([journal](../../../work/2026-12/1798_set-remaining-fields/journal.md#2026-12-05-collision-window-size-is-the-shape)).

## Open questions

Whether a film recorded from a set starts its slot 0 at that set's prop 1 raw position words, which would confirm § 3.8's DOS axes.
The open items are `[BK-SET-01]` and `[BK-SET-02]` in § 4.
The prop record's open questions are in [`set-props.md` § Open questions](set-props.md#open-questions); the event record's are in [`set-events.md` § Open questions](set-events.md#open-questions).
