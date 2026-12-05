---
summary: "`.SET` stage ([FMT-SET-HEADER]): 84-byte header (time of day, initial view), 67-byte events, one 64-byte record per occupied prop slot; prop flags; collision windows are shapes."
sidebar_label: ".SET scenery & world layout"
---
# Specification: .SET Scenery & World Layout Format

## 1. Overview & File Identification

The `.SET` format encapsulates complete world scenes, stage configurations, prop placements, environmental conditions, and scripted event triggers used throughout *Stunt Island*.
It is the primary scene definition format, written and read only by the Set Designer subsystem in `STUNT.EXE`; the string evidence is in [`research/stunt-exe/sets.md`](../../stunt-exe/sets.md).
Neither `makeone.img` nor `playone.img` contains the `.SET` string — both reference only `VAULT\*.TKE`, `VAULT\*.FLM`, `VAULT\SPOOL.$$$` and `VAULT\*.*` — so the film linker and the player reach a set through the `.ALL` archive rather than by opening the file.

- **File Extension:** `.SET`
- **Magic Bytes:** None.
  `.SET` files begin with an ASCII stunt name string (`0x00`–`0x1D`), and every known set stores `0x08` at byte offset `0x52`, the THEN slot count (§ 2.1).
- **Typical Container / Storage:** Loose files in `SETS\` or `VAULT\` directories; the contest sets are wrapped in the entries of `SCENES.RES` ([`res.md` § 3.7](../res.md#37-the-contest-scenes-in-scenesres)).
- **Byte Endianness:** Little-endian (standard x86 16-bit real mode).
- **Engine Lifecycle Role:**
  1. *Staging & Environment Initialization:* Configures global stage parameters including time of day (which modulates palette lighting ramps via Mode 13h DAC lookup tables), initial camera view modes, default vehicle equipment (landing gear, flaps, wheel brakes), and weapon payloads.
  2. *Prop Entity Instantiation:* Allocates and positions both static scenery props (buildings, trees, runway lights) and dynamic actor entities (aircraft, ground vehicles, cameras) in world space.
  3. *Scripted Event Triggering:* Drives deterministic gameplay and cinematic triggers (timed explosions, dynamic camera cuts, audio cue playback, and vehicle autopilot takeover).

**Governing invariants:** [`[I1]`](../../../docs/SPEC.md#i1-metric-right-handed-coordinates-attribute-preserving-vertex-welding--anglefov-normalization).
**Contract and code:** [`contracts/shape/mod.rs`](../../../crates/stunt-core/src/contracts/shape/mod.rs) and [`contracts/vfs.rs`](../../../crates/stunt-core/src/contracts/vfs.rs).
A synthetic scene ([`synthetic_minimal.set`](../../../tests/fixtures/README.md)) exercises the schema offline through [`tests/test_set_schema.py`](../../../tests/test_set_schema.py).

---

## 2. Header & Memory Layout

A `.SET` file begins with an 84-byte (`0x54`) global environment header containing mission metadata, vehicle configuration, and table count indicators.
[`set.ksy`](set.ksy) is the executable layout for the header, the event records and the prop stride; this section gives their meaning.

### 2.1 Global Environment Header (`0x0000`–`0x0053`) (`# [FMT-SET-HEADER]`)

Offsets and widths live in [`set.ksy`](set.ksy); the table gives each field's meaning and its evidence.

| Field | Meaning | Evidentiary Tier |
| :--- | :--- | :--- |
| `stunt_name` | ASCII stunt or mission title, space-padded or null-terminated | `[Established]` |
| `reserved1` | Header alignment padding (typically zeroed) | `[Bounded Observation]` |
| `recording_mode` | Film recording flag: `0x00` = Off, `0x01` = Auto, `0x02` = On; `0xFF` also occurs (see below) | `[Established]` |
| `first_take_bonus` | Cash award for completing stunt on the first take | `[Established]` |
| `crash_penalty` | Cost deducted from budget upon aircraft or prop destruction | `[Established]` |
| `vehicle_flags` | Initial player vehicle mechanical state bitmask (see § 2.2) | `[Established]` |
| `reserved2` | Structural alignment byte | `[Bounded Observation]` |
| `time_of_day` | Time of day: `((word + 0x8000) mod 0x10000) × 1440 / 65536` minutes, so `0x002D` is 12:00 (§ 2.4) | `[Established]` |
| `initial_view_mode` | Initial view, the editor's `Camera` list and TYPESET's `Init Play View` (§ 2.3) | `[Established]` |
| `default_camera` | Default active camera rig index (`cam_id - 1`) | `[Established]` |
| `weapon_type` | Primary player vehicle armament: `0` = None, `1` = Machine Gun, `2` = Missiles, `3` = Bombs | `[Established]` |
| `max_takes` | Maximum allowed filming retakes (default: `99`) | `[Established]` |
| `take_penalty` | Budget deduction per retake | `[Established]` |
| `reserved_settings`, `reserved4` | `0x36`–`0x51`: no `STUNT.EXE` instruction found reads them by offset, TYPESET prints none of them, and they are 0 in the 36 retail sets (§ 2.4) | `[Bounded Observation]` |
| `then_slot_count` | THEN slots per event record, 8 in every known set; `STUNT.EXE`'s loader reads 0 as 4 and sizes a record `11 + 7 × slots` ([`set-events.md` § 1](set-events.md#1-file-layout-the-event-table-at-0x54)) | `[Established]` |
| `num_events` | Number of event records; the loader reads 0 as 16. Agrees with the printed event count of six of the seven sets that have a dump (1, 1, 8, 2, 2, 10); `REMOTE.SET` stores 1, an all-zero record, and its dump prints no event | `[Bounded Observation]` |

