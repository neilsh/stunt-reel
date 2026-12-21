---
title: "The music driver: device choice, DRIVER files and a song's lifecycle"
date: 2026-12-21
issue: 2897
---

# The music driver: device choice, DRIVER files and a song's lifecycle

Static reading for #2897 of both `PLAYONE.EXE` builds (unpatched `corpus/stuntisl/PLAYONE.EXE`, Patch #3 `builds/patched/PLAYONE.EXE`), `MAKEONE.EXE` and `INSTALL.EXE` (`corpus/stuntisl/`, unpacked by `stunt_reel.unlzexe`), and the three `DRIVER*.BIN` files, byte-identical in both trees (MD5 `8d434bc8…`, `a261def7…`, `d649a80d…`).
Data from `mise run cloud-assets -- fetch corpus-stuntisl corpus-patched-retail corpus-stisldem corpus-community-films`.
Offsets are load-image offsets; `DS:` is unpatched `DGROUP` (image `0xD510 +`, patched `0xC710 +`); `0x20F6:n` is image `0x20F60 + n` (patched `0x1DC7:n`, image `0x1DC70 + n`); a `DRIVERn+x` offset is a byte offset into the driver file.
Main-segment code was read with `mise run re-tool -- disasm|xref|callers … --image <unpacked image>`; the AIL segment, the driver files and `MAKEONE.EXE` with `ndisasm -b16 -e <start> -o <start>` from each function's start.

## 2026-12-21: how the player picks its devices

- **`GAME.CFG`** is read by `0x0CCC..0x0CF1` into `DS:0x14CC` (`0x4790`: open, read up to `0x7FFF` bytes, close), then: byte 0 to `0x2263`, byte 1 to `0x2264` (the sound device); when that is 3 or less, two words to `0x2266` and `0x2268`; then one byte to `0x2265` (the music device).
  The shipped files: `01 01 20 02 07 00 01` (root and `sb16/`), `mt32/` ends `00`, `SS/` ends `05`, so the words are `0x0220` and `0x0007` and the last byte is the music device.
  Patched: the same reader at `0x0DEC`, into `0x1BE9`, `0x1BEA`, `0x1BEC`, `0x1BEE`, `0x1BEB`.
