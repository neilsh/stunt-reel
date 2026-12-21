---
summary: "`DRIVER1.BIN` (MT-32), `DRIVER2.BIN` (PC speaker), `DRIVER3.BIN` (AdLib): Miles AIL music drivers; the function table, the description record (120 Hz service), the functions the player calls."
sidebar_label: "Music driver files"
---
# Specification: Music Driver Files (`DRIVER*.BIN`)

## 1. Overview & File Identification

The three `DRIVER*.BIN` files are Miles Design AIL music drivers: code that plays the XMIDI songs ([`xmidi.md`](xmidi.md)) on one kind of card.
`PLAYONE.EXE` loads one of them by the music device of `GAME.CFG`, and the AIL routines linked into the player call it ([`sound.md` § 4](../../playone-exe/sound.md#4-music)).

| File | Bytes | Card (its own name list) | Music device |
|---|---|---|---|
| `DRIVER1.BIN` | 10,625 | `Roland MT-32 or compatible with Roland MPU MIDI Interface`, `Roland LAPC-1` | 0 |
| `DRIVER2.BIN` | 7,898 | `IBM PC or compatible internal speaker` | 3, and 5 under the PC Speaker sound device |
| `DRIVER3.BIN` | 14,693 | `Ad Lib(R) Music Synthesizer Card` | 1 |

- **Magic bytes:** none fixed; bytes 2-10 are `Copyright` in all three, of which the AIL routines check `Copy` before registering a driver.
- **Byte order:** little-endian words.
- **Where it ships:** the game root beside `PLAYONE.EXE`; the full game `corpus/stuntisl/`, the demo `corpus/stisldem/` and the patched retail tree hold byte-identical copies.
  The files are code: no driver byte is committed ([`[I7]`](../../../docs/SPEC.md#i7-asset-isolation--small-pure-rust-core-dependencies)).

`[Established]` for this note, read statically in both builds' `PLAYONE.EXE` and in the three files.
_Source: [the DRIVER files and the AIL calls](../../../work/2026-12/2897_music-driver/journal.md#2026-12-21-the-driver-files-and-the-ail-calls)._

**Code:** none in this repository reads these files; the layout is given here, not in a `.ksy`.

---

## 2. Header & Memory Layout

The file is loaded whole at offset 0 of a segment and runs there.

| Offset | Type | Field |
|---|---|---|
| `0x00` | `u16` | Offset of the function table from the file's start: `0x2D` in `DRIVER1` and `DRIVER3`, `0x20` in `DRIVER2` |
| `0x02` | text | A copyright line ended by `0x1A` (`Copyright (C) 1991,1992 Miles Design, Inc.`, `Copyright (C) 1991 John Miles`), filling the bytes up to the table |
| table | `u16` pairs | (function number, code offset), 38 pairs in each file, ended by a function word `0xFFFF` |
| table end + 2 | record | The description record (below), right after `0xFFFF` in all three (`0xC7`, `0xBA`, `0xC7`) |

The record is found through function `0x64`, which returns `CS:` its offset; its layout:

| Offset | Type | Field | `DRIVER1` | `DRIVER2` | `DRIVER3` |
|---|---|---|---|---|---|
| `+0x00` | `u16` | Version word; registering refuses one above the AIL routines' `cs:0x3C0` (`0xD3`) | `0xC8` | `0xC8` | `0xC8` |
| `+0x02` | `u16` | Driver type | 3 | 3 | 3 |
| `+0x04` | 4 bytes | Data-file suffix | `MT` | (empty) | `AD` |
| `+0x08` | `u16`, `u16` | Far pointer to the zero-terminated card names; function `0x64` fills in the segment | | | |
| `+0x0C` | `i16` × 4 | Default port, IRQ, DMA, DRQ, passed to functions `0x65` and `0x66` | `0x330`, -1, -1, -1 | -1 × 4 | `0x388`, -1, -1, -1 |
| `+0x14` | `i16` | Service rate in Hz; `-1` would ask for no timer | 120 | 120 | 120 |
| `+0x16` | `u16` | Display size | 20 | 0 | 0 |

The field names of `+0x02`, `+0x04`, `+0x08` and `+0x16` follow the Miles AIL convention, `[Supported Inference]`: the AIL routines read `+0x00` and `+0x14`, the player `+0x0C..+0x12`, and function `0x64` writes `+0x0A`.

---

## 3. Data Structures & Opcode Table

### 3.1 The Functions

All three files list the same 38 function numbers: `0x64`-`0x68`, `0x96`-`0x9F`, `0xAA`, `0xAB`, `0xAD`-`0xC2` but `0xB8`.
A call passes the function number in `AX` and the driver handle first on the stack; the AIL dispatcher finds the number in the handle's table and far-jumps to its offset.
The ones `PLAYONE.EXE` reaches, with the use read from its calls and, where marked, from the driver code:

| Function | Arguments after the handle | Use |
|---|---|---|
| `0x64` | none | Returns the description record |
| `0x65`, `0x66` | port, IRQ, DMA, DRQ | Detect, then initialise the card |
| `0x67` | none | Service: run by the timer at the record's rate; steps each playing song (§ 3.2, read in all three) |
| `0x96` | none | Size of a song's state table, in bytes |
| `0x97` | far pointer to the song's XMIDI, sequence number 0, far pointer to the state table, a null far pointer | Registers a song; returns its sequence handle |
| `0x98` | sequence | Releases the handle |
| `0x99`, `0x9A` | none; a far pointer and size | Size of the timbre cache in bytes, then where it is (the player calls them for `DRIVER3` only) |
| `0x9C` | bank, patch, far pointer | Installs a timbre (`DRIVER3` only, from `VDATA.BIN`) |
| `0xAA` | sequence | Starts the song from its beginning, stopping it first if it plays (read in `DRIVER3`) |
| `0xAB` | sequence | Stops the song |
| `0xAE` | sequence | The song's state: 1 while it plays, 2 once its end event has passed (read in `DRIVER3`) |
| `0xB1` | sequence, percent, milliseconds | Relative volume, reached over that many milliseconds; 0 sets it at once (read in `DRIVER3`) |

The roles of `0x65`, `0x66`, `0x96`, `0x98`, `0x99`, `0x9A`, `0x9C` and `0xAB` are `[Supported Inference]`, from the arguments the player passes and what it does with the results; `0x64`, `0x67`, `0xAA`, `0xAE` and `0xB1` are read in the driver code.

### 3.2 Stepping a Song

On each service call a playing song adds its relative tempo (100 at the start, never changed by the player) to an accumulator, and for each 100 in it advances one XMIDI interval: its held notes' remaining lengths fall by one and its interval count falls by one, the next events being read when that count reaches 0.
So at 120 calls a second an interval is 1/120 s.
At the end event (`0x2F`) the driver silences the song and sets its state to 2; it never restarts it.

---

## 4. Open Questions & Analysis Backlog

| ID | Topic | Current evidence | Tier | Handling |
| :--- | :--- | :--- | :---: | :--- |
| **Q-DRV-01** | The functions the player never calls (`0x68`, `0x9B`, `0x9D`-`0x9F`, `0xAD`, `0xAF`, `0xB0`, `0xB2`-`0xC2`) | Not read; the Miles AIL convention gives them tempo, controller and timbre-query roles. | `[Hypothesis]` | None needed to play films. |
| **Q-DRV-02** | How `DRIVER3` voices a note from an installed timbre | The timbre bank is `VDATA.BIN` ([#2894](https://github.com/neilsh/stunt-reel/issues/2894)); the voice allocation was not read. | `[Unknown]` | A synthesiser's own OPL2 voicing. |
| **Q-DRV-03** | How the relative volume scales a note | Function `0xB1` stores the percent; where the service loop applies it was not traced. | `[Unknown]` | Scale note velocity or channel volume by the percent. |

---

## 5. Attribution & Provenance

- **Miles Design (John Miles)**: authors of the drivers and the Audio Interface Library linked into `PLAYONE.EXE`, as the files' copyright lines say; the layout here was read from the game's own files.
- **Adrian Stephens**: engine author of `PLAYONE.EXE`, whose start-up code picks and loads the driver.
- The community's note on playing films under another sound setting is `corpus/siarchive/Films/Playing_Films.txt` ([`linking.md` § 5](../../makeone-exe/linking.md#5-the-sound-setting)).

## Ruled out

- **A driver for `.XMI`:** no music device's entry names `.xmi`, and the one device without an entry is Tandy 3-Voice ([how the player picks its devices](../../../work/2026-12/2897_music-driver/journal.md#2026-12-21-how-the-player-picks-its-devices)).
