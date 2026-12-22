---
title: "The music synth: DRIVER3's voicing, VDATA.BIN and a register-write comparison"
date: 2026-12-21
issue: 2919
---

# The music synth: DRIVER3's voicing, VDATA.BIN and a register-write comparison

For #2919: what `crates/stunt-audio` reproduces of the AdLib driver, and how that was checked.
Inputs: `builds/patched` (`mise run cloud-assets -- fetch corpus-patched-retail`); `DRIVER3.BIN` MD5 `d649a80d…`, `VDATA.BIN` MD5 `cdf5f431…`.
Offsets are byte offsets into `DRIVER3.BIN`, which runs at offset 0 of its segment.
The disassembly is a recursive descent from the function table's entries with `capstone` (16-bit).

## 2026-12-21: the timbre bank VDATA.BIN

- **Question:** what `VDATA.BIN` holds, and whether the builds share it.
- **Method:** walked its 6-byte entries (patch byte, bank byte, `u32` file offset) to the `FF FF` terminator with a short Python script, and hashed the copies.
- **Result:** 6,462 bytes; 323 entries, the terminator ending at byte 1,940; 323 records of 14 bytes (each starting with its size, `0x000E`), contiguous from byte 1,940 to the end.
  Banks: 0 has 128 entries (patches 0-127), 127 has 128 (patches 0-127 but 100, patch 0 listed twice with identical records), 69 has 20 (patches 1-21 but 20), 100 has 47 (patches 0-46).
  Byte `+2` of a record is 0 in banks 0, 69 and 100, and 35-75 in bank 127.
  The `VDATA.BIN` of `builds/unpatched`, `builds/patch3`, `builds/patched`, `corpus/stuntisl` and `corpus/stisldem` have the same MD5.
  `grep -rli vdata corpus/siarchive` matches one file, `Developer/FreeFlight/src/sifilm.h`, on the variable `prevdata`.
- **Verdict:** a Miles timbre library; `PLAYONE.EXE` installs bank 0 and patches 35-75 of bank 127 ([the device's start-up](../2897_music-driver/journal.md#2026-12-21-how-the-player-picks-its-devices)).
- **Lives in:** [`timbre-bank.md`](../../../research/formats/audio/timbre-bank.md), [`vdata.bin.ksy`](../../../research/formats/audio/vdata.bin.ksy).

## 2026-12-21: how DRIVER3 voices a note

- **Question:** which registers a note writes, from which timbre bytes, on which voice (`Q-DRV-02`), and how the relative volume scales it (`Q-DRV-03`).
- **Method:** read the routines below; every behaviour was then reproduced in `crates/stunt-audio` and compared by the next entry.
- **Result:**
  - **Card start-up** (function `0x66`, `0x2FB6`): writes registers `0x01`-`0xF5` in order: `0x01`=`0x20`, `0x04`=`0x60`, `0x20`-`0x35`=`0x01`, `0x40`-`0x55`=`0x3F`, `0x60`-`0x75`=`0xFF`, `0x80`-`0x95`=`0x0F`, `0xBD`=`0xC0`, every other 0.
    Channel defaults come from the tables at `0x21F2`-`0x220C`: controllers 7=127, 1=0, 10=64, 11=127, 64=0, 114=0, 110-112=0, and programs 68, 48, 95, 78, 41, 3, 110, 122 for channel indices 1-8; index 9 takes its timbre from each drum key.
  - **Channels** (`0x203F`): a note-on sounds only on channel indices 1-9 (MIDI 2-10); velocity 0 is a note-off.
  - **Note on** (`0x1ECC`): a free entry of 16 note slots; on channel index 9 the key picks the timbre in bank 127 and the record's byte `+2` is the note sounded; elsewhere the key is the note and byte `+2` is added to it as a signed transpose.
    A key whose timbre is not installed is dropped.
    The velocity becomes `table[v >> 3]`, the table at `0x52B` being 82 to 127 in steps of 3.
  - **Timbre to slot** (`0x1D6C`): record bytes `+3`..`+7` are the modulator's `0x20`, `0x40`, `0x60`, `0x80`, `0xE0` values, `+8` the `0xC0` value, `+9`..`+13` the carrier's five.
  - **Voice** (`0x1740`): the first free of 9 voices after the last one given out.
  - **Stealing** (`0x1C69`): each note's priority is `0x7FFF` (`0xFFFF` when its channel's controller 112 is 64 or more) less the voices its channel holds; while the best waiting note's priority (the last of the highest) is at least the worst sounding one's (the last of the lowest) and not 0, the sounding one is keyed off and dropped, and the waiting one takes its voice.
  - **Level** (`0x19DD`): loudness is volume by expression by velocity, each product `2ab >> 8`, plus 1 unless 0; the carrier's (and in additive connection the modulator's) `0x40` attenuation becomes `63 - ((63 - TL) * loudness / 127)`, the key-scale bits kept.
  - **Relative volume** (function `0xB1`, `0x36CF`; `0x2868`, `0x2956`): scales only controller 7: each one a song sends is sent on as `min(v * percent / 100, 127)`, and setting the volume re-sends the scaled value on channels that have sent one; a channel without controller 7 stays at 127.
  - **Pitch** (`0x1BA0`-`0x1C11`): the wheel moves `((bend - 8192) >> 5) * 12` 256ths of a semitone, 12 semitones either way; the F-numbers are a 192-word table at `0x101` (16 steps a semitone), reproduced by `round(689.765 * 2^(i/192))`, halved with a block flag from 1,024 up.
  - **Write order** (`0x1807`): `0x20` modulator then carrier, `0x40` likewise, `0x60` and `0x80` likewise, `0xE0` carrier then modulator, `0xC0`, then `0xA0` and `0xB0`.