- **The device names.** `INSTALL.EXE`'s strings list a sound menu (`Roland MT-32/LAPC-1`, `Sound Blaster`, `AdLib`, `The Sound Source`, `Tandy 3-Voice`, `Tandy Sound (DAC)`, `PS/1 Audio Card`, `PC Speaker`, `No Sound`, image `0xF95F..0xF9D3`) and a music menu (`Roland MT-32/LAPC-1`, `AdLib/Sound Blaster`, `Tandy 3-Voice`, `PC Speaker`, `No Music`, `Use Sound Device`, `0xF9DC..0xFA26`).
  Read as indices 0 to 8 and 0 to 5, they agree with the three shipped files (sound 1, Sound Blaster; music 0 MT-32, 1 AdLib/Sound Blaster, 5 Use Sound Device, the last as `run.bat`'s "SoundSource" choice copies) and with [`patch3.md` § 1.1](../../../research/playone-exe/patch3.md#11-gamecfg)'s install defaults (Sound Blaster, Roland MT-32: `… 01 … 00`).
- **Start-up order** (`0x0E2A..0x0E33`): `0x4E78` with the music device, then `0x4E43` with the sound device.
- **The music device** (`0x4E78`: `jmp [0x0BF2 + 2 * device]`), table `DS:0x0BF2` = `0x518C, 0x5191, 0, 0x51A0, 0x51B7, 0x51A8`:

  | Device | Entry | What it does |
  |---|---|---|
  | 0 | `0x518C` | `DRIVER1.BIN` (`DS:0x0C22`), pattern `res\*.xmm` (`0x0C64`), then the loader `0x51D2` |
  | 1 | `0x5191` | `DRIVER3.BIN` (`0x0C3A`), `res\*.xma` (`0x0C5A`), the loader, then `0x527B` with `VDATA.BIN` (`0x0C46`) |
  | 2 | word 0 | No handler |
  | 3 | `0x51A0` | `DRIVER2.BIN` (`0x0C2E`), `res\*.xmp` (`0x0C50`), the loader |
  | 4 | `0x51B7` | No driver: hooks INT 8 with `0x53AF` at PIT divisor `0x5D38` (`0x36F7`: `int 21h` `25h`, then `out 43h, 36h` and the divisor to port `0x40`; 1,193,182 / 23,864 = 50.0 Hz) |
  | 5 | `0x51A8` | Sound device 7: as device 3; above 7: as device 4; else `0x4C0D` with `res\*.ess` (`0x0C6E`), then as device 4 |

- **The loader** `0x51D2`: sets `byte DS:0x0C8D = 0xFF`, calls `0x4C0D` with the pattern, then the AIL segment: `0x06DB` (no arguments); `0x078B` with the far pointer `0:0x43A5` (segment 0 relocated) and stores the result; `0x098E` with that result and the dword 50; `0x08AD` with it; `0x52EB` reads the driver file whole (`int 21h` `3Dh`, size from `4202h`, allocate size + 16) into `ES`; `0x0A1F` with `ES:0` returns the driver handle, kept at `DS:0x0C1C`; `0x0B45` with the handle returns a far pointer whose words `+0x0C`, `+0x0E`, `+0x10`, `+0x12` are passed to `0x0B6B` and then `0x0B71`, each as (handle, the four words); `0x0CB0` with the handle returns a byte count for `0x19B6` (which rounds bytes up to paragraphs and allocates), whose segment is kept at `DS:0x0C20`; `0x0A0B` returns a word kept at `cs:0x4E41`.
- **The timbre bank** (device 1 only, `0x527B`): `0x0CC2` (handle) returns a byte count, allocated; `0x0CC8` with (handle, that block `:0`, size); `0x47AA` reads `VDATA.BIN` whole to offset 2 of its block; from there (file byte 0) it walks 6-byte entries (patch byte, bank byte, then a file offset word at `+2`) until a patch byte with bit 7 set, and for an entry with bank 0, or bank `0x7F` with a patch `0x23..0x4B`, calls `0x0CD4` with (handle, bank, patch, far pointer `ES:(word + 2)`); then frees the file (`0x81A3`).
  So PLAYONE installs every bank-0 timbre and the rhythm bank's patches 35-75, and no other bank's.
- **`0x4C0D`** is `clc; ret`, patched `0x4DDF` too, so PLAYONE opens none of these patterns: a cue's chunk comes from the film's `.ALL`.
  `MAKEONE.EXE` has the same tables (sound `DS:0x0BB2`, music `DS:0x0BC4`, `jmp [bx+0x0BC4]` at `0x5151`; music entries `0x545F, 0x5464, 0, 0x5473, 0x548A, 0x547B`; `DGROUP` image `0xD7E0`; strings at `0xE3D4..0xE434`); its `0x49CB` is a find-first/find-next loop (`int 21h` `4Eh`/`4Fh`) that registers every file matching the pattern, so `MAKEONE` reads `.XMM`, `.XMA`, `.XMP` or `.ESS` by the music device, and `.XMI` under none.
  No `.xmi` string occurs in either `PLAYONE.EXE`, `MAKEONE.EXE`, `STUNT.EXE` or `INSTALL.EXE` (unpacked images, case-insensitive search).
- **The sound device** (`0x4E43`: `byte DS:0x0C8C = 0`, `call [0x0BE0 + 2 * device]`), table `DS:0x0BE0` = `0, 0x5125, 0, 0x512E, 0, 0x5135, 0x513A, 0x5162, 0x5161`: device 1 passes the port and IRQ words, 3 the port and 0, 5 `0xFFFF`, 6 `0x0200`, each to `0x513D`, which sets `0x0C8C = 0xFF` and starts the mixer (`0x1DEA:0x0291`, `0x059A` with `cs:0x4E41`, `0x0531`) and passes `res\*.smp` (`0x0C78`) to `0x4C0D`; 7 (`0x5162`) sets `0x0C8E = 0xFF`, passes `res\*.zcr` to `0x4C0D` and hooks INT 8 with `0x5325` at divisor `0x5D38`; 8 is `ret`; 0, 2 and 4 hold 0.
  Patched (`DS:0x0C54`): `0, 0x5327, 0, 0x5332, 0, 0x533B, 0x533C, 0x5359, 0x5358`, where `0x533B`, `0x533C` and `0x5358` are each `ret`: Patch #3 starts no mixer for the Tandy DAC or the PS/1 card.
- **The gates.** `mise run re-tool -- xref` finds, below image `0xD510`: `0x0C8C` written at `0x4E45` and `0x513D`, read at `0x4ED1`; `0x0C8D` written at `0x51D2`, read at `0x4EDD`; `0x0C8E` written at `0x5162`, read at `0x4EE7`; `0x0718` read at `0x4E99` and nowhere else.
  The three gate bytes are 0 in the load image.
- **`DS:0x0718`** lies in the 28 bytes that `0x0DB8..0x0DBE` loads from `GAME.VAR` into `DS:0x0710` (the same `0x4790`), its byte 8, `0xFF` in both trees' `GAME.VAR` (`60 3C FF FF FF FF FF FF FF FF 48 7C 00 …`).
  `0x45B9` writes the 28 bytes back (`int 21h` `3Ch`, `40h`), called from `0x03F3`.
  The other byte matches of the word `0x0718` in the image lie outside the main segment (image `0x167FC`, `0x16B28`, `0x22F5A`, `0x28E7C`).
  Patched: `0x0794`, loaded from `game.var` into `0x078C` at `0x0ECC`.

## 2026-12-21: a song's start, end, loop and stop

- **Entry** `0x4E99` (after the `0x0718` gate): slot mask `bl = ((arg1 >> 4) & 1) + 1`; `0x4FD5` with it stops whatever the slot plays (through the stop table `DS:0x0C08` by the slot's stored type, `0x0BDE`/`0x0BDF`), before the chunk is loaded or any type gate is tested.
  It then records the slot's chunk handle (`0x0BDA`/`0x0BDC`) and type, sets the slot's bit in `0x0C8F`, and jumps through `0x0BFE`.
- **Type 3** (`0x4F51`): `0x502D` first, which, when `DS:0x0C1E` is not `0xFFFF`, calls `0x20F6:0x0CF2` then `0x0CBC` with (handle, sequence) and sets it to `0xFFFF`; so any song playing stops, whichever slot started it.
  Then `DS:0x0C90 = arg1`, `0x0CB6` with (handle, far pointer `ES:3`, 0, far pointer `[0x0C20]:0`, far pointer `0:0`) returns the sequence handle into `0x0C1E`, `0x0CEC` with (handle, sequence) starts it, and `0x0D10` with (handle, sequence, volume, 0).
  The volume is `((arg1 & 0x0F) + 1) * 100 >> 4` (`inc ax; mov ah, 0x64; mul ah; shr ax, 4`).
- **The poll** `0x5057`, called once per main-loop pass (`0x5447`) and while `0x4E8B` waits: for each busy slot, `call [0x0C12 + 2 * type]`; type 3 is `0x50C8`: `0x0CFE` with (handle, sequence); when bit 0 of the result is set the slot stays busy; when it is clear and `0x0C90` is not negative the slot is freed (`0x4D45`, the handle cleared); when `0x0C90` has bit 7 (the cue's loop bit) set, `0x0CEC` restarts the sequence and `0x0D10` sets the volume again, and the slot stays busy.
- **Stopping all** (`0x4FCD` = `0x4FD5` with both slots): called by the per-frame call `0x49F9` while the film speed word `DS:0x489C` is 0 (`0x4A0A..0x4A11`), and before each store to `0x489C` in `0x4A53` (`0`, clock 0), `0x4A63` (`0xFD00`), `0x4A6D` (`0xFF00`), `0x4A77`/`0x4A90` (the one-tick step back and forward), `0x4AA2` (`0x100`, skipped when the speed already is `0x100`), `0x4AB4` (`0x300`), `0x4ABE` (`0`, clock `0xFFFF`), and in `0x4ACE` and `0x5736`.
  Cues start only at speed `0x100` ([`sound.md`](../../../research/playone-exe/sound.md) § 2), so a song stopped this way does not come back until a later cue.
- **The driver's end of a song.** `DRIVER3+0x2B63`, the meta-event handler: on type `0x2F` it calls `+0x26D2` and sets the sequence's state word `+0x1A` to 2, and when `+0x1C` is set calls `+0x331A`; nothing restarts the sequence.
  Function `0xAE` (`+0x347C`) returns `+0x1A`, function `0xAA` (`+0x335E`) first stops the sequence when `+0x1A` is 1; the service loop (below) steps only a sequence whose `+0x1A` is 1.
  `DRIVER1` has the same code (`+0x1B8F` compares `0x2F`, `+0x1BB1` stores 2 at `+0x1A`); `DRIVER2`'s state word is `+0x18` (`+0x11C2`, `+0x11E1`).
  The controller handler (`DRIVER3+0x28C7`) tests controllers `0x74` and `0x75` (`+0x2920`, `+0x2924`) among others; no song holds them ([`xmidi.md` § 3.3](../../../research/formats/audio/xmidi.md#33-what-the-songs-use)).
- **Volume.** Function `0xB1` (`DRIVER3+0x36CF`): (handle, sequence, percent, milliseconds) stores the percent as the target `+0x26`; with 0 ms it also stores it as the current `+0x24`; else it sets a step from the difference over `10 * ms`.
  A new sequence starts both at `0x64` (`+0x25A4`, `+0x25A9`).

## 2026-12-21: the DRIVER files and the AIL calls

- **The header**, read with a short Python loop over each file (word 0, then 4-byte entries to a word `0xFFFF`):

  | File | Bytes | Word 0 | Text from byte 2 | Entries | `0xFFFF` at | Function `0x64` returns |
  |---|---|---|---|---|---|---|
  | `DRIVER1.BIN` | 10,625 | `0x2D` | `Copyright (C) 1991,1992 Miles Design, Inc.` then `0x1A` | 38 | `0xC5` | `CS:0xC7` |
  | `DRIVER2.BIN` | 7,898 | `0x20` | `Copyright (C) 1991 John Miles` then `0x1A` | 38 | `0xB8` | `CS:0xBA` |
  | `DRIVER3.BIN` | 14,693 | `0x2D` | `Copyright (C) 1991,1992 Miles Design, Inc.` then `0x1A` | 38 | `0xC5` | `CS:0xC7` |

  The entries are (function, offset) word pairs; all three list the same 38 functions: `0x64`-`0x68`, `0x96`-`0x9F`, `0xAA`, `0xAB`, `0xAD`-`0xC2` but `0xB8`.
  Function `0x64` (`DRIVER1+0x0C96`, `DRIVER2+0x07DB`, `DRIVER3+0x21A6`) loads `DX:AX = CS:` that offset and stores `CS` at offset `+0x0A` of it.
- **The record** at that offset, words: `+0` `0xC8` in all three; `+2` 3; `+4` four bytes `MT\0\0`, `\0\0\0\0`, `AD\0\0`; `+8` a near offset of a list of zero-terminated names (its segment at `+0x0A`): `Roland MT-32 or compatible with Roland MPU MIDI Interface`, `Roland LAPC-1`; `IBM PC or compatible internal speaker`; `Ad Lib(R) Music Synthesizer Card`; `+0x0C..+0x12` `0x330, -1, -1, -1`, `-1` four times, `0x388, -1, -1, -1`; `+0x14` 120 in all three; `+0x16` 20, 0, 0.
- **The AIL segment's dispatch** (`0x20F6:0x03FA`): with `AX` = function and the handle at `[sp + 4]`, `0x03C2` loads the handle's table pointer from `cs:0x12C + 4 * handle` (handles below 16) and scans 4-byte entries for `AX` until a word `0xFFFF`; found, it far-jumps to the driver's offset.
  `0x0A1F` stores `ES:DI + [ES:DI]` (word 0) as that pointer after checking `Co` and `py` at `+2` and `+4` (a `DIGPAK` signature at `+3` takes another path), then calls `0x0B45`, which is function `0x64`, and refuses a record whose word `+0` exceeds `cs:0x3C0` (`0xD3`).
- **The stubs** `0x20F6:0x0CB0..0x0D70` are `mov ax, n; jmp 0x03FA` every 6 bytes; `0x0B6B` is function `0x65` the same way.
  The ones PLAYONE calls, from the far calls to segment `0x20F6` below image `0x8240` (patched: segment `0x1DC7` below `0x7540`, each stub 2 bytes later, the same numbers): `0x0CB0` → `0x96`, `0x0CB6` → `0x97`, `0x0CBC` → `0x98`, `0x0CC2` → `0x99`, `0x0CC8` → `0x9A`, `0x0CD4` → `0x9C`, `0x0CEC` → `0xAA` (twice), `0x0CF2` → `0xAB`, `0x0CFE` → `0xAE`, `0x0D10` → `0xB1` (twice); and the library routines `0x06DB`, `0x078B`, `0x08AD`, `0x098E`, `0x0A0B`, `0x0A1F`, `0x0B45`, `0x0B71`.
- **The library routines**: `0x078B` takes a free entry of 16 (`cs:0x72 + 2n`) for the far pointer it is given and returns its number; `0x098E` divides `0x000F4240` (1,000,000) by its dword argument and passes the quotient to `0x0939` with the entry; `0x08AD` sets the entry's state to 2 when it is 1; `0x0A0B` returns `cs:0x12A`; `0x0B71` reads the record's word `+0x14` and, unless it is `-1`, looks up the driver's function `0x67` (`0x03C2`, not called), gives its address to `0x078B`, the rate to `0x098E` and the entry to `0x08AD`, after calling function `0x66` with (handle, the four words).
  So PLAYONE's own `0x43A5` runs at 50 Hz and each driver's function `0x67` at 120 Hz.
- **One interval per call.** `DRIVER3`'s function `0x67` (`+0x2CFC`): for each sequence whose state is 1, `+0x30 += +0x32`, and while `+0x30` reaches `0x64` it subtracts `0x64` and steps one interval: the held notes' counts fall by 1 (`+0x188`), and `dec word [si+0x1E]`; at 0 it reads events (`+0x2E57`), where a byte below `0x80` sets `+0x1E` to that byte.
  `+0x32` starts at `0x64` (`+0x25AE`), so at a relative tempo of 100 each 120 Hz call is one interval.
  `DRIVER1` (`+0x1D52..+0x1D8F`, its `+0x32 = 0x64` at `+0x1593`) and `DRIVER2` (`+0x1338..+0x1375`, its fields 2 bytes lower, `+0x30 = 0x64` at `+0x0BE1`) run the same loop.
  PLAYONE calls no driver function besides those listed above.

## 2026-12-21: the music cues in the corpus films

Every `*.FLM` under the data root after the four fetches above (445 files, 407 distinct by SHA-256), walked with `flm_walk.py`'s grammar in a throwaway script that records each `0x9C`'s `arg1` and chunk id; a music cue is one whose chunk id's high byte is `0xC0` or `0xC1`.

- 1,198 music cues in 229 films.
- `arg1` values: `0x0C` 552, `0x1C` 358, `0x8C` 91, `0x9C` 56, `0x08` 48, `0x14` 22, `0x88` 15, `0x18` 14, `0x04` 11, `0x98` 11, `0x94` 10, `0x00` 5, `0x10` 2, `0x90` 2, `0x84` 1.
- So bits `0x03` are clear in every music cue: their low nibbles are 0 (9 cues), 4 (44), 8 (88) and 12 (1,057), driver volumes 6, 31, 56 and 81 percent.
- Bit `0x80` (loop) is set in 186 of the 1,198, bit `0x10` (slot 1) in 475.

## 2026-12-21: the patched build

The same paths, found by byte-pattern search and checked by diffing `ndisasm` listings of the music start, poll and timbre blocks against the unpatched ones (only operands differ there): the gate `0x4E99` → `0x506B` (`0x0794`), the type gates `0x4ED1`/`0x4EDD`/`0x4EE7` → `0x50B7`/`0x50C3`/`0x50CD` (`0x0D00`, `0x0D01`, `0x0D02`), the song start `0x4F51` → `0x5142`, stop `0x502D` → `0x5224`, poll `0x50C8` → `0x52CA` (loop byte `0x0D04`), the loader `0x51D2` → `0x53C9`, the timbre loader `0x527B` → `0x5472`, the pattern routine `0x4C0D` → `0x4DDF`, the device set-ups `0x4E43`/`0x4E78` → `0x5015`/`0x504A` (their `call [bx+0x0C54]`, `jmp [bx+0x0C66]` at `0x501F`, `0x5050`); the AIL dispatcher `0x20F6:0x03FA` → `0x1DC7:0x03FC` (the patched stub at `0x0CB2` jumps there; the last stub is `0x0D72`); `DS:0x0C1C`, `0x0C1E`, `0x0C20` → `0x0C90`, `0x0C92`, `0x0C94`; the music table `0x0BF2` → `0x0C66` (`0x5383, 0x5388, 0, 0x5397, 0x53AE, 0x539F`).
Music behaves the same in both builds; the differences elsewhere are in the next entry and the Tandy DAC and PS/1 entries above.

## 2026-12-21: review corrections

A fresh reviewer re-read the claims against the images; these were checked again here (`ndisasm` from the named starts):

- **The speed word the cue start tests.** `0x0EE9`'s one caller is `0x4A35` (`mise run re-tool -- callers 0x0EE9`), after `mov bx, 0x4888` at `0x4A2F`; `0x0EE9` saves and restores `bx` around `0x0F4A`, so `[bx + 0x14]` at `0x0F06`/`0x0F21` is `DS:0x489C`, the film speed the transport routines store, not `0x475E`.
- **Speed stores without a stop.** `0x3F36` and `0x49E4` store `0x100` and `0x43F6` (the 50 Hz handler, reverse at clock 0) stores 0, none after `0x4FCD`.
- **Patch #3's per-frame call** `0x4B42` (the counterpart of `0x49F9`) runs `0x64DE`, tests the film at `[0x420E + 2]` and calls `0x3B85`, with no test of the speed word and no call of its stop-all `0x51BE`, whose callers are the transport routines `0x4B9C..0x4C17`, `0x5054` and `0x5930`.
- **Patch #3's sound entry** `0x506B`: after the gate it calls `0x1CD5:0x0B67` with `AX = 0x100`, `BX = 0` (`0x5073..0x5086`) before the slot stop; its Sound Source entry `0x5332` loads the port and IRQ like the Sound Blaster's.
- **The quartered gains.** `0x4E51..0x4E75`: when `0x2264` and `0x2265` are both 1, every byte `b` of the 1,024 bytes at `0x1DEA:0x2087` becomes `((b - 0x80) >> 2, arithmetic, rounded by the carry) + 0x80`; patched `0x5023..0x5047`.
- **A released handle polled.** After `0x502D` sets `0x0C1E` to `0xFFFF`, a slot still marked as type 3 polls function `0xAE` with `0xFFFF`, for which `DRIVER3+0x3487` returns `0xFFFF` without reading a sequence; bit 0 is set, so the slot stays busy.
- **The AIL timer.** `0x20F6:0x0646` programs the PIT for the shortest registered period and `0x0939` stores each timer's own period (`1,000,000 / rate` µs from `0x098E`).
  The interrupt routine `0x0412`, stored in vector 8 at `0x055B..0x056B`, skips a tick while one runs (`cs:0x0A`); for each of the 16 timers in state 2 it adds the PIT period `cs:0x11C` to the accumulator `cs:0x94 + 4n`, and when that reaches the period `cs:0xD8 + 4n` subtracts it and far-calls `cs:0x0C + 4n` (`0x043F..0x04B0`).
- **The five-entry type table.** `DS:0x0BFE` holds `0x4F0D, 0x4F2D, 0x4F1D, 0x4F51, 0x4FA8`; the next word is the stop table `0x0C08`, and `0x4E99` does not bound the type.
