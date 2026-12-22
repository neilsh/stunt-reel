# Journal: sound chunk types 1 and 4

Offsets are load-image offsets of the unpatched `corpus/stuntisl/PLAYONE.EXE`; the mixer's `cs:n` is image `0x1DEA0 + n`.
"Patch #3 image" is the load image of `builds/patch3/PLAYONE.EXE`.
The counts and statistics come from [`walk_chunks.py`](walk_chunks.py), whose output is [`walk.txt`](walk.txt):

```
CLAUDE_CODE_REMOTE=true mise run cloud-session-start
mise run cloud-assets -- fetch corpus-community-films-all
mise exec -- uv run python work/2026-12/2898_sound-chunk-types/walk_chunks.py > work/2026-12/2898_sound-chunk-types/walk.txt
```

## 2026-12-22: type 1 is block-companded PCM

**Question.** What the type-1 (banked) bytes encode (Q-SND-01).

**Method.** At `main` `44acf94`: `mise run re-tool -- disasm 0x1E550 0x1E720`, `disasm 0x1EE27 0x1FBA7` and `disasm 0x4E99 0x4FCD`; then the walk script, which decodes sound 0 of every type-1 chunk by the rules below, records which bytes it read, and compares the samples with the type-2 decode of the Patch #3 item of the same chunk id (`COMMNSND.SMP`, `SNDFX2.SMP`, `MUSIC1.ESS`, `MUSIC2.ESS`).
Its inputs are the 276 `.ALL` archives under `corpus/` (264 distinct by SHA-256; `BRIEFING.ALL` is truncated, is not read, and the 244 type-1 chunks match the earlier census without it) and `builds/unpatched/RES/COMMNSND.SMP` and `SNDFX2.SMP`.

**Result, the layout** (offsets from the byte after the type byte):

- `0x1E62D..0x1E694`: a `u16` sound count, then at offset 4 one `u32` per sound, the offset of its block list from the payload start; the index is a byte, and an index not below the count plays nothing.
  `0x4F2D..0x4F32` pushes 0 as the argument the other modes use as the length and mode 1 as the sound index. The word at offset 2 is not read.
- In every chunk read: one sound, the word at offset 2 is 0, offset 8 holds `0F` and is read by nothing, the code runs lie from offset 9 up to the block list, and the block list ends on the chunk's last byte.
- `0x1EF14..0x1F00F`: a block's first byte holds the op in bits 0-2, "last block" in bit 3 (tested before the next fetch) and the coding in bits 4-6; op 1 uses bits 4-7 as length bits.
- Op 0 and op 7 take 1 byte and do nothing (`0x1EF10`). Op 6 takes 2 and is skipped (`0x1EF42`).
- Op 1, 2 bytes `b0 b1`: `4096 - ((b0 >> 4) << 8 | b1)` samples of `0x80` (`0x1EF4E..0x1EF6D`, filled at `0x1F012`).
- Op 2, 4 bytes: one run at the offset `b1 | b2 << 8 | (b3 & 7) << 16` from the payload start (`0x1EF70..0x1EFB1`).
- Ops 3, 4 and 5, 5 bytes: the same offset, `N = 32 - (b3 >> 3)` runs, and `b4` with a quarter fraction in bits 0-1, `whole = 8 - bits` in bits 2-4 and `last` in bits 5-7 (`0x1EFB4..0x1EFF1`).
  Plays per step are `whole` plus the carry of the accumulated quarters.
  - Op 3 (`0x1F1E6`): `N` steps; the `p`-th play of a step is the run at `base + (p mod (last + 1)) * frame bytes`, and the next step's `base` is the end of the last run played.
  - Op 4 (`0x1F25D`): each of the `N` runs, one after the other, plays `plays` times.
  - Op 5 (`0x1F28D`): as op 4 with a silence after each play, from 2-byte descriptors read from the block stream after the block: gap = bits 5-11 samples, bits 0-4 a signed step in half samples added per play; one descriptor covers `16 - (bits 12-15)` plays.
- `0x1F416..0x1FBA3`: a run is a sequence of frames, least-significant bit first; code 0 ends it, and it ends after the byte holding the end code's last bit.

| Coding | Frame | Codes | Row |
|---|---|---|---|
| 0 | none (20-byte step in op 3) | bytes, each an unsigned sample; `00` ends | none |
| 3 | 8 bytes | 20 of 3 bits, from bit 4 | bits 0-3 |
| 4 | 10 bytes | 19 of 4 bits, from bit 4 | bits 0-3 |
| 5 | 13 bytes | 20 of 5 bits, the first at bit 3, the rest from bit 9 | `(bits 0-2) << 1 \| bit 8` |
| other | | an empty run | |

