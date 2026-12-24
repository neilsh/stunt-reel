---
summary: "A sound item, in `RES\\` or a `.ALL`: a type byte (0 raw PCM, 1 companded blocks, 2 delta PCM, 3 XMIDI, 4 PC speaker), then its data; the type-1, type-2 and type-4 codes."
sidebar_label: "Sound chunk"
---
# Specification: Sound Chunk

## 1. Overview & File Identification

A sound chunk is one sound item: a segment of a `.RES` or `.SMP` file in `RES\` ([`res.ksy`](../res.ksy)), or a chunk of a film's `.ALL` with an id in `0xC000`-`0xCFFF` ([`all.md` § 3.1](../all.md#31-resource-id-partitioning)), which is a byte-identical copy of the former ([`linking.md` § 1](../../makeone-exe/linking.md#1-chunks-are-copies)).
It is never a file of its own.

- **Magic bytes:** none; the first byte is the type, `0x00`-`0x04`.
- **Byte order:** types 0, 2 and 4 are read a byte at a time; type 1 has little-endian words (§ 3.3); type 3 is a file of its own format ([`xmidi.md`](xmidi.md)).
- **No Creative Voice header:** earlier notes labelled these items `.VOC`, but none carries a `Creative Voice File` header.
- **Which files hold which types:** [`sound-files.md`](sound-files.md).
  **How `PLAYONE.EXE` plays them:** [`../../playone-exe/sound.md`](../../playone-exe/sound.md).

**Governing invariants:** [`[I4]`](../../../docs/SPEC.md#i4-discrete-simulation-ticks--cut-aware-sub-tick-interpolation) (a cue starts at its film tick) and [`[I7]`](../../../docs/SPEC.md#i7-asset-isolation--small-pure-rust-core-dependencies) (sound bytes are game data, read from the corpus at run time, never committed).
**Code:** [`sound.rs`](../../../crates/stunt-core/src/sound.rs) decodes types 0, 1, 2 and 4 (`decode_sample`; sound 0 of type 1, and type 4 as a 1-bit wave at the mixer's rate); [`test_audio_schemas.py`](../../../tests/test_audio_schemas.py) reads synthetic chunks through the schemas.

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
| `0x01` | Companded PCM in blocks: a sound index, code runs and block lists (§ 3.3) |
| `0x02` | A 4-bit delta code over unsigned 8-bit samples (§ 3.2) |
| `0x03` | Music: an XMIDI file, `FORM XDIR` first ([`xmidi.md`](xmidi.md)) |
| `0x04` | PC-speaker intervals; a 1-byte `04` is an empty stub (§ 3.4) |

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

### 3.3 Type 1: Companded Blocks

`[Established]` (static reading of the mixer, and every type-1 chunk below walks to its end).
Ops 4-6 and codings 0 and 5 are read in the code only: no chunk checked holds one.

A type-1 chunk stores absolute levels, not deltas: blocks play runs of 3-bit or 4-bit codes, each run through one row of a level table.
Offsets count from the byte after the type byte, and words are little-endian.

| Offset | Type | Field |
|---|---|---|
| 0 | `u16` | Sound count; 1 in every chunk read. The player asks for sound 0 |
| 2 | `u16` | Not read by the player; 0 in every chunk read |
| 4 | `u32` x count | Each sound's block list, from the payload start |

In every chunk read, offset 8 holds `0F` and nothing reads it, the code runs follow from offset 9, and the block list is last.

A block's first byte holds the op in bits 0-2, "last block" in bit 3 and the runs' coding in bits 4-6; in op 1, bits 4-7 are length bits.

| Op | Bytes | Meaning | In the chunks |
|---|---|---|---|
| 0, 7 | 1 | Nothing; `0F` ends every sound | 7 only |
| 1 | 2 | `4096 - ((b0 >> 4) << 8 \| b1)` samples of `0x80` | yes |
| 2 | 4 | Play one run at offset `b1 \| b2 << 8 \| (b3 & 7) << 16` | yes |
| 3 | 5 | Stretch (below) | yes, coding 3 |
| 4 | 5 | Repeat: the `N` runs follow one another, each played a step's plays | no |
| 5 | 5 | As 4, with a silence after each play | no |
| 6 | 2 | Skipped | no |

Ops 3-5 take the offset from `b1..b3` as op 2 does, a run count `N = 32 - (b3 >> 3)`, and from `b4` a quarter fraction (bits 0-1), `whole = 8 - bits 2-4` and `last` (bits 5-7).
Plays per step are `whole` plus the carry of the accumulated quarters.

- **Stretch:** `N` times, play that many runs, the *p*-th (from 0) at `base + (p mod (last + 1)) * frame bytes`; `base` then moves to the end of the last run played.
- **Op 5's gaps:** 2-byte descriptors read from the block stream after the block: the gap is bits 5-11 samples, bits 0-4 a signed step in half samples added per play, and one descriptor covers `16 - bits 12-15` plays.
  The count runs on into later op-5 blocks: the next descriptor is read only when it runs out.
  `[Established]` (static reading; no chunk checked holds op 5).

  _Source: [the op-5 gap count runs on across blocks](../../../work/2026-12/2954_sound-decoders/journal.md#2026-12-22-the-op-5-gap-count-runs-on-across-blocks)._

A run is a sequence of frames, bits least-significant first.
Code 0 ends the run, and the run's end is the byte after the one holding the end code's last bit.

| Coding | Frame | Codes | Row | In the chunks |
|---|---|---|---|---|
| 0 | none (a 20-byte step in a stretch) | bytes, each an unsigned sample; `00` ends | none | no |
| 3 | 8 bytes | 20 of 3 bits, from bit 4 | bits 0-3 | yes |
| 4 | 10 bytes | 19 of 4 bits, from bit 4 | bits 0-3 | yes |
| 5 | 13 bytes | 20 of 5 bits: the first at bit 3, the rest from bit 9 | `(bits 0-2) << 1 \| bit 8` | no |
| other | | An empty run | | no |

The level of code `c` (1 to `2^w - 1`, `w` the code width) in row `r`, with `top = 2^(w-1) - 1`, is `floor(128 + (c - top - 1) * (127 / top)^(r / 15) + 0.5)`.
It reproduces the player's three level tables (`cs:0x1D07`, `0x1D87`, `0x1E87`) without a mismatch.
A level then goes through the voice's volume table, as any sample does.

**Checked against the chunks.**

- All 244 corpus chunks (57 groups by id and bytes, in 76 archive files) and all 40 type-1 items of the unpatched `RES\` (66 groups together) walk to the end block, on the chunk's last byte, reading every byte but offset 8.
- Every group decodes to exactly the sample count of the Patch #3 type-2 item of its id: correlation 0.9906-0.9988 and a largest difference of 41 levels on effect ids, 0.9957-0.9992 and 19 on song ids.
  No pair is byte-equal.
- The song-id chunks (26 ids; 106 chunks in the 276 archives, 102 in the 264 distinct ones) are the original release's `MUSIC1.ESS`/`MUSIC2.ESS` recordings, `[Supported Inference]`: same id, same length and nearly the same waveform, but the original `.ESS` files are not held.

Patch #3 has no player for this type ([`sound.md` § 2](../../playone-exe/sound.md#2-from-cue-to-start)).

_Source: [type 1 is block-companded PCM](../../../work/2026-12/2898_sound-chunk-types/journal.md#2026-12-22-type-1-is-block-companded-pcm)._

### 3.4 Type 4: PC-Speaker Intervals

`[Established]` (static reading of the player's own INT 8 handler, the same instructions in both builds).

A type-4 chunk is a list of speaker edge times, a 1-bit waveform.
Each byte `b` is one interval of PIT channel 0, at 1,193,182 Hz:

- **Nonzero:** flip the speaker (bit 1 of port `0x61`), then wait `16 * b` ticks (13.4 µs to 3.42 ms).
- **Zero:** wait 4,096 ticks (3.43 ms) without a flip.

The sound ends at the chunk's length, not at a code.
Cue flag bit `0x80` restarts it from the first byte; the cue's volume is ignored; there is one voice, and a new type-4 cue replaces it.
A 1-byte stub has no intervals, so it only silences the voice.

The PIT is in mode 3, where a new count loads at the next half period, so a real interval would be half the old count plus half the new, `[Hypothesis]` from the timer chip's documented behaviour, not measured; the total is unchanged but for the ends.

| `COMMNSND.ZCR` item | Intervals | Zero | Total ticks | ms |
|---|---|---|---|---|
| `0xC319` | 1,838 | 71 | 1,835,440 | 1,538.3 |
| `0xC31B` | 142 | 46 | 322,848 | 270.6 |
| `0xC31C` | 122 | 5 | 98,656 | 82.7 |
| `0xC31D` | 208 | 0 | 132,096 | 110.7 |

The other 28 of its 32 items are the stub.
All 31 corpus type-4 chunks equal the item of their id.

_Source: [type 4 is a list of speaker edge times](../../../work/2026-12/2898_sound-chunk-types/journal.md#2026-12-22-type-4-is-a-list-of-speaker-edge-times)._

---

## 4. Open Questions & Analysis Backlog

| ID | Topic | Current evidence | Tier | Handling |
| :--- | :--- | :--- | :---: | :--- |
| **Q-SND-03** | Whether type 2's rows mean the same in other releases | Every type-2 chunk of the corpus decodes cleanly with this table; the unmatched ids under `0xC0` and `0xC1` are type 1, and those under `0xC8`-`0xCC` (user banks) were not listened to. | `[Supported Inference]` | Decode them with this table. |
| **Q-SND-04** | Loading (was `all.md` Q-ALL-03) | Q-ALL-03 inferred the chunks were loaded into Sound Blaster buffers at scene start; `0x4E99` loads the chunk (`0x4C41`) when its cue starts; whether that reads the file or a copy loaded at film start is unread. | `[Bounded Observation]` | None needed to play. |
| **Q-SND-05** | Two odd chunks | Two community chunks in the sound range start `0x20` and `0xDB` (`FLASH.ALL`); whether they are sounds at all. | `[Bounded Observation]` | `decode_sample` returns `None`. |

---

## 5. Attribution & Provenance

- **Adrian Stephens**: engine author of `PLAYONE.EXE`, whose loader and mixer define the type byte and the delta code.
- **Dave Palmowski**: `ResMaker` (`corpus/siarchive/SITools/ResMaker/`), the community's tool for the `.RES` files that carry these items.
- The corpus archives this note counts are the `.ALL` files under `corpus/`, the community films' and the demo's among them.

## Ruled out

- **A 26-byte Creative Voice header:** `PLAYONE.EXE` dispatches on the chunk's first byte and passes the rest as data; no chunk of the corpus starts with `Creative Voice File` ([the 0x9C handler](../../../work/2026-12/2247_web-player-sound/journal.md#2026-12-11-the-0x9c-handler-the-cues-start-and-the-mixer)).
- **Type 4 as tone or note pairs, a PWM stream, or the zero crossings of the whole digital item of its id:** each byte is one interval of one channel, no period is fixed, and the durations differ (1.54 s against 2.20 s for `0xC319`) ([type 4](../../../work/2026-12/2898_sound-chunk-types/journal.md#2026-12-22-type-4-is-a-list-of-speaker-edge-times)).