`num_events` is a single byte at `0x53`, so the encoding admits 255 events while the authoring tools expose 64: an **authored limit**, not a field bound ([`GLOSSARY.md`](../../../GLOSSARY.md)).
The prop count is not stored in a dedicated header byte at all — the seven dumped sets carry 3 to 39 props and no header byte matches them; [`set.ksy`](set.ksy) derives it from the remaining length.

The header is 84 bytes, ending at `0x53`.
The 12 bytes this table used to list at `0x54`–`0x5F` are the first event record's leading fields, not a table header; see § 3.5.

The recording byte is the authoring screen's Global-Rec setting: the handbook names the three values Off, Auto and On, and states that an event's `Start Rec` or `Stop Rec` overrides this byte and every other recording setting (*handbook* p.97).
It records authored policy rather than per-frame data; whether `PLAYONE.EXE` reads it is not established.
Two corpus sets that both print `Initial Recorder :On` store different bytes — `0x02` in `BOMBING.SET` and `0xFF` in `DRIVING.SET` — so `0xFF` is not reliably an unset sentinel and its meaning is open.

### 2.2 Vehicle Mechanical State Bitmask (`vehicle_flags`, Offset `0x2C`)

The vehicle state byte configures control surfaces and landing gear upon world load:

```
Bit:   7   6   5   4   3   2   1   0
     +---+---+---+---+---+---+---+---+
     | Reserved (0)  | B | F | G |
     +---+---+---+---+---+---+---+---+
                       |   |   +-- Gear State: 0 = Down, 1 = Up
                       |   +------ Flaps State: 0 = Up, 1 = Down
                       +---------- Brakes State: 0 = Off, 1 = On
```

### 2.3 Viewpoint Modes (`initial_view_mode`, Offset `0x30`)

The initial view is the editor's `Camera` list, in its order: `0` Pilot CP (cockpit drawn), `1` Pilot no CP, `2` Left side, `3` Right side, `4` Rear, `5` Bomb, `6` Spotter; TYPESET's own name table runs past 6 (7 prints `1st Object`).
The flight start reads it: 1 turns the cockpit off, 6 starts in the spotter view, and 2 to 5 pick the pilot's look direction. `[Established]`
The retail sets store 0 in 24, 6 in 10 and 1 in 2.
Header `0x3E`, where this field used to be placed, is read by no instruction found and printed by no TYPESET flip.

