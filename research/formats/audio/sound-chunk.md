---
summary: "A sound item, in `RES\\` or a `.ALL`: one type byte (0 raw PCM, 1 banked, 2 4-bit delta PCM, 3 XMIDI music, 4 PC speaker), then its data; the type-2 delta code."
sidebar_label: "Sound chunk"
---
# Specification: Sound Chunk

## 1. Overview & File Identification

A sound chunk is one sound item: a segment of a `.RES` or `.SMP` file in `RES\` ([`res.ksy`](../res.ksy)), or a chunk of a film's `.ALL` with an id in `0xC000`-`0xCFFF` ([`all.md` § 3.1](../all.md#31-resource-id-partitioning)), which is a byte-identical copy of the former ([`linking.md` § 1](../../makeone-exe/linking.md#1-chunks-are-copies)).
It is never a file of its own.

- **Magic bytes:** none; the first byte is the type, `0x00`-`0x04`.
- **Byte order:** single bytes only.
- **No Creative Voice header:** earlier notes labelled these items `.VOC`, but none carries a `Creative Voice File` header.
- **Which files hold which types:** [`sound-files.md`](sound-files.md).
  **How `PLAYONE.EXE` plays them:** [`../../playone-exe/sound.md`](../../playone-exe/sound.md).

**Governing invariants:** [`[I4]`](../../../docs/SPEC.md#i4-discrete-simulation-ticks--cut-aware-sub-tick-interpolation) (a cue starts at its film tick) and [`[I7]`](../../../docs/SPEC.md#i7-asset-isolation--small-pure-rust-core-dependencies) (sound bytes are game data, read from the corpus at run time, never committed).
**Code:** [`sound.rs`](../../../crates/stunt-core/src/sound.rs) decodes types 0 and 2 (`decode_sample`); synthetic chunks of each type are built in [`test_audio_schemas.py`](../../../tests/test_audio_schemas.py).

---

## 2. Header & Memory Layout

The byte layout is [`sound_chunk.ksy`](sound_chunk.ksy): the type byte, then the data, `length - 1` bytes, whose meaning the type gives.
The chunk carries no length, rate or loop field of its own: its length is the container's, and the rate and looping come from the player ([`../../playone-exe/sound.md`](../../playone-exe/sound.md)).
`[Established]` (static reading of `PLAYONE.EXE`'s loader, which passes the data from the second byte on).

_Source: [the 0x9C handler, the cue's start and the mixer](../../../work/2026-12/2247_web-player-sound/journal.md#2026-12-11-the-0x9c-handler-the-cues-start-and-the-mixer)._

---

## 3. Data Structures & Opcode Table

### 3.1 The Type Byte

| Type | Data |
|---|---|
| `0x00` | Unsigned 8-bit mono PCM, `0x80` silence, one byte per sample; a 1-byte `00` is an empty stub |
| `0x01` | A banked form: an index table, then blocks with data, repeat and end types (§ 4) |
| `0x02` | A 4-bit delta code over unsigned 8-bit samples (§ 3.2) |
| `0x03` | Music: an XMIDI file, `FORM XDIR` first ([`xmidi.md`](xmidi.md)) |
| `0x04` | PC-speaker sound; a 1-byte `04` is an empty stub (§ 4) |

`[Established]` for the dispatch on the type (static reading of both builds).

### 3.2 The Type-2 Delta Code

The sample starts at `0x80` in row 0 of a 16 x 16 table of signed steps (`PLAYONE.EXE` `cs:0x16A`, image `0x1E00A`; row 0 steps -7 to 7, row 15 -128 to 127, entry 8 of every row 0).
Each nonzero 4-bit code, high nibble first, adds its row's step, wrapping at 8 bits.
A zero high nibble sets the row to the byte's low nibble, or, with that zero too, returns to row 0 when the next byte's high nibble is nonzero and ends the sample when it is zero.
A zero low nibble after a code ends the sample at a zero next byte, else takes that byte's high nibble as the row and its low nibble as the next code.
Every type-2 item in the patched `RES\` opens with a byte below `0x10`, so it sets its first row before its first code (row 0 when that byte is `00`).
_Source: [the sound files in RES](../../../work/2026-12/2581_audio-docs/journal.md#2026-12-12-the-sound-files-in-res)._

`[Established]`: static reading, and every type-2 chunk of the corpus decodes to an end marker or to its last byte.
The table and the decoder are `stunt_core::sound`.

_Source: [the 0x9C handler, the cue's start and the mixer](../../../work/2026-12/2247_web-player-sound/journal.md#2026-12-11-the-0x9c-handler-the-cues-start-and-the-mixer), [the sound chunks of the corpus archives](../../../work/2026-12/2247_web-player-sound/journal.md#2026-12-11-the-sound-chunks-of-the-corpus-archives)._

---

## 4. Open Questions & Analysis Backlog

| ID | Topic | Current evidence | Tier | Handling |
| :--- | :--- | :--- | :---: | :--- |
| **Q-SND-01** | Type 1's banked layout | `PLAYONE.EXE` passes it to mixer mode 1 with a length of 0, which indexes a table at the data's start and walks blocks of data, repeat and end types (`0x1EF1E..0x1EFF1`); not followed further. 244 corpus chunks, none in the patched `RES\` ([`sound-files.md`](sound-files.md)); 138 of them (31 ids) are the unpatched build's own encoding of effect items (`0xC31F`, `0xC545`-`0xC56A`, type 2 in the patched build), so a decoder can be checked against the type-2 decode of the same sound; the 102 on song ids are probably the original `MUSIC` copies ([`sound-effects.md`](sound-effects.md#chunks-no-item-matches)). | `[Bounded Observation]` | `decode_sample` returns `None`; the web player plays it silent. |
| **Q-SND-02** | Type-4 PC-speaker data | Stored for the PC-speaker path, not decoded. Of `COMMNSND.ZCR`'s 32 items, 28 are the 1-byte stub; the demo's `CTRY.ALL` holds one 1,839-byte type-4 chunk. | `[Bounded Observation]` | Not played. |
| **Q-SND-03** | Whether type 2's rows mean the same in other releases | Every type-2 chunk of the corpus decodes cleanly with this table; the unmatched ids under `0xC0` and `0xC1` are type 1, and those under `0xC8`-`0xCC` (user banks) were not listened to. | `[Supported Inference]` | Decode them with this table. |
| **Q-SND-04** | Loading (was `all.md` Q-ALL-03) | Q-ALL-03 inferred the chunks were loaded into Sound Blaster buffers at scene start; `0x4E99` loads the chunk (`0x4C41`) when its cue starts; whether that reads the file or a copy loaded at film start is unread. | `[Bounded Observation]` | None needed to play. |
| **Q-SND-05** | Two odd chunks | Two community chunks in the sound range start `0x20` and `0xDB` (`FLASH.ALL`); whether they are sounds at all. | `[Bounded Observation]` | `decode_sample` returns `None`. |

---

## 5. Attribution & Provenance

- **Adrian Stephens**: engine author of `PLAYONE.EXE`, whose loader and mixer define the type byte and the delta code.
- **Dave Palmowski**: `ResMaker` (`corpus/siarchive/SITools/ResMaker/`), the community's tool for the `.RES` files that carry these items.
- The corpus archives this note counts are `corpus/siarchive/Films/` and the demo's `corpus/stisldem/`.

## Ruled out

- **A 26-byte Creative Voice header:** `PLAYONE.EXE` dispatches on the chunk's first byte and passes the rest as data; no chunk of the corpus starts with `Creative Voice File` ([the 0x9C handler](../../../work/2026-12/2247_web-player-sound/journal.md#2026-12-11-the-0x9c-handler-the-cues-start-and-the-mixer)).
