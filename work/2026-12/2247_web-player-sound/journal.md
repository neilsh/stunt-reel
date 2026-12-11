---
title: "Web player sound: how PLAYONE.EXE plays a film's samples"
date: 2026-12-11
issue: 2247
---

# Web player sound: how PLAYONE.EXE plays a film's samples

Static reading of the unpatched `PLAYONE.EXE` (`corpus/stuntisl/PLAYONE.EXE`, unpacked by `stunt_reel.unlzexe`) with `mise run re-tool -- disasm`, for #2247.
Offsets are load-image offsets; the mixer segment is paragraph `0x1DEA`, so its `cs:` offset `n` is image `0x1DEA0 + n`.

## 2026-12-11: the 0x9C handler, the cue's start and the mixer

Commands: `mise run re-tool -- disasm 0x0 0x1DE00` and `mise run re-tool -- disasm 0x1DEA0 0x20F60`; the patched build's mixer with `--image builds/patched/PLAYONE.EXE` over `0x1CD50 0x1DC70`.

- **The film step's opcode switch** (`0x3D05..0x3D26`): `0x90..0x9F` subtract `0x98`; `0x9C` jumps to `0x3DAC`.
- **The handler** `0x3DAC..0x3DC7`: skipped when `byte [0x2274]` is `0xFF` (it then steps over the 3 operand bytes); otherwise reads `arg1`, picks `di = (arg1 & 0x10) >> 3` (0 or 2), stores `arg1` zero-extended at `[bx + di + 0x2A]` and the 16-bit `arg2` at `[bx + di + 0x26]`.
  So bit `0x10` picks one of two cue slots, one per mixer channel; a later cue on the same slot in the same frame overwrites the earlier one.
- **The per-frame start** `0x0EFD..0x0F30` (with `bx = 0x474A`): for each slot it swaps the id out (zeroing it), and when the id is nonzero, the film speed word `[bx + 0x14]` (`DS:0x475E`) is `0x100` and the high byte of the stored `arg1` word is clear (always so from `0x3DAC`), calls `0x4E99` with `AX` = id, `DX` = `arg1`.
  A sound therefore starts only while the film plays forward at normal speed.
- **`0x4E99`**: returns at once unless `byte [0x718]` is set; channel `bl = ((arg1 >> 4) & 1) + 1`; loads the chunk (`0x4C41`) into `ES`, whose byte `es:2` is the chunk's first byte (its type: the payload passed on starts at `es:3`, and `0x4D7D` returns the chunk's length, of which `len - 1` is passed as the data length).
  Types below 3 need `byte [0xC8C]`, type 3 `[0xC8D]`, type 4 or above `[0xC8E]` (flags whose writers were not traced), then `jmp [0xBFE + 2 * type]`.
  The table at `DS:0xBFE` (image `0xE10E`) holds `0x4F0D, 0x4F2D, 0x4F1D, 0x4F51, 0x4FA8, 0x5027` for types 0 to 5.
- **Types 0, 1 and 2** call the mixer's `0x1DEA:0x06B0` (image `0x1E550`) with arguments, first to last: flags `((arg1 & 0x90) >> 4) + 1`, volume `(arg1 & 0x0F) >> 2`, mode, length, offset 3, segment.
  Type 0 passes mode 0 and the length `len - 1`; type 2 mode 5 and `len - 1`; type 1 mode 1 and 0.
  Type 3 goes to the music driver at segment `0x20F6` (its volume from `arg1 & 0x0F`); type 4 stores the chunk at `cs:0x53A6..0x53AE` for the PC-speaker path.
- **The mixer entry** `0x1E550`: flag bit 1 picks channel 0 (block `bp = 0x0C`), bit 2 channel 1 (`bp = 0x9A`); flag bit 8 (from `arg1` bit `0x80`) sets the channel's `[bp + 0x38]`, which the end-of-sample path `0x1F390` tests to restart the sample from its start `[bp + 0x27]`: the loop flag.
  The volume picks one of four 256-byte tables at `cs:0x2087 + 256 * (3 - volume)`, which map an unsigned sample to its scaled value.
  Starting a cue writes the channel block directly, so it replaces whatever that channel was playing, a looping sample included.
