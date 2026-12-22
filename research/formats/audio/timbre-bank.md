---
summary: "`VDATA.BIN`: the AdLib timbre library, a directory of (patch, bank, offset) entries over 14-byte two-operator OPL2 timbres; which of them the player installs."
sidebar_label: "VDATA.BIN timbre bank"
---
# Specification: `VDATA.BIN` AdLib Timbre Bank

## 1. Overview & File Identification

`VDATA.BIN` holds the instruments the AdLib music driver plays ([`music-driver.md` § 3.3](music-driver.md#33-voicing-a-note-driver3)).
Its layout is that of a Miles AIL global timbre library (`.AD`), a name from the AIL convention, `[Supported Inference]`.

- **File name:** `VDATA.BIN`, in the game root beside `PLAYONE.EXE`; 6,462 bytes.
- **Magic bytes:** none.
- **Byte order:** little-endian.
- **Where it ships:** the unpatched, Patch #3 and patched builds, the full game and the demo hold the same bytes.
  The file is game data: none of it is committed ([`[I7]`](../../../docs/SPEC.md#i7-asset-isolation--small-pure-rust-core-dependencies)).

_Source: [the timbre bank VDATA.BIN](../../../work/2026-12/2919_music-synth/journal.md#2026-12-21-the-timbre-bank-vdatabin)._

**Code:** [`gtl.rs`](../../../crates/stunt-core/src/gtl.rs) reads it (`TimbreBank::parse`), refusing a record that is not 14 bytes; [`gtl_spec.rs`](../../../crates/stunt-core/tests/it/gtl_spec.rs) builds synthetic banks.

---

## 2. Header & Memory Layout

The byte layout is [`vdata.bin.ksy`](vdata.bin.ksy): a directory of 6-byte entries (patch, bank, `u32` file offset), ended by the two bytes `FF FF`, then the timbre records.
`PLAYONE` itself stops at the first patch byte with bit 7 set and takes the low word of each offset; no entry of this file has a patch above 127.

The shipped file has 323 entries, and 323 records of 14 bytes that fill it from byte 1,940 to its end.
`[Established]`, the file walked whole and the loader read.

_Source: [the timbre bank VDATA.BIN](../../../work/2026-12/2919_music-synth/journal.md#2026-12-21-the-timbre-bank-vdatabin), [how the player picks its devices](../../../work/2026-12/2897_music-driver/journal.md#2026-12-21-how-the-player-picks-its-devices)._

---

## 3. Data Structures & Opcode Table

### 3.1 A Timbre

| Byte | Field | OPL2 register it feeds |
|---|---|---|
| `+0` | `u16` record length, `0x000E` | none |
| `+2` | Note: the rhythm bank's fixed note; on a melodic channel, a signed transpose | none |
| `+3` | Modulator flags and frequency multiple | `0x20` |
| `+4` | Modulator key-scale level and attenuation | `0x40` |
| `+5` | Modulator attack and decay | `0x60` |
| `+6` | Modulator sustain and release | `0x80` |
| `+7` | Modulator waveform | `0xE0` |
| `+8` | Feedback and connection | `0xC0` |
| `+9`..`+13` | The carrier's five bytes, in the modulator's order | `0x20`, `0x40`, `0x60`, `0x80`, `0xE0` |

The driver rewrites some values before they reach the chip: modulation sets vibrato in `0x20`, and volume and velocity set the attenuation in `0x40` ([`music-driver.md` § 3.3](music-driver.md#33-voicing-a-note-driver3)).
`[Established]`, read in `DRIVER3` and matched write for write.

_Source: [how DRIVER3 voices a note](../../../work/2026-12/2919_music-synth/journal.md#2026-12-21-how-driver3-voices-a-note), [our register writes against DRIVER3's](../../../work/2026-12/2919_music-synth/journal.md#2026-12-21-our-register-writes-against-driver3s)._

### 3.2 The Banks

| Bank | Entries | Patches | Byte `+2` | Installed by `PLAYONE` |
|---|---|---|---|---|
| 0 | 128 | 0-127 | 0 | All |
| 127 | 128 | 0-127 but 100; patch 0 twice, the records identical | 35-75 | Patches 35-75 |
| 69 | 20 | 1-21 but 20 | 0 | None |
| 100 | 47 | 0-46 | 0 | None |

A melodic program picks its timbre by patch in the channel's bank (0 unless the song says otherwise), and a drum key picks patch = key in bank 127.
`[Established]` for the counts, and for the installing ([`sound.md` § 4.1](../../playone-exe/sound.md#41-loading-the-driver)).

_Source: [the timbre bank VDATA.BIN](../../../work/2026-12/2919_music-synth/journal.md#2026-12-21-the-timbre-bank-vdatabin)._

---

## 4. Open Questions & Analysis Backlog

| ID | Topic | Current evidence | Tier | Handling |
| :--- | :--- | :--- | :---: | :--- |
| **Q-GTL-01** | What banks 69 and 100 are for | `PLAYONE` installs neither, so no song of the game can reach them through its player. | `[Unknown]` | None needed to play films. |

---

## 5. Attribution & Provenance

- **Miles Design (John Miles)**: authors of the drivers and of the timbre library format; the layout here was read from the game's own file and its driver.
- **Adrian Stephens**: engine author of `PLAYONE.EXE`, which loads the file.
- No community note on the file turned up: a case-insensitive `grep` for `vdata` under `corpus/siarchive/`, which does not look inside archives, matches only an unrelated variable name.
  _Source: [the timbre bank VDATA.BIN](../../../work/2026-12/2919_music-synth/journal.md#2026-12-21-the-timbre-bank-vdatabin)._

## Ruled out

- None yet.
