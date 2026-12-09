---
summary: "`.SET` prop records: one 64-byte record per occupied slot (0-based slot word, next slot's flags at the end), the field map from TYPESET dumps and flips, the flag bits STUNT.EXE rebuilds."
sidebar_label: ".SET props"
---
# .SET Prop Records

Reference split out of [`set.md`](set.md), the `.SET` specification; § 3.1 to § 3.4 there stand in for the sections below.
The prop stride is in [`set.ksy`](set.ksy); the field map below is kept in Markdown because the schema leaves each record raw.

## 1. Prop Record Table (Exact 64-Byte Stride `0x40`)

Prop records begin where the events end, at `0x54 + 67 × num_events`, and run to end of file in 64-byte strides ([`set.md` § 3.5](set.md#35-file-layout-the-event-table-at-0x54)); [`set.ksy`](set.ksy) owns that stride and leaves each record's fields raw.

**A record is stored for each occupied prop slot, and for slot 1 always.**
Its leading word is the 0-based slot number, so the handbook's prop slot 1, the stunt aircraft, is word 0; the authoring tools offer 40 slots, of which slots 1 to 8 record film (*handbook* p.62; [`GLOSSARY.md`](../../../GLOSSARY.md)).
On all 129 corpus sets (2,032 records) the word starts at 0, strictly increases through each file and never exceeds 39, matching `STUNT.EXE`'s `Prop 1 needs to be placed` ([`sets.md` § 2](../../stunt-exe/sets.md#2-stuntexe-alone-reads-and-writes-set)); `TYPESET` prints exactly the stored words `N − 1` as `Prop #N` in the 80 props of the 7 printed sets the corpus holds.
114 of the 129 sets skip at least one slot, so the word equals its record index only up to the first gap: 427 words sit at or above their set's record count and 1,262 differ from their index.
`[Supported Inference]`: the handbook names the 40 slots, the printed dumps number them, and the bytes keep to them in every set.
`mise run verify-corpus -- --schema set --strict` checks the start, the order, the range and the trailing word below, and passes on all 129 sets.

**The trailing word belongs to the next slot.**
Bytes `+0x3E`–`+0x3F` equal bytes `+0x02`–`+0x03` of the record for the next slot number in 1,725 of 1,725 records whose next slot is present.
`STUNT.EXE` keeps each slot as a 90-byte actor, 40 in a row; its loader and saver move a record's `+0x02`–`+0x19` to and from actor `0x00`–`0x17` and its `+0x1A`–`+0x3F` to and from actor `0x36`–`0x5B`, whose last two bytes are the next actor's `0x00`–`0x01`.
The saver writes every slot with a nonzero shape and slot 1 whatever its shape, so all 36 retail sets store slot 1, each with shape 0.
`[Established]` for the loader's and saver's reads ([`sets.md` § 7](../../stunt-exe/sets.md#7-the-rule-engine)).
[`crates/stunt-core/src/set.rs`](../../../crates/stunt-core/src/set.rs) reads and writes a set losslessly and keeps this rule: each prop whose next slot is stored gets that slot's `+0x02`–`+0x03` on write.
_Source: [STUNT.EXE's prop loader](../../../work/2026-12/1618_set-rule-engine/journal.md#2026-12-02-the-rule-engine-and-the-prop-loader-in-stuntexe); [retail slots](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-17-prop-slot-words-and-per-offset-columns-on-the-retail-sets); [all 129 sets](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-20-prop-slot-rules-and-columns-on-all-129-sets)._

**The printed dumps name most fields.**
`TYPESET` prints each prop's settings by name, and a field below that cites a printed name matches it in every dumped prop that prints it, over the 7 printed sets the corpus holds; the counts are in the journal entry.
The method decides what some fields hold: a Seek, Spot, Follow or Attach prop acts on its method object, and Spot, Follow and Attach props store a distance and an offset from it where Face, Free and Seek props store a speed and a heading (*handbook* p.68).
`TYPESET` prints an angle at `+0x16` or `+0x2A` as the negated BAM value: a stored `0xC000` (−90°) prints as yaw 90.
_Source: [printed dumps](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-20-printed-set-dumps-against-the-prop-bytes)._

The *Observed* column counts the 2,032 records of the 129 sets, split where it matters into slots 0–7 (642 records, the recording slots) and 8–39 (1,390).
A field named *unknown* has no reading yet.

| Relative Offset | Size | Type | Field Name | Description | Observed | Evidentiary Tier |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `+0x00` | 2 | `u16` | `prop_slot_id` | Prop slot, 0-based (handbook slot − 1, printed `Prop #`); stored slots only, ascending | 0–39, ascending from 0 in 129 of 129 sets; high byte 0 in 2,032 | `[Supported Inference]` |
| `+0x02` | 1 | `u8` | `behavior_flags` | Behavior and interaction bitfield (see § 2) | bit 0 set in 2,028; bits 1–2 set in 362, 40 of them in slots 8–39 | `[Supported Inference]` |
| `+0x03` | 1 | `u8` | `placement_flags` | World placement and shadow bitfield (see § 3) | bit 0 set in 2,030 | `[Bounded Observation]` |
| `+0x04` | 2 | `u16` | `object_model_id` | Catalog ID mapping `.SOD` geometry: `(res_index << 8) \| item_index` | varies | `[Established]` |
| `+0x06` | 4 | `i32` | `coord_x_fixed` | East/West position in 16.16 fixed point, DOS axes like a film slot ([`set.md` § 3.8](set.md#38-editor-to-world-coordinate-conversion-i1)): $x = (x_{\text{editor}} - 100000) / 10$, printed E/W, and $X_{\text{world}} = -x$ | −10030.0 to 10000.0 | `[Established]` scale, `[Supported Inference]` sign |
| `+0x0A` | 4 | `i32` | `coord_y_fixed` | Altitude in 16.16 fixed point, negated: $y = -\text{altitude}_{\text{editor}} / 10$, so up is negative | −4107.3 to 0.0 | `[Supported Inference]` |
| `+0x0E` | 4 | `i32` | `coord_z_fixed` | North/South position in 16.16 fixed point: $Z = (z_{\text{editor}} - 100000) / 10$; printed N/S | −10030.0 to 10000.0 | `[Established]` |
| `+0x12` | 2 | `i16` | `roll_bam` | Roll orientation angle in 16-bit BAM ($0..65535 \equiv 0..2\pi$) | varies | `[Established]` |
| `+0x14` | 2 | `i16` | `pitch_bam` | Pitch orientation angle in 16-bit BAM | varies | `[Established]` |
| `+0x16` | 2 | `i16` | `yaw_bam` | Yaw (heading) orientation angle in 16-bit BAM; printed Yaw is its negation | varies | `[Established]` |
| `+0x18` | 2 | `u16` | `unknown_18` | Loads into actor `0x16`, a state word the game's explosion and spawn handlers set and step, the drawing code reads and the recorder tapes; what it draws is unread; flipped, no printed change | 0 in 2,032 | `[Supported Inference]` |
| `+0x1A` | 2 | `i16` | `watch_object` | Slot the prop watches (printed Watch Object − 1); the watch switch is § 2's bit 1 | −1 in 306, all with watch off; positive values name a slot present in the same set in 126 of 130, never the prop's own | `[Supported Inference]` |
| `+0x1C` | 2 | `i16` | `method_object` | Slot a Seek, Spot, Follow or Attach prop acts on (printed Method Object − 1) | −1 in 27; positive values name a slot present in the same set in 313 of 319, never the prop's own | `[Supported Inference]` |
| `+0x1E` | 2 | `u16` | `speed` | Face, Free and Seek props: speed, about 12.01 per printed unit ([`set-events.md`](set-events.md#1-file-layout-the-event-table-at-0x54) `change speed` scale). Spot, Follow and Attach: printed Distance × 51.2 | varies | `[Supported Inference]` |
| `+0x20` | 2 | `u16` | `zoom` | Camera zoom × 8192, so `0x2000` is 1.0; printed for slots 0–7 only; the word `change zoom` writes, and the ceiling of auto zoom in flight | `0x2000` in 1,390 of 1,390 in slots 8–39; 0.20 to 7.99 | `[Bounded Observation]` |
| `+0x22` | 2 | `i16` | `roll_anim` | Printed Roll Anim, in degrees per second | `+0x22`–`+0x27` nonzero in 103 (50 in slots 0–7) | `[Bounded Observation]` |
| `+0x24` | 2 | `i16` | `pitch_anim` | Printed Pitch Anim | see `+0x22` | `[Bounded Observation]` |
| `+0x26` | 2 | `i16` | `yaw_anim` | Printed Yawing Anim, negated | see `+0x22` | `[Bounded Observation]` |
| `+0x28` | 2 | `i16` | `heading_pitch_bam` | Heading pitch, or for Spot, Follow and Attach the offset pitch, in BAM | nonzero in 406 | `[Supported Inference]` |
| `+0x2A` | 2 | `i16` | `heading_yaw_bam` | Heading yaw, or for Spot, Follow and Attach the offset yaw, in BAM; printed as its negation | nonzero in 485 | `[Supported Inference]` |
| `+0x2C` | 2 | `i16` | `heading_pitch_anim` | Printed Heading Pitch Anim on the Free props, Offset Pitch Anim on the Spot prop | `+0x2C`–`+0x2F` nonzero in 50 (14 in slots 0–7) | `[Bounded Observation]` |
| `+0x2E` | 2 | `i16` | `heading_yaw_anim` | Printed Heading Yaw Anim on the Free props, Offset Yaw Anim on the Spot prop, negated | see `+0x2C` | `[Bounded Observation]` |
| `+0x30` | 1 | `u8` | `method` | Prop method: `0` Face, `1` Free, `2` Seek, `3` Spot, `4` Follow, `5` Attach, the handbook's order (*handbook* p.68) | 0–5 in 2,032 | `[Supported Inference]` |
| `+0x31` | 1 | `u8` | `method_high` | High byte of the method word `TYPESET` reads at `+0x30`; every nonzero value tried changes the prop's printed lines or its method name, except `0x40` on the Spot prop | 0 in 2,032 | `[Bounded Observation]` |
| `+0x32` | 2 | `i16` | `acceleration` | Printed Acceleration on the Free props, Distance Anim on the Spot prop, as about 0.2601 × the word (`0x4000` prints 4261, the `change acceleration` scale in [`set-events.md`](set-events.md#1-file-layout-the-event-table-at-0x54)) | `+0x32`–`+0x33` 0 in 2,009 | `[Bounded Observation]` |
| `+0x34` | 1 | `u8` | `display_flags` | Bitfield; bit 6 set hides the prop (see § 4) | `0x00`, `0x40`, `0x80` or `0xC0` in 2,029 of 2,032 | `[Bounded Observation]` |
| `+0x35`–`+0x3D` | 9 | `u8[9]` | `unknown_35` | Unknown; loads into actor `0x51`–`0x59`, which no instruction found reads by offset and the film-replay code overwrites through a pointer; flipped, no printed change | nonzero in 607 | `[Bounded Observation]` |
| `+0x3E`–`+0x3F` | 2 | `u8[2]` | `next_slot_flags` | Copy of the next slot's `+0x02`–`+0x03`: the next actor's first word, which the saver writes with this one | equal in 1,725 of 1,725 where that slot is present | `[Established]` |

**The anim, acceleration and method-high rows rest on `TYPESET` byte flips**, since the dumps print every Anim, Acceleration and Distance Anim as 0: on four `BOMBING.SET` props (Face, Spot and two Free), `[Bounded Observation]`: one set and one `TYPESET` build (MD5 `40a0c481…`); then on `BOMBING.SET` prop #2, Watch on, set to Seek, Follow and Attach in turn with `+0x1A`–`+0x33` flipped, `[Bounded Observation]`: those three dumps.
Every flipped anim word prints within 1 of $\text{value} \times 360 / 65536 \times 50$ (`0x4000` prints 4500, `0x0001` prints 0); the Yawing, Heading Yaw and Offset Yaw anims print negated, as the yaw angles do, and the roll and pitch anims do not.
That scale is degrees per second for a word in BAM per tick at 50 Hz, and the heading anims would then be the rates of `+0x28` and `+0x2A`; both readings are `[Supported Inference]`, since no flip shows a prop move.
Seek prints `+0x1E` as Speed and `+0x32` as Acceleration and no line from `+0x22`–`+0x2F`; Follow and Attach print `+0x1E` as Distance, `+0x28`/`+0x2A` as Offset Pitch and Yaw, `+0x2C`/`+0x2E` as their anims, `+0x32` as Distance Anim, and no line from `+0x22`–`+0x27`.
Seek's dump hides anims the mover still steps: its roll anim, stepped for every method, and its pitch and yaw anims, which its tail steps while Watch is off ([`sets.md` § 7.1](../../stunt-exe/sets.md#71-the-prop-method-handlers)).
Where a prop's dump had no line for a field, flipping its bytes showed no change: `+0x22`–`+0x27` on the Spot prop and on the Free prop in a recording slot, whose dumps print no Roll, Pitch or Yaw, and `+0x2C`–`+0x2F` and `+0x32` on the Face prop, whose dump prints no heading or Acceleration.
On the Spot prop a `+0x31` of `0x01` prints an empty method name and `0x02` to `0x20` print `(null)`, with no other line changed, `0x40` changes nothing, and `0x80` and `0xFF` change which lines print; on the Face and Free props every nonzero value tried changes which lines print.
`+0x18`–`+0x19` and `+0x35`–`+0x3D` (every single-bit flip and the fills `0x00` and `0xFF` of each byte), bit 0 of `+0x02` and bits 1, 3 and 4 of `+0x03` printed no change on any of the four props; `TYPESET` does not print them, which leaves open whether the game reads them.
_Source: [TYPESET byte flips](../../../work/2026-11/835_set-prop-fields/journal.md#2026-11-24-typeset-byte-flips-on-four-bombingset-prop-records); [flips on Seek, Follow and Attach props](../../../work/2026-12/1803_prop-method-handlers/journal.md#2026-12-05-typeset-byte-flips-on-seek-follow-and-attach-props)._

**In flight**, `STUNT.EXE` steps the anims and acceleration for every method, moves Face, Free and Seek props by `+0x1E`, and places Spot, Follow and Attach props at distance `+0x1E` from the method object; which fields each method reads and writes, and in what order, is in [`sets.md` § 7.1](../../stunt-exe/sets.md#71-the-prop-method-handlers). `[Established]`
A Follow prop flown with offset pitch `0x4000` reached Y +12.5, 16 below its object at −3.5 in this row's sense, and was clamped to 0; with `0xC000` it reached −19.5 and kept it; a clamp of positive Y fits up being negative, but no flight shows which way is up. `[Bounded Observation]`
_Source: [the six prop method handlers in STUNT.EXE](../../../work/2026-12/1803_prop-method-handlers/journal.md#2026-12-05-the-six-prop-method-handlers-in-stuntexe); [flying the method handlers](../../../work/2026-12/1830_method-flight-tests/journal.md#2026-12-05-flying-the-method-handlers-in-stuntexe)._

## 2. Prop Behavior Flags (`behavior_flags`, `+0x02`)

| Bit | Meaning |
| :--- | :--- |
| 0 | Moved this tick: game state, rewritten every tick |
| 1 | Watch: track the watch object (`+0x1A`) |
| 2 | Autozoom |
| 3 | Collision |
| 5 | Explosion: the prop can be blown up |
| 4, 6, 7 | Never set in the 2,032 records |

Bits 1, 2, 3 and 5 each match one printed switch, Watch, Autozoom, Collision and Explosion, in every printed prop of the 7 dumped sets the corpus holds. `[Supported Inference]`
Bit 5 is the editor's EXP switch and bit 3 its COLL: on two `BALLOON.SET` props, flipping bit 5 toggles only the printed Explosion and bit 3 only Collision. `[Bounded Observation]`
Flipping bit 0 on four `BOMBING.SET` props, and bits 4, 6 and 7 on one, changes no printed line. `[Bounded Observation]`
In `STUNT.EXE`, bit 0 is the mark the game clears on every active actor each tick and sets when it moves one, so a set stores whatever it held when saved; set in 2,028 of 2,032 records.
`change collideability` and `change auto zoom` write bits 3 and 2, and auto zoom runs in flight while bit 2 is set. `[Established]`
_Source: [flips](../../../work/2026-11/835_set-prop-fields/journal.md#2026-11-24-typeset-byte-flips-on-four-bombingset-prop-records); [129 sets](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-20-prop-slot-rules-and-columns-on-all-129-sets); [header fields and flag bits](../../../work/2026-12/1798_set-remaining-fields/journal.md#2026-12-05-time-of-day-initial-view-tuning-bytes-and-the-shadow-and-explode-bits); [STUNT.EXE's prop loader](../../../work/2026-12/1618_set-rule-engine/journal.md#2026-12-02-the-rule-engine-and-the-prop-loader-in-stuntexe)._

## 3. Prop Placement Flags (`placement_flags`, `+0x03`)

| Bit | Meaning | Set in the 2,032 records |
| :--- | :--- | :--- |
| 0 | Placed in world (1 = active entity, 0 = empty) | 2,030 |
| 1 | Visible in flight; set by the loader | 1,991 |
| 2 | Shadow: cast a ground shadow | |
| 3 | Moves: rebuilt by the loader | 882 |
| 4 | Turns or watches: rebuilt by the loader | 1,810 |
| 5–7 | Cleared by the loader | 0 |

Bit 2 matches the printed Shadow switch in every dumped prop `[Supported Inference]`, and it is the editor's SHD switch: on two `BALLOON.SET` props, flipping it toggles only the printed Shadow. `[Bounded Observation]`
Every dumped prop prints `Placed :On`; clearing bit 0 on the `BOMBING.SET` Face prop in slot 0 prints `Placed :Off` and changes nothing else, and flipping bits 1, 3 and 4 on four `BOMBING.SET` props, and bits 5 to 7 on one, changes no printed line. `[Bounded Observation]`
`STUNT.EXE`'s loader keeps only bits 0 and 2 of the stored byte and rebuilds the rest, so bits 1, 3 and 4 are the game's state when the set was saved. `[Established]`
It sets bit 1, which the flight start clears for a prop whose `+0x34` bit 6 hides it, and which `change visibility` sets and clears.
It sets bits 3 and 4 and clears bits 5 to 7; then, for every prop but slot 0's, it clears bits 1 and 2 when the shape is 0 (the loader sets bit 1 again afterwards), and for a Face or Free prop only, clears bit 3 when speed (`+0x1E`) and acceleration (`+0x32`) are both 0 and bit 4 when the watch object (`+0x1A`) is negative and the three anims (`+0x22`–`+0x27`) are 0.
Recomputed this way, bits 3 and 4 match the stored bits in all 679 records of the 36 retail sets outside slot 0. `[Supported Inference]`
_Source: [flips](../../../work/2026-11/835_set-prop-fields/journal.md#2026-11-24-typeset-byte-flips-on-four-bombingset-prop-records); [129 sets](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-20-prop-slot-rules-and-columns-on-all-129-sets); [STUNT.EXE's prop loader](../../../work/2026-12/1618_set-rule-engine/journal.md#2026-12-02-the-rule-engine-and-the-prop-loader-in-stuntexe); [flag bits](../../../work/2026-12/1798_set-remaining-fields/journal.md#2026-12-05-time-of-day-initial-view-tuning-bytes-and-the-shadow-and-explode-bits)._

## 4. Prop Display Flags (`display_flags`, `+0x34`)

Bit 6 set hides the prop: it is set exactly where the dump prints `Visible :Off`, in 80 of 80 printed props. `[Supported Inference]`
On the 2,032 records the byte is `0x00`, `0x40`, `0x80` or `0xC0` in 2,029, so its other variation sits in bit 7, set in 103 records; no dumped prop sets bit 7, and every one prints `Locked :Off`.
Bit 7 is Locked: setting it on four `BOMBING.SET` props turns `Locked :Off` into `Locked :On` and changes nothing else. `[Bounded Observation]`
Bits 2 and 3 are set in 2 records, both recording slots. `[Bounded Observation]`
_Source: [all 129 sets](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-20-prop-slot-rules-and-columns-on-all-129-sets); [TYPESET byte flips](../../../work/2026-11/835_set-prop-fields/journal.md#2026-11-24-typeset-byte-flips-on-four-bombingset-prop-records)._

## Ruled out

- *`prop_slot_id` as the record index*: it is the slot number, and every retail set skips a slot ([journal](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-17-prop-slot-words-and-per-offset-columns-on-the-retail-sets)).
- *`+0x18`–`+0x1D` as a velocity vector*: `+0x18` is always zero, and `+0x1A` and `+0x1C` hold −1, 0 or a slot number ([journal](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-17-prop-slot-words-and-per-offset-columns-on-the-retail-sets)).
- *`+0x20`–`+0x33` as a 20-byte trajectory state, `+0x35`–`+0x3F` as padding, and hidden and locked bits at bits 2 and 3 of `+0x34`*: the column counts in § 1 and § 4 contradict each ([journal](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-17-prop-slot-words-and-per-offset-columns-on-the-retail-sets)).
- *`+0x20`–`+0x25`, `+0x2E`–`+0x2F` and bits 1–2 of `+0x02` as set only for recording slots*: true of the retail sets, but community sets break them in slots 8–39 in 36, 32 and 40 records ([journal](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-20-prop-slot-rules-and-columns-on-all-129-sets)).
- *Visibility as bit 6 of `+0x02`*: never set in 2,032 records; the printed Visible switch follows bit 6 of `+0x34` ([journal](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-20-printed-set-dumps-against-the-prop-bytes)).
- *0 at `+0x1A` or `+0x1C` as "no slot"*: the dumps print it as object 1, slot 0 ([journal](../../../work/2026-11/483_set-prop-slots/journal.md#2026-11-20-printed-set-dumps-against-the-prop-bytes)).
- *`+0x18`–`+0x19` or `+0x35`–`+0x3D` as a printed setting*: no flip of them tried on four `BOMBING.SET` props changes any line `TYPESET` prints, while the printed anims, Acceleration, Distance Anim, Locked and Placed each sit elsewhere (§ 1) ([journal](../../../work/2026-11/835_set-prop-fields/journal.md#2026-11-24-typeset-byte-flips-on-four-bombingset-prop-records)).
- *The trailing word as the editor writing 62 bytes from a table of 60-byte entries*: the actors are 90 bytes apart, and the loader and saver move the record in two runs, the second ending on the next actor's first word ([journal](../../../work/2026-12/1618_set-rule-engine/journal.md#2026-12-02-the-rule-engine-and-the-prop-loader-in-stuntexe)).
- *Bits 1, 3 and 4 of `+0x03` as stored settings*: the loader rebuilds them from the visibility, motion and watch fields ([journal](../../../work/2026-12/1618_set-rule-engine/journal.md#2026-12-02-the-rule-engine-and-the-prop-loader-in-stuntexe)).

## Open questions

What `+0x18` draws and what reads `+0x35`–`+0x3D` are `[BK-SET-02]` ([`set.md` § 4](set.md#4-open-questions--analysis-backlog)).
Ten slot references, in 9 records of 6 sets, name a slot the set does not store; whether the player ignores them is open.