- Level of code `c` in row `r` for width `w`, with `top = 2^(w-1) - 1`: `floor(128 + (c - top - 1) * (127 / top)^(r / 15) + 0.5)`.
  It equals the three tables at `cs:0x1D07`, `0x1D87` and `0x1E87` with no mismatch.
  A level then goes through the voice's volume table, as any sample does; op 1's `0x80` is stored directly.

**Result, the walk** ([`walk.txt`](walk.txt)):

- All 244 corpus chunks (57 groups by id and bytes, in 76 archive files, 72 distinct) and all 40 unpatched `RES\` items reach the end block on the chunk's last byte, and every byte but offset 8 is read; 66 groups together.
- Every group decodes to exactly the sample count of the Patch #3 item of its id.
  On effect ids (`0xC3__`, `0xC5__`) the correlation is 0.9906-0.9988 and the largest difference 41 levels; on song ids (`0xC0__`, `0xC1__`) 0.9957-0.9992 and 19. No pair is byte-equal.
- Blocks over the 66 groups: 110 op 2 coding 3, 39 op 2 coding 4, 12 silences, 3 stretches (coding 3), 66 ends (op 7).
  No op 0, 4, 5 or 6 and no coding 0 or 5 run occurs.
- Song ids: 26 ids, 106 chunks in the 276 archives, 102 in the 264 distinct ones (the figure [`sound-effects.md`](../../../research/formats/audio/sound-effects.md#chunks-no-item-matches) counts).

**Verdict.** Adopted. The layout is `[Established]` from the code; ops 4-6 and codings 0 and 5 are read in the code only, as no chunk holds one.
The song-id chunks are the original release's `MUSIC1.ESS`/`MUSIC2.ESS` recordings, `[Supported Inference]`: same id, same length, nearly the same waveform, and the original `.ESS` files are not held.

**Lives in:** [`sound-chunk.md` § 3.3](../../../research/formats/audio/sound-chunk.md#33-type-1-companded-blocks), [`sound_chunk.ksy`](../../../research/formats/audio/sound_chunk.ksy).

## 2026-12-22: Patch #3 has no type-1 player

**Question.** Whether the patched build plays a type-1 chunk.

**Method.** `mise run re-tool -- disasm --image $STUNT_DATA_ROOT/builds/patch3/PLAYONE.EXE 0x506B 0x51BE`, and the walk script's `patch3` lines.
The film cues: `mise exec -- uv run python python/scripts/flm_events.py <film> --sounds` over `NewPLAY/Vault/TOD.FLM`, `NewPLAY/Vault/INTRO.FLM` and `FLMOnly/BIGMAN.FLM` under `corpus/siarchive/Films/`.

**Result.**

- The dispatch table (`DS:0x0C72`, Patch #3 image `0xD382`) holds `50F4 50F3 510A 5142 5199`; `0x50F3`, the type-1 entry, is a bare `ret`.
- The dispatch is reached by a jump with the `ES` saved by `push es` at `0x5087` still on the stack (it is popped at `0x51BB`), and `0x5087` precedes the chunk load at `0x50A1`.
  So the `ret` takes that saved segment value as its return offset, not an address the caller pushed, and not the chunk's segment.
- Types below 3 are dispatched only while `byte DS:0x0D00` is set (`0x50B7`), the digital sound devices' gate.
- The Patch #3 image holds the type-2 step table (at `0x205B8`) and none of the three level tables.
- Cues: `TOD.FLM` cues `0xC10C`, the one type-1 chunk of its `TOD.ALL`, at tick 201; `INTRO.FLM` cues `0xC10E`, the one of its `INTRO.ALL`, at tick 750; `BIGMAN.FLM` first cues `0xC31F`, type 1 in the unpatched `RES\`, at tick 6,473.

The observations these meet are recorded already: Patch #3 stalls `TOD.FLM` "near tick 200" and holds `INTRO.FLM`'s title card with their shipped archives (2026-11-01), and crashes the emulator on `BIGMAN.FLM` with the unpatched `MAKEONE`'s archive about 3 min into the run ([`patch3.md` § 3](../../../research/playone-exe/patch3.md#3-which-build-each-film-needs)).
Those runs predate the capture's sound stub ([ADR 0043](../../../docs/adr/0043-captures-play-with-the-archives-sound-samples-stubbed.md), 2026-11-09), so the chunks were in the played archives.

**Verdict.** The table entry and the stack use are `[Established]`.
That this is what stalls `TOD.FLM` is `[Supported Inference]`: the tick matches; no run was made with the chunk removed.
That it is what stalls `INTRO.FLM` or crashes `BIGMAN.FLM` is `[Hypothesis]`: `BIGMAN`'s unpatched archive was not checked for the item.

**Lives in:** [`sound.md` § 2](../../../research/playone-exe/sound.md#2-from-cue-to-start).

## 2026-12-22: type 4 is a list of speaker edge times

**Question.** What the type-4 (PC speaker) bytes encode (Q-SND-02).

**Method.** `mise run re-tool -- disasm 0x4E99 0x4FCD`, `disasm 0x5162 0x518C`, `disasm 0x51D2 0x527B`, `disasm 0x36F7 0x3712` and `disasm 0x5325 0x53A0`; the same handler in Patch #3 with `--image $STUNT_DATA_ROOT/builds/patch3/PLAYONE.EXE`, `disasm 0x551C 0x5597`; then the walk script's type-4 lines.

**Result.**

- A type-4 cue (`0x4FA8..0x4FC6`) stores the chunk's segment, offset 3 (the first data byte), the data length twice (remaining and reload) and the cue's flag byte at `cs:0x53A6..0x53AE`. The path makes no AIL call, so `DRIVER2.BIN` does not play it.
- The PC Speaker sound device's set-up (`0x5162..0x5189`) installs its own INT 8 handler at `0x5325`.
  Each interrupt, while bytes remain, reads one byte `b`: nonzero, it flips bit 1 of port `0x61` and loads PIT channel 0 with `16 * b`; zero, it loads 4,096 and does not flip.
- When the count reaches 0, flag bit `0x80` (`0x5387`) restarts from the first data byte; else the handler falls idle.
  Idle, it loads `cs:0x4E41` (`0x5D38` in the image, about 20 ms; `0x5276` overwrites it with what the AIL set-up returned), and it chains the old handler each time that many ticks have passed.
  The cue's volume bits are not used; there is one stored sound, which a new type-4 cue overwrites. A 1-byte stub stores a count of 0.
- The PIT is set to control word `0x36`, mode 3 (`0x3704`).
  In mode 3 a new count loads at the next half period, so a real interval is half the old count plus half the new.
  Bit 0 of port `0x61` (the timer 2 gate) is not set by this path; its state was not traced.
- Patch #3's handler at `0x551C..0x5595` is the same instructions with moved operands.
- At 1,193,182 Hz, `16 * b` spans 16 to 4,080 ticks (13.4 µs to 3.42 ms) and a zero byte's 4,096 ticks are 3.43 ms.
- `COMMNSND.ZCR` has 32 type-4 items, 28 of them 1-byte stubs. The four others, at 1,193,182 Hz ([`walk.txt`](walk.txt)):

| Item | Intervals | Zero | Total ticks | ms | `COMMNSND.SMP` item of the same id (Patch #3), at 14,085 Hz |
|---|---|---|---|---|---|
| `0xC319` | 1,838 | 71 | 1,835,440 | 1,538.3 | 30,922 samples, 2.20 s |
| `0xC31B` | 142 | 46 | 322,848 | 270.6 | 2,706 samples, 0.19 s |
| `0xC31C` | 122 | 5 | 98,656 | 82.7 | 1,331 samples, 0.09 s |
| `0xC31D` | 208 | 0 | 132,096 | 110.7 | 1,483 samples, 0.11 s |

- All 31 corpus type-4 chunks equal the `COMMNSND.ZCR` item of their id: `0xC319` ×5, `0xC31B` ×3, `0xC31C` ×1, `0xC31D` ×1 and 21 stubs, in the demo's `CTRY.ALL`, `INTRO.ALL` and `SCENE01.ALL` and the community `JURASSIC.ALL` and `TERROR.ALL`.

**Verdict.** The bytes are edge times of a 1-bit waveform, `[Established]` from the handler.
The half-period effect of mode 3 is `[Hypothesis]`, from the 8254's documented behaviour, not measured.
Ruled out: tone or note pairs (each byte is one interval of one channel); a PWM stream (no fixed period); and a zero-crossing list of the whole digital item of the same id (the durations differ).

**Lives in:** [`sound-chunk.md` § 3.4](../../../research/formats/audio/sound-chunk.md#34-type-4-pc-speaker-intervals), [`sound.md` § 5](../../../research/playone-exe/sound.md#5-pc-speaker).