- **Verdict:** `Q-DRV-02` and `Q-DRV-03` answered.
- **Lives in:** [`music-driver.md` § 3.3](../../../research/formats/audio/music-driver.md#33-voicing-a-note-driver3).

## 2026-12-21: our register writes against DRIVER3's

- **Question:** does `stuntreel music-wav` write the OPL2 registers `DRIVER3.BIN` does?
- **Method:** [`compare_writes.py`](compare_writes.py) runs the driver's own code in `unicorn` (GPL-2.0, so run with `uv run --with unicorn`, never a dependency), installing the timbres the player installs, setting the relative volume, and calling the service function once per interval until the song ends; then runs `stuntreel music-wav --opl-log` for the same song.

  ```
  cargo build --release -p stunt-cli
  uv run --no-project --with unicorn python compare_writes.py <builds/patched> <stuntreel> <outdir>
  ```

- **Result:** `96 of 96 equal; 96 of 96 equal in every write`: the 29 songs of each of `.XMA`, `.XMP` and `.XMM` at 81%, and `0xC002`, `0xC010` (`.XMA`) and `0xC00D` (`.XMP`) also at 6, 31 and 56%.
  "Equal in every write" means the same registers, values, order and interval, unchanged values included.
  Cells are total writes / writes after the first key-on that change a register.

| Song | `.XMA` | `.XMP` | `.XMM` |
|---|---|---|---|
| `0xC002` | 6605 / 4458 | 1411 / 468 | 6597 / 4455 |
| `0xC003` | 5259 / 3401 | 1185 / 395 | 5251 / 3395 |
| `0xC004` | 6595 / 4299 | 2387 / 704 | 6593 / 4141 |
| `0xC005` | 2311 / 1500 | 511 / 127 | 2289 / 1452 |
| `0xC006` | 1259 / 704 | 399 / 98 | 1241 / 683 |
| `0xC007` | 1771 / 989 | 1323 / 351 | 1757 / 957 |
| `0xC008` | 1279 / 568 | 991 / 271 | 1277 / 590 |
| `0xC009` | 459 / 121 | 427 / 100 | 427 / 113 |
| `0xC00A` | 2533 / 2109 | 1155 / 300 | 2527 / 1993 |
| `0xC00B` | 1979 / 1192 | 609 / 166 | 1967 / 1173 |
| `0xC00C` | 2773 / 1705 | 637 / 158 | 2765 / 1722 |
| `0xC00D` | 5603 / 3718 | 1073 / 292 | 5686 / 3768 |
| `0xC00E` | 2747 / 1496 | 1029 / 259 | 2737 / 1751 |
| `0xC00F` | 5809 / 4516 | 1743 / 438 | 5803 / 4329 |
| `0xC010` | 7999 / 5284 | 777 / 207 | 7991 / 5460 |
| `0xC102` | 4871 / 3370 | 1187 / 316 | 4869 / 3517 |
| `0xC103` | 3441 / 1891 | 787 / 207 | 3433 / 1836 |
| `0xC104` | 5217 / 3647 | 959 / 217 | 5201 / 3635 |
| `0xC105` | 4813 / 2705 | 1281 / 308 | 4811 / 2877 |
| `0xC106` | 3743 / 2411 | 1159 / 286 | 3741 / 2394 |
| `0xC107` | 5027 / 2656 | 985 / 166 | 5017 / 2700 |
| `0xC108` | 2179 / 1127 | 843 / 174 | 2175 / 1164 |
| `0xC109` | 6431 / 4338 | 1697 / 413 | 6437 / 4280 |
| `0xC10A` | 6053 / 4571 | 1127 / 308 | 6041 / 4688 |
| `0xC10B` | 3727 / 2296 | 709 / 149 | 3705 / 2258 |
| `0xC10C` | 5319 / 3408 | 875 / 220 | 5313 / 3619 |
| `0xC10D` | 4405 / 2616 | 1197 / 268 | 4403 / 2616 |
| `0xC10E` | 11269 / 7789 | 2011 / 510 | 12739 / 8685 |
| `0xC10F` | 7117 / 5121 | 1141 / 290 | 7105 / 5219 |

| Run | Volume | Writes / changes |
|---|---|---|
| `XMA:0xC002` | 6 | 6605 / 4401 |
| `XMA:0xC002` | 31 | 6605 / 4420 |
| `XMA:0xC002` | 56 | 6605 / 4448 |
| `XMA:0xC010` | 6 | 7999 / 5161 |
| `XMA:0xC010` | 31 | 7999 / 5241 |
| `XMA:0xC010` | 56 | 7999 / 5263 |
| `XMP:0xC00D` | 6 | 1073 / 292 |
| `XMP:0xC00D` | 31 | 1073 / 292 |
| `XMP:0xC00D` | 56 | 1073 / 292 |

- **What the shipped songs do not exercise:** their channel controllers are 1, 7 and 64 only, so 10, 11, 112, 114, 121 and 123 rest on the code reading; no melodic timbre has a transpose; and no song fills the 16 note slots.
  Voice stealing they do exercise: a temporary `eprintln!` in the stealing path showed it in 10 `.XMA` songs (1 to 11 times each) and 12 `.XMM` songs (1 to 19 times), and in no `.XMP` song.
- **Verdict:** the write streams match.
- **Lives in:** [`music-driver.md` § 3.3](../../../research/formats/audio/music-driver.md#33-voicing-a-note-driver3).

## 2026-12-21: choosing the synth

- **Question:** what can turn a song into sound in a permissively licensed wasm and native build?
- **Method:** crates.io metadata and each crate's README, read 2026-12-21; no crate was benchmarked (the table is in the [first plan comment on #2894](https://github.com/neilsh/stunt-reel/issues/2894#issuecomment-7904284683)).
- **Result:** `oplon` 1.0.0 (MIT, `no_std`, integer-only, register-level).
  Set aside: `nuked-opl3` and `opl3-rs` (LGPL), `opl-emu` (GPL-3.0), DOSBox's `dbopl` (GPL), `opl-audio` (its own fixed MIDI rules, with no register access to compare), a SoundFont synth (not the game's instruments, and a bank to host; #2923), an MT-32 emulator (GPL and Roland ROMs).
- **Verdict:** our own driver on `oplon` ([ADR 0074](../../../docs/adr/0074-the-music-synth-is-our-driver-on-oplon.md)).
- **Lives in:** [`music-driver.md`](../../../research/formats/audio/music-driver.md#ruled-out).