_Source: [time of day, initial view, tuning bytes and the shadow and explode bits](../../../work/2026-12/1798_set-remaining-fields/journal.md#2026-12-05-time-of-day-initial-view-tuning-bytes-and-the-shadow-and-explode-bits)._

### 2.4 Time of Day and the Unread Header Bytes

The time of day is a fraction of the day offset by half a day: `STUNT.EXE` reads `((word + 0x8000) mod 0x10000) × 1440 / 65536` minutes and writes `h × 60 + m` minutes as `(minutes × 65536 + 0xFFFF) / 1440 − 0x8000`, so 12:00 is `0x002D` and 0:00 `0x802D`; the event `set time` operand uses the same reading ([`set-events.md`](set-events.md#1-file-layout-the-event-table-at-0x54)). `[Established]`
TYPESET prints the decoded time as `Time of Day`, and every flip of the word that changes the print changes it to the decoded value.
The flight start hands the word on unchanged; how it lights the scene is [`palette-and-shading.md`](../concepts/palette-and-shading.md)'s question.

Header `0x1E`–`0x26`, `0x2D` and `0x36`–`0x51` print nothing in TYPESET under any single-bit flip or fill, and `0x2D` and `0x36`–`0x51` are read by no `STUNT.EXE` instruction found by DS offset; `0x36`–`0x51` are 0 in all 36 retail sets.
So the handbook's flight tuning is not shown to live in the header; `[BK-SET-01]` stays open for a whole-header reader. `[Bounded Observation]`

_Source: [time of day, initial view, tuning bytes and the shadow and explode bits](../../../work/2026-12/1798_set-remaining-fields/journal.md#2026-12-05-time-of-day-initial-view-tuning-bytes-and-the-shadow-and-explode-bits)._

---

## 3. Data Structures & Opcode Table

### 3.1 Prop Record Table (Exact 64-Byte Stride `0x40`)

Prop records begin where the events end, at `0x54 + 67 × num_events`, and run to end of file in 64-byte strides (§ 3.5).
[`set.ksy`](set.ksy) owns that stride and leaves each record's fields raw.

**A record is stored for each occupied prop slot, and for slot 1 always.**
Its leading word is the slot number, 0-based, so the handbook's prop slot 1, the stunt aircraft, is word 0: the authoring tools offer 40 slots, of which slots 1 to 8 record film (*handbook* p.62; [`GLOSSARY.md`](../../../GLOSSARY.md)).
On all 129 corpus sets (2,032 records) the word strictly increases through each file, never exceeds 39 and starts at 0, matching `STUNT.EXE`'s `Prop 1 needs to be placed` ([`sets.md` § 2](../../stunt-exe/sets.md#2-stuntexe-alone-reads-and-writes-set)).
`TYPESET` prints a set's props as `Prop #N` for exactly the stored words `N − 1`, in the 80 props of the 7 printed sets the corpus holds.
114 of the 129 sets skip at least one slot, so the word equals its record index only up to the first empty slot.
This explains the sweep's 427 words at or above their set's record count and its 1,262 words that differ from their index.
`[Supported Inference]`: the handbook names the 40 slots, the printed dumps number them, and the bytes keep to them in every set.
`mise run verify-corpus -- --schema set --strict` checks the start, the order, the range and the trailing word below, and passes on all 129 sets.

**The trailing word belongs to the next slot.**
Bytes `+0x3E`–`+0x3F` equal bytes `+0x02`–`+0x03` of the record for the next slot number in 1,725 of 1,725 records whose next slot is present.
`STUNT.EXE` keeps each slot as a 90-byte actor, 40 of them in a row, and its loader and saver move a record's `+0x02`–`+0x19` to and from actor `0x00`–`0x17` and its `+0x1A`–`+0x3F` to and from actor `0x36`–`0x5B`, whose last two bytes are the next actor's `0x00`–`0x01`.
The saver writes every slot with a nonzero shape and slot 1 whatever its shape, so all 36 retail sets store slot 1, each with shape 0.
`[Established]` for the loader's and saver's reads ([`sets.md` § 7](../../stunt-exe/sets.md#7-the-rule-engine)).

[`crates/stunt-core/src/set.rs`](../../../crates/stunt-core/src/set.rs) reads and writes a set losslessly and keeps this rule: each prop whose next slot is stored gets that slot's `+0x02`–`+0x03` on write.

_Source: [the rule engine and the prop loader in STUNT.EXE](../../../work/2026-12/1618_set-rule-engine/journal.md#2026-12-02-the-rule-engine-and-the-prop-loader-in-stuntexe)._

_Source: [prop slot words and per-offset columns on the retail sets](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-17-prop-slot-words-and-per-offset-columns-on-the-retail-sets)._
_Source: [prop slot rules and columns on all 129 sets](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-20-prop-slot-rules-and-columns-on-all-129-sets)._

> **Historical Stride Correction:** Early community analysis notes (Neil Halelamien, 2004) asserted that "Every prop takes (16*5=80 bytes)".
> Empirical analysis of record deltas ($0xD6 - 0x97 + 1 = 0x40 = 64\text{ bytes}$) disproves this typo: each record is strictly **64 bytes (0x40)**, perfectly aligning with four 16-byte paragraph blocks in real-mode x86 memory.

**The printed dumps name most fields.**
`TYPESET` prints each prop's settings by name, and a field below that cites a printed name matches it in every dumped prop that prints it, over the 7 printed sets the corpus holds; the counts are in the journal entry.
The method decides what some fields hold: a Seek, Spot, Follow or Attach prop acts on its method object, and Spot, Follow and Attach props store a distance and an offset from it where Face, Free and Seek props store a speed and a heading (*handbook* p.68).
`TYPESET` prints an angle at `+0x16` or `+0x2A` as the negated BAM value: a stored `0xC000` (−90°) prints as yaw 90.

_Source: [printed set dumps against the prop bytes](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-20-printed-set-dumps-against-the-prop-bytes)._

The *Observed* column counts the 2,032 records of the 129 sets, split where it matters into slots 0–7 (642 records, the recording slots) and 8–39 (1,390).
A field named *unknown* has no reading yet.

| Relative Offset | Size | Type | Field Name | Description | Observed | Evidentiary Tier |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `+0x00` | 2 | `u16` (LE) | `prop_slot_id` | Prop slot, 0-based (handbook slot − 1, printed `Prop #`); stored slots only, ascending | 0–39, ascending from 0 in 129 of 129 sets; high byte 0 in 2,032 | `[Supported Inference]` |
| `+0x02` | 1 | `u8` | `behavior_flags` | Behavior and interaction bitfield (see § 3.2) | bit 0 set in 2,028; bits 1–2 set in 362, 40 of them in slots 8–39 | `[Supported Inference]` |
| `+0x03` | 1 | `u8` | `placement_flags` | World placement and shadow bitfield (see § 3.3) | bit 0 set in 2,030 | `[Bounded Observation]` |
| `+0x04` | 2 | `u16` (LE) | `object_model_id` | Catalog ID mapping `.SOD` geometry: `(res_index << 8) \| item_index` | varies | `[Established]` |
| `+0x06` | 4 | `i32` (LE) | `coord_x_fixed` | East/West position in 16.16 fixed point, DOS axes like a film slot (§ 3.8): $x = (x_{\text{editor}} - 100000) / 10$, printed E/W, and $X_{\text{world}} = -x$ | −10030.0 to 10000.0 | `[Established]` scale, `[Supported Inference]` sign |
| `+0x0A` | 4 | `i32` (LE) | `coord_y_fixed` | Altitude in 16.16 fixed point, negated: $y = -\text{altitude}_{\text{editor}} / 10$, so up is negative | −4107.3 to 0.0 | `[Supported Inference]` |
| `+0x0E` | 4 | `i32` (LE) | `coord_z_fixed` | North/South position in 16.16 fixed point: $Z = (z_{\text{editor}} - 100000) / 10$; printed N/S | −10030.0 to 10000.0 | `[Established]` |
| `+0x12` | 2 | `i16` (LE) | `roll_bam` | Roll orientation angle in 16-bit BAM ($0..65535 \equiv 0..2\pi$) | varies | `[Established]` |
| `+0x14` | 2 | `i16` (LE) | `pitch_bam` | Pitch orientation angle in 16-bit BAM | varies | `[Established]` |
| `+0x16` | 2 | `i16` (LE) | `yaw_bam` | Yaw (heading) orientation angle in 16-bit BAM; printed Yaw is its negation | varies | `[Established]` |
| `+0x18` | 2 | `u16` (LE) | `unknown_18` | Loads into actor `0x16`, a state word the game's explosion and spawn handlers set and step, the drawing code reads and the recorder tapes; what it draws is unread; flipped, no printed change | 0 in 2,032 | `[Supported Inference]` |
| `+0x1A` | 2 | `i16` (LE) | `watch_object` | Slot the prop watches (printed Watch Object − 1); the watch switch is § 3.2's bit 1 | −1 in 306, all with watch off; positive values name a slot present in the same set in 126 of 130, never the prop's own | `[Supported Inference]` |
| `+0x1C` | 2 | `i16` (LE) | `method_object` | Slot a Seek, Spot, Follow or Attach prop acts on (printed Method Object − 1) | −1 in 27; positive values name a slot present in the same set in 313 of 319, never the prop's own | `[Supported Inference]` |
| `+0x1E` | 2 | `u16` (LE) | `speed` | Face, Free and Seek props: speed, about 12.01 per printed unit ([`set-events.md`](set-events.md#1-file-layout-the-event-table-at-0x54) `change speed` scale). Spot, Follow and Attach: printed Distance × 51.2 | varies | `[Supported Inference]` |
| `+0x20` | 2 | `u16` (LE) | `zoom` | Camera zoom × 8192, so `0x2000` is 1.0; printed for slots 0–7 only; the word `change zoom` writes, and the ceiling of auto zoom in flight | `0x2000` in 1,390 of 1,390 in slots 8–39; 0.20 to 7.99 | `[Bounded Observation]` |
| `+0x22` | 2 | `i16` (LE) | `roll_anim` | Printed Roll Anim, in degrees per second | `+0x22`–`+0x27` nonzero in 103 (50 in slots 0–7) | `[Bounded Observation]` |
| `+0x24` | 2 | `i16` (LE) | `pitch_anim` | Printed Pitch Anim | see `+0x22` | `[Bounded Observation]` |
| `+0x26` | 2 | `i16` (LE) | `yaw_anim` | Printed Yawing Anim, negated | see `+0x22` | `[Bounded Observation]` |
| `+0x28` | 2 | `i16` (LE) | `heading_pitch_bam` | Heading pitch, or for Spot, Follow and Attach the offset pitch, in BAM | nonzero in 406 | `[Supported Inference]` |
| `+0x2A` | 2 | `i16` (LE) | `heading_yaw_bam` | Heading yaw, or for Spot, Follow and Attach the offset yaw, in BAM; printed as its negation | nonzero in 485 | `[Supported Inference]` |
| `+0x2C` | 2 | `i16` (LE) | `heading_pitch_anim` | Printed Heading Pitch Anim on the Free props, Offset Pitch Anim on the Spot prop | `+0x2C`–`+0x2F` nonzero in 50 (14 in slots 0–7) | `[Bounded Observation]` |
| `+0x2E` | 2 | `i16` (LE) | `heading_yaw_anim` | Printed Heading Yaw Anim on the Free props, Offset Yaw Anim on the Spot prop, negated | see `+0x2C` | `[Bounded Observation]` |
| `+0x30` | 1 | `u8` | `method` | Prop method: `0` Face, `1` Free, `2` Seek, `3` Spot, `4` Follow, `5` Attach, the handbook's order (*handbook* p.68) | 0–5 in 2,032 | `[Supported Inference]` |
| `+0x31` | 1 | `u8` | `method_high` | High byte of the method word `TYPESET` reads at `+0x30`; every nonzero value tried changes the prop's printed lines or its method name, except `0x40` on the Spot prop | 0 in 2,032 | `[Bounded Observation]` |
| `+0x32` | 2 | `i16` (LE) | `acceleration` | Printed Acceleration on the Free props, Distance Anim on the Spot prop, as about 0.2601 × the word (`0x4000` prints 4261, the `change acceleration` scale in [`set-events.md`](set-events.md#1-file-layout-the-event-table-at-0x54)) | `+0x32`–`+0x33` 0 in 2,009 | `[Bounded Observation]` |
| `+0x34` | 1 | `u8` | `display_flags` | Bitfield; bit 6 set hides the prop (see § 3.4) | `0x00`, `0x40`, `0x80` or `0xC0` in 2,029 of 2,032 | `[Bounded Observation]` |
| `+0x35`–`+0x3D` | 9 | `u8[9]` | `unknown_35` | Unknown; loads into actor `0x51`–`0x59`, which no instruction found reads by offset and the film-replay code overwrites through a pointer; flipped, no printed change | nonzero in 607 | `[Bounded Observation]` |
| `+0x3E`–`+0x3F` | 2 | `u8[2]` | `next_slot_flags` | Copy of the next slot's `+0x02`–`+0x03`: the next actor's first word, which the saver writes with this one | equal in 1,725 of 1,725 where that slot is present | `[Established]` |

The dumps print every Anim value, Acceleration and Distance Anim as 0 in the 7 sets the corpus holds.
The sweep flipped `+0x22`–`+0x27`, `+0x2C`–`+0x2F`, `+0x31` and `+0x32` on four `BOMBING.SET` prop records (Face, Spot and two Free) and compared the resulting `TYPESET` dumps.
The sweep tested Locked on all four records and Placed on the Face prop in slot 0.
Every tested anim word prints within 1 of $\text{value} \times 360 / 65536 \times 50$, so `0x4000` prints 4500 and `0x0001` prints 0; the Yawing, Heading Yaw and Offset Yaw anims print negated, as the yaw angles do, and the roll and pitch anims do not.
That scale is degrees per second for a word in BAM per tick at 50 Hz, and the heading anims would then be the rates of `+0x28` and `+0x2A`; both readings are `[Supported Inference]`, since no flip shows a prop move.
A second sweep set prop #2's method to Seek, Follow and Attach in turn and flipped `+0x1A`–`+0x33`.
Seek prints `+0x1E` as Speed and `+0x32` as Acceleration, and no line from `+0x22`–`+0x2F`; Follow and Attach print the same lines from the same bytes: `+0x1E` as Distance, `+0x28`/`+0x2A` as Offset Pitch and Yaw, `+0x2C`/`+0x2E` as their anims and `+0x32` as Distance Anim, and no line from `+0x22`–`+0x27`.
Seek's dump hides its roll anim, which the mover steps for every method, and its pitch and yaw anims, which its tail steps while Watch is off, though the handler reading in [`sets.md` § 7.1](../../stunt-exe/sets.md#71-the-prop-method-handlers) shows the mover runs them.
_Source: [TYPESET byte flips on Seek, Follow and Attach props](../../../work/2026-12/1803_prop-method-handlers/journal.md#2026-12-05-typeset-byte-flips-on-seek-follow-and-attach-props)._
Where a prop's dump has no line for a field, flipping its bytes showed no change: `+0x22`–`+0x27` on the Spot prop and on the Free prop in a recording slot, whose dumps print no Roll, Pitch or Yaw, and `+0x2C`–`+0x2F` and `+0x32` on the Face prop, whose dump prints no heading or Acceleration.
`TYPESET` reads `+0x30`–`+0x31` as one method word: on the Spot prop a high byte of `0x01` prints an empty method name and `0x02` to `0x20` print `(null)`, with no other line changed, `0x40` changes nothing, and `0x80` and `0xFF` change which lines it prints; on the Face and Free props every nonzero value tried changes which lines they print.

`+0x18`–`+0x19` and `+0x35`–`+0x3D` (every single-bit flip and the fills `0x00` and `0xFF` of each byte), bit 0 of `+0x02` and bits 1, 3 and 4 of `+0x03` printed no change in any variant tried on the four props; `TYPESET` does not print them, which leaves open whether the game reads them.
`[Bounded Observation]`: one set and one `TYPESET` build (MD5 `40a0c481…`).

_Source: [TYPESET byte flips on four BOMBING.SET prop records](../../../work/2026-11/835_set-prop-fields/journal.md#2026-11-24-typeset-byte-flips-on-four-bombingset-prop-records)._

**In flight**, `STUNT.EXE` steps the anims and acceleration for every method, moves Face, Free and Seek props by `+0x1E`, and places Spot, Follow and Attach props at distance `+0x1E` from the method object; which fields each method reads and writes, and in what order, is in [`sets.md` § 7.1](../../stunt-exe/sets.md#71-the-prop-method-handlers). `[Established]`

_Source: [the six prop method handlers in STUNT.EXE](../../../work/2026-12/1803_prop-method-handlers/journal.md#2026-12-05-the-six-prop-method-handlers-in-stuntexe)._

In flight, a Follow prop placed with offset pitch `0x4000` reached Y +12.5, 16 below its object at −3.5 in this row's sense, and was clamped to 0, and with `0xC000` reached −19.5 and kept it ([`sets.md` § 7.1](../../stunt-exe/sets.md#71-the-prop-method-handlers)); a clamp of positive Y fits up being negative, but no flight shows which way is up. `[Bounded Observation]`
_Source: [flying the method handlers in STUNT.EXE](../../../work/2026-12/1830_method-flight-tests/journal.md#2026-12-05-flying-the-method-handlers-in-stuntexe)._

### 3.2 Prop Behavior Flags (`behavior_flags`, `+0x02`)

```
Bit:   7   6   5   4   3   2   1   0
     +---+---+---+---+---+---+---+---+
     | - | - | E | - | C | A | W | T |
     +---+---+---+---+---+---+---+---+
               |       |   |   |   +-- Moved this tick: game state, rewritten every tick
               |       |   |   +------ Watch: track the watch object (+0x1A)
               |       |   +---------- Autozoom
               |       +-------------- Collision
               +---------------------- Explosion: the prop can be blown up
```

Bits 1, 2, 3 and 5 each match one printed switch, Watch, Autozoom, Collision and Explosion, in every printed prop of the 7 dumped sets the corpus holds. `[Supported Inference]`
Bit 5 is the editor's EXP switch and bit 3 its COLL: on two `BALLOON.SET` props, flipping bit 5 toggles only the printed Explosion and bit 3 only Collision. `[Bounded Observation]`
_Source: [time of day, initial view, tuning bytes and the shadow and explode bits](../../../work/2026-12/1798_set-remaining-fields/journal.md#2026-12-05-time-of-day-initial-view-tuning-bytes-and-the-shadow-and-explode-bits)._
Bits 4, 6 and 7 are never set in the 2,032 records. `[Bounded Observation]`
Flipping bit 0 on four `BOMBING.SET` props, and bits 4, 6 and 7 on one, changes no printed line (§ 3.1). `[Bounded Observation]`
In `STUNT.EXE`, bit 0 is the mark the game clears on every active actor each tick and sets when it moves one, so a set stores whatever it held when saved; set in 2,028 of 2,032 records.
`change collideability` and `change auto zoom` write bits 3 and 2, and auto zoom runs in flight while bit 2 is set. `[Established]`

_Source: [the rule engine and the prop loader in STUNT.EXE](../../../work/2026-12/1618_set-rule-engine/journal.md#2026-12-02-the-rule-engine-and-the-prop-loader-in-stuntexe)._

### 3.3 Prop Placement Flags (`placement_flags`, `+0x03`)

```
Bit:   7   6   5   4   3   2   1   0
     +---+---+---+---+---+---+---+---+
     | - | - | - | A | M | S | V | P |
     +---+---+---+---+---+---+---+---+
                   |   |   |   |   +-- Placed in world (1 = active entity, 0 = empty)
                   |   |   |   +------ Visible in flight; set by the loader
                   |   |   +---------- Shadow: cast a ground shadow
                   |   +-------------- Moves: rebuilt by the loader
                   +------------------ Turns or watches: rebuilt by the loader
```

Bit 2 matches the printed Shadow switch in every dumped prop. `[Supported Inference]`
It is the editor's SHD switch: on two `BALLOON.SET` props, flipping it toggles only the printed Shadow. `[Bounded Observation]`
Bit 0 is set in 2,030 of the 2,032 records, and every dumped prop prints `Placed :On`; clearing it on a `BOMBING.SET` prop prints `Placed :Off` and changes nothing else. `[Bounded Observation]`
Bit 1 is set in 1,991 records, bit 3 in 882 and bit 4 in 1,810; bits 5 to 7 are never set. `[Bounded Observation]`
Flipping bits 1, 3 and 4 on four `BOMBING.SET` props, and bits 5 to 7 on one, changes no printed line (§ 3.1). `[Bounded Observation]`
`STUNT.EXE`'s loader keeps only bits 0 and 2 of the stored byte and rebuilds the rest, so bits 1, 3 and 4 are the game's state when the set was saved. `[Established]`
It sets bit 1, which the flight start clears for a prop whose `+0x34` bit 6 hides it, and which `change visibility` sets and clears.
It sets bits 3 and 4 and clears bits 5 to 7; then, for every prop but slot 0's, it clears bits 1 and 2 when the shape is 0 (the loader sets bit 1 again afterwards), and for a Face or Free prop only, clears bit 3 when speed (`+0x1E`) and acceleration (`+0x32`) are both 0 and bit 4 when the watch object (`+0x1A`) is negative and the three anims (`+0x22`–`+0x27`) are 0.
Recomputed this way, bits 3 and 4 match the stored bits in all 679 records of the 36 retail sets outside slot 0. `[Supported Inference]`

_Source: [the rule engine and the prop loader in STUNT.EXE](../../../work/2026-12/1618_set-rule-engine/journal.md#2026-12-02-the-rule-engine-and-the-prop-loader-in-stuntexe)._

### 3.4 Prop Display Flags (`display_flags`, `+0x34`)

Bit 6 set hides the prop: it is set exactly where the dump prints `Visible :Off`, in 80 of 80 printed props. `[Supported Inference]`
On the 2,032 records the byte is `0x00`, `0x40`, `0x80` or `0xC0` in 2,029, so its other variation sits in bit 7, set in 103 records; no dumped prop sets bit 7, and every one prints `Locked :Off`.
Bit 7 is Locked: setting it on four `BOMBING.SET` props turns `Locked :Off` into `Locked :On` and changes nothing else (§ 3.1). `[Bounded Observation]`
The hidden and locked bits this section used to place at bits 2 and 3 are set in 2 records, both recording slots, and are withdrawn. `[Bounded Observation]`

### 3.5 File Layout: the Event Table at `0x54`

The event table follows the 84-byte header: `67 × num_events` bytes of events from `0x54`, so the props start at `0x54 + 67 × num_events`, 64 bytes each.
The size law, its closure on all 129 sets, the byte-flip evidence for each event field and the `change` operand scales are in [`set-events.md`](set-events.md#1-file-layout-the-event-table-at-0x54).

### 3.6 Event Operators

The IF, AND and THEN vocabulary `TYPESET.EXE` prints, the `change` property set and the numeric type encodings are in [`set-events.md`](set-events.md#2-event-operators) and [`set-events.md`](set-events.md#3-encoding).

### 3.7 Collision Windows

A collision window's size and orientation are its shape: `PRODTOOL.RES` (`0x3A`) holds one shape per size, so prop `+0x04` alone stores them. `[Supported Inference]`
Items `0x3A02`–`0x3A25` and `0x3A7B`–`0x3A7F` are vertical rectangles facing north and south, named `00010X00002` to `36000X36000`; `0x3A81`–`0x3AA4` (`vt`) are vertical rectangles facing east and west, to 6,000×6,000; `0x3A28`–`0x3A4B` (`hz`) are horizontal, to 6,000×6,000; and `0x3A4C`–`0x3A7A` are 47 spheres of radius 1 to 15,000.
The names are in editor units (§ 3.8), which the handbook calls feet (*handbook* p.96).
A rectangle's collision list is one box a few units thick ([`sod.md` § 2.3](../sod.md#23-collision-list)), and a sphere has none; its `bounding_size`, at its scale, is its radius.
The box matches the name in 108 of the 113 rectangles, and the radius in all 47 spheres, to 3%; `36000X36000` carries `6000X6000`'s box at a coarser scale, 47,990 units square, and the four `vt 0250X…` boxes are permuted among their names. `[Bounded Observation]`

_Source: [collision-window size is the shape](../../../work/2026-12/1798_set-remaining-fields/journal.md#2026-12-05-collision-window-size-is-the-shape)._

### 3.8 Editor-to-World Coordinate Conversion (`[I1]`)

Set Designer positions run from $0$ to $200{,}000$ editor units, the island center at $(100000, 0, 100000)$; a record stores $x = (x_{\text{editor}} - 100000)/10$ and $z = (z_{\text{editor}} - 100000)/10$ meters as 16.16 fixed point ($\text{raw}/65536$) `[Established]`, and $y = -\text{altitude}_{\text{editor}}/10$ (§ 3.1) `[Supported Inference]`.
These are meters in DOS axes, the frame of a film slot: `STUNT.EXE`'s loader moves record `+0x02`–`+0x19` to actor `0x00`–`0x17` (§ 3.1), which puts the position at actor `+0x04`–`+0x0F`, the roll, pitch and yaw at `+0x10`–`+0x15` and `+0x18` at `+0x16`, the layout of `PLAYONE.EXE`'s film slot, whose position the view eye `DS:0x2A68` copies in axes with x and y negated against `[I1]` ([`memory-map.md`](../../playone-exe/memory-map.md)).
So a prop maps to `[I1]` as a film slot does ([`coordinates-and-units.md` § 1.2](../concepts/coordinates-and-units.md#12-right-handed-metric-basis-i1)), its angles through the same turn:

$$X_{\text{world}} = -x, \quad Y_{\text{world}} = -y, \quad Z_{\text{world}} = z$$

`[Supported Inference]`: from the shared layout, not yet from a film recorded from a set.

_Source: [a prop record is in DOS axes](../../../work/2026-12/1801_set-prop-axes/journal.md#2026-12-05-a-prop-record-is-in-dos-axes)._

---

## 4. Open Questions & Analysis Backlog

| Item ID | Topic | Description | Evidentiary Tier |
| :--- | :--- | :--- | :--- |
| `[BK-SET-01]` | Vehicle Tuning Bytes (`reserved_settings`) | Narrowed: header `0x36`–`0x51` are read by no `STUNT.EXE` instruction found by offset, printed by no TYPESET flip and 0 in the retail sets (§ 2.4). Open: whether a whole-header copy hands them to the game, and where the handbook's flight tuning lives. | `[Bounded Observation]` |
| `[BK-SET-02]` | Unknown Prop Bytes | Narrowed: `STUNT.EXE`'s loader and rule engine name bit 0 of `+0x02` (moved this tick) and bits 1, 3 and 4 of `+0x03` (rebuilt on load), and put `+0x18` in an actor state word the explosion and spawn handlers set (§ 3.1–3.3). Still unknown: what `+0x18` draws, and `+0x35`–`+0x3D`, which no `STUNT.EXE` instruction found reads by offset. | `[Bounded Observation]` |
| `[BK-SET-03]` | `change` Operand Scales | Closed: `STUNT.EXE`'s printer gives every property's scale, and its rule engine writes each `change` into the prop's own field for that property, so every scale is the prop record's; zoom is 8192 per unit, and `TYPESET`'s 2.5 for `0x4000` is its printer's error ([`set-events.md` § 1](set-events.md#1-file-layout-the-event-table-at-0x54)). | `[Established]` |
| `[BK-SET-04]` | Prop Record Field Map | Closed: the leading word is the 0-based prop slot, stored for occupied slots and always for slot 1, and the trailing word copies the next slot's flags, on all 129 sets and 2,032 records; the printed dumps name most other fields, and every byte is named or marked unknown with a count (§ 3.1). The unknown bytes are `[BK-SET-02]`. | `[Supported Inference]` |
| `[BK-SET-05]` | Event Action-Code Catalogue | Closed: `STUNT.EXE` picks each template by its type byte, its menus offer THEN `0`–`16`, and each handbook action matches one code by name ([`set-events.md` § 3](set-events.md#3-encoding)). | `[Supported Inference]` |

---

## 5. Attribution & Provenance

The technical specifications for the `.SET` format are synthesized from the following primary community research and analysis artifacts:

- **Neil Halelamien (2004):** Analysis of `.SET` file structures, binary diff analysis of Set Designer output files (`100000.SET`, `NOPROP1.SET`), bitmask decoding of vehicle and prop state flags, and the 2004 SIFA email thread (`corpus/siarchive/Developer/Notes_SETFile/Stunt_Island_SET_fileformat_notes.txt`, `corpus/siarchive/Developer/Notes_SETFile/SET_File_Email_Thread.txt`).
- **Dave Palmowski (1999–2004):** Analysis of prop list insertion for custom shockwave generators and prop catalog indices (`corpus/siarchive/Developer/Notes_SETFile/SET_File_Email_Thread.txt`).
- **Dean Newbury (2004):** SIFA correspondence and prop slot constraint analysis.
- **Doug Armknecht (2000–2002):** World coordinate space and island center offset documentation in film trajectory analyses (`corpus/siarchive/Developer/SI_FLM_Format/FLM_NOTES.md`).
- **The Assembly Line / Disney (1992):** The retail handbook (`corpus/siarchive/Docs/Manual/`), read as a primary source for authoring semantics; see [`research/handbook.md`](../../handbook.md).
- **Disney tutorial sets (1993):** Six sets printed by `TYPESET` in four `.TXT` files under `corpus/siarchive/Misc/Sets/` (`BOMBING`, `BOMBING2`, `DRIVING`, `FIND&HIT`, `FIND&HT2`, `REALISM`; `Printed at :Thu Jan 21 15:56:19 1993`), printed again with `REMOTE` in the revised handbook `corpus/siarchive/Docs/Disney_Support/SIUPDATE.TXT`; each dump names every header and prop setting.
- **Stunt Reel contributors (2026):** Resolution of the 80-byte stride historical error to exact 64-byte (`0x40`) stride, validation of 16.16 fixed-point math, and contract alignment.

---

## Ruled out

- *Contest sets that differ from their `SETS\` replicas, or that live in `STUNT.EXE`*: all 32 sit in `SCENES.RES` and match a replica byte for byte ([journal](../../../work/2026-12/1799_contest-sets/journal.md#2026-12-05-the-contest-scenes-in-scenesres)).
- *`prop_slot_id` as the record index*: it is the slot number, and every retail set skips at least one slot ([journal](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-17-prop-slot-words-and-per-offset-columns-on-the-retail-sets)).
- *`+0x18`–`+0x1D` as a velocity vector*: `+0x18` is always zero, and `+0x1A` and `+0x1C` hold −1, 0 or a slot number ([journal](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-17-prop-slot-words-and-per-offset-columns-on-the-retail-sets)).
- *`+0x20`–`+0x33` as a 20-byte trajectory state, `+0x35`–`+0x3F` as padding, and the hidden and locked bits of § 3.4*: the column counts in § 3.1 and § 3.4 contradict each ([journal](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-17-prop-slot-words-and-per-offset-columns-on-the-retail-sets)).
- *`+0x20`–`+0x25`, `+0x2E`–`+0x2F` and bits 1–2 of `+0x02` as set only for recording slots*: true of the retail sets, but community sets break them in slots 8–39 in 36, 32 and 40 records ([journal](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-20-prop-slot-rules-and-columns-on-all-129-sets)).
- *Visibility as bit 6 of `+0x02`*: that bit is never set in 2,032 records, and the printed Visible switch follows bit 6 of `+0x34` ([journal](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-20-printed-set-dumps-against-the-prop-bytes)).
- *0 at `+0x1A` or `+0x1C` as "no slot"*: the dumps print it as object 1, slot 0 ([journal](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-20-printed-set-dumps-against-the-prop-bytes)).
- *`+0x18`–`+0x19` or `+0x35`–`+0x3D` as a printed setting*: no flip of them tried on four `BOMBING.SET` props changes any line `TYPESET` prints, while the printed anims, Acceleration, Distance Anim, Locked and Placed each sit elsewhere ([journal](../../../work/2026-11/835_set-prop-fields/journal.md#2026-11-24-typeset-byte-flips-on-four-bombingset-prop-records)).

- *The trailing word as the editor writing 62 bytes from a table of 60-byte entries*: the actors are 90 bytes apart, and the loader and saver move the record in two runs, the second ending on the next actor's first word ([journal](../../../work/2026-12/1618_set-rule-engine/journal.md#2026-12-02-the-rule-engine-and-the-prop-loader-in-stuntexe)).
- *Initial view at header `0x3E`*: `STUNT.EXE` reads and writes it at `0x30`, and no TYPESET flip of `0x3E` prints a change ([journal](../../../work/2026-12/1798_set-remaining-fields/journal.md#2026-12-05-time-of-day-initial-view-tuning-bytes-and-the-shadow-and-explode-bits)).
- *A prop's x as `[I1]` X unchanged ($X_{\text{world}} = x$)*: the scale is right, but the record shares a film slot's DOS axes, so X is $-x$ ([journal](../../../work/2026-12/1801_set-prop-axes/journal.md#2026-12-05-a-prop-record-is-in-dos-axes)).
- *A collision window's size in a prop field*: each size is its own `PRODTOOL.RES` shape ([journal](../../../work/2026-12/1798_set-remaining-fields/journal.md#2026-12-05-collision-window-size-is-the-shape)).
- *Bits 1, 3 and 4 of `+0x03` as stored settings*: the loader rebuilds them from the visibility, motion and watch fields ([journal](../../../work/2026-12/1618_set-rule-engine/journal.md#2026-12-02-the-rule-engine-and-the-prop-loader-in-stuntexe)).

## Open questions

Whether a film recorded from a set starts its slot 0 at that set's prop 1 raw position words, which would confirm § 3.8's DOS axes.
The backlog in § 4 is this note's open work, in its order there; `[BK-SET-03]`, `[BK-SET-04]` and `[BK-SET-05]` are closed.
`[BK-SET-02]`'s remaining bytes are `+0x35`–`+0x3D`, which no `STUNT.EXE` instruction found reads by offset, and what `+0x18` draws; `PLAYONE.EXE`'s reads of a film's actors may name them.
Header `0x36`–`0x51` (`[BK-SET-01]`): whether any reader takes them, and where the handbook's flight tuning is stored.
Ten slot references, in 9 records of 6 sets, name a slot the set does not store; whether the player ignores them is open.
The event record's open questions are in [`set-events.md` § Open questions](set-events.md#open-questions).