- **Volume tables** (image `0x1FF27`), read as `(t[255] - t[0]) / 255` and centred on 127 or 128: gains 1.0, 0.6, 0.361 and 0.220 for volume 3, 2, 1 and 0.
- **Mode 0** (state `0x11A6`, `0x1F046`) plays the bytes as unsigned 8-bit PCM, one in per sample out (the step word `[bp + 0x3D]` is set to `0x100` for every cue at `0x1E621`); mode 5's decoder stores one output byte per code (`stosb` at `0x1F154`, `0x1F16A`), with no step.
- **Mode 5** (state `0x1283`, decoder `0x1F123..0x1F1D9`) is a 4-bit delta code: the sample starts at `0x80` (`[bp + 0x41]`) in row 0 of a 16 x 16 signed step table at `cs:0x16A` (image `0x1E00A`); each nonzero nibble, high first, adds its row's step (`add al, dl`, wrapping at 8 bits, no clamp).
  A zero high nibble sets the row to the byte's low nibble; with the low nibble zero too, the next byte is read: a nonzero high nibble there returns to row 0 and the byte is decoded normally, a zero one ends the sample.
  A zero low nibble after a code reads the next byte: zero ends the sample, else its high nibble sets the row and its low nibble is the next code.
  Row 0 steps by -7..7, row 15 by -128..127; entry 8 of every row is 0.
- **Mode 1** (type 1) indexes a table at the payload's start (`cmp bx, [si]`, then a 32-bit offset at `[si + 4 * (index + 1)]`) and then walks blocks whose low three type bits select data, repeat and end (`0x1EF1E..0x1EFF1`); it was not followed further.
- **The output rate**: the Sound Blaster set-up at `0x1E1D9` writes DSP command `0x40` (time constant) with `0xB8`, then `0xD1` (speaker on): `1_000_000 / (256 - 0xB8)` = 13,889 Hz.
  The patched build writes `0x40, 0xB9` (`0x1CEE8`): 14,085 Hz.
- **No pan**: the two channels are mixed into one 8-bit mono DMA output (DSP command `0x14`, `0x1ED3B`); bit `0x10` picks a voice, not a side.
  The blocks at `bp = 0x53` and `0xE1` are each channel's queued next sample, copied over the live block at its end (`0x1F358`, `0x1F37F`) when flag bit 4 asked for one; a film cue never sets that bit.

## 2026-12-11: the sound chunks of the corpus archives

Command: a throwaway script over the 276 `.ALL` files under the data root's `corpus/` (`find corpus -iname '*.ALL'`; the 271 community film archives of `corpus-community-films-all`, the demo's three and the full game's `HIGHWAYD.ALL`), splitting each by `all_chunks`' layout and counting the first byte of every `0xC000..0xCFFF` chunk; and the same over the patched build's `RES/*.SMP`, `COMMNSND.ZCR` and `MUSIC*.ESS` items by `stunt_reel.res_archive.res_items`.

- Chunk types: 7,579 of type 2, 244 of type 1, 192 of type 0, 180 of type 3 (`03 'FORM'`, music), 31 of type 4, 3 empty, and one each starting `0x20` and `0xDB` (both in `FLASH.ALL`, community sounds).
- The script was not committed; the counts can be redone from this description.
  Every one of the 7,579 type-2 chunks decodes by the mode-5 rules above to an end marker in its last two bytes (3,973 by `00` then a zero high nibble, 3,497 by a zero low nibble then `00`) or runs exactly to the chunk's end (109).
- `COMMNSND.SMP` items are types 0 and 2 (6 and 26, after the item-0 name list); `COMMNSND.ZCR` items are all 1-byte `04` stubs (32); `SNDFX1.SMP` and `SNDFX2.SMP` are types 0 and 2; `MUSIC1.ESS` and `MUSIC2.ESS` items are type 2.
- The demo's `CTRY.ALL`, `INTRO.ALL` and `SCENE01.ALL` hold only type-4 sound chunks (1-byte stubs, and `0xC319`, `0xC31B`, `0xC31C` as longer type-4 data) besides their type-3 music: they have no sample the digital mixer plays, so the kit films play silent through it.
