---
summary: "Type-3 sound items are Miles XMIDI: FORM XDIR, CAT XMID, TIMB and EVNT; intervals of 1/120 s, note-ons with lengths, one tempo, no loop markers; how .XMA, .XMM, .XMI and .XMP differ."
sidebar_label: "XMIDI music"
---
# Specification: XMIDI Music

## 1. Overview & File Identification

Every song is a type-3 [sound chunk](sound-chunk.md): the byte `03`, then an XMIDI file, the Miles Sound System's compressed form of a standard MIDI file.
Each song is stored four times, once per music file of a sound setting (`.XMA`, `.XMM`, `.XMI`, `.XMP`); a fifth copy, `.ESS`, is digital audio of type 2 ([`sound-files.md`](sound-files.md)).
The 29 songs themselves are catalogued in [`music-tracks.md`](music-tracks.md) and analysed in [`music-analysis.md`](music-analysis.md).

- **Magic bytes:** `FORM` at the data's first byte (the item's second), then `XDIR`.
- **Byte order:** IFF lengths big-endian; the counts inside `INFO` and `TIMB` little-endian.
- **Where it ships:** `MUSIC1.*` (res index `0xC0`, 15 songs) and `MUSIC2.*` (`0xC1`, 14 songs) in `RES\`, and copied into films' `.ALL` archives.

**Governing invariants:** [`[I7]`](../../../docs/SPEC.md#i7-asset-isolation--small-pure-rust-core-dependencies) (the songs are game data; no song, MIDI conversion or rendering is committed).
**Code:** [`xmidi.rs`](../../../crates/stunt-core/src/xmidi.rs) reads a song's timbres, notes, program and controller changes, pitch bend and meta events, keeping the stream order of all but the meta events (`read_song`), and parses and drops note-off, aftertouch, channel pressure and system exclusive.
A synthetic song is built in [`test_audio_schemas.py`](../../../tests/test_audio_schemas.py).

---

## 2. Header & Memory Layout

The byte layout is [`xmidi.ksy`](xmidi.ksy):

1. `FORM` of type `XDIR`, holding `INFO`: a song count, 1 in every item.
   The reader requires a count of 1 and one `FORM XMID`, which every item has, and refuses other counts.
2. `CAT ` of type `XMID`, holding one `FORM` of type `XMID` per song, which holds:
   - `TIMB`: the timbres the song uses, a count then (patch, bank) byte pairs; banks 0 and 127 occur.
     One `.XMP` song has no `TIMB`.
   - `EVNT`: the event stream (§ 3.1).

No item holds `RBRN` (branch points) or any other chunk.
`[Established]`: every one of the 116 items of the eight music files parses to its last byte with `xmidi.ksy`.

_Source: [the XMIDI songs](../../../work/2026-12/2581_audio-docs/journal.md#2026-12-12-the-xmidi-songs)._

---

## 3. Data Structures & Opcode Table

### 3.1 The Event Stream

| Byte | Meaning |
|---|---|
| `0x00`-`0x7F` | An interval: the stream waits that many ticks; consecutive interval bytes add up |
| `0x9n` key, velocity, duration | Note on in channel `n`, with its length as a MIDI variable-length number; there is no note-off |
| `0x8n`, `0xAn`, `0xBn`, `0xEn` | Two data bytes, as in MIDI |
| `0xCn`, `0xDn` | One data byte, as in MIDI (program change, channel pressure) |
| `0xF0`, `0xF7` | System exclusive: a variable-length size, then the bytes |
| `0xFF` type | Meta event: a variable-length size, then the bytes; `0x2F` ends the song |

There is no running status.
In 57 of the 116 items one `00` byte follows the end event inside `EVNT`, making the chunk's length even.
`[Established]` for the songs here: every stream parses with these rules to its end event and that byte.

### 3.2 Timing

An interval tick is 1/120 s, whatever the tempo; the tempo event (`0x51`) only records the tempo the song was written at.
`[Established]`: each of the three music drivers asks for a 120 Hz service call and advances a song one interval per call at the relative tempo 100, which the player never changes ([`music-driver.md` § 3.2](music-driver.md#32-stepping-a-song)).
It agrees with the songs: read this way, 20 of the 29 songs end within 0.05 bar of a whole bar at their own tempo, against 4 when a tick is a 60th of a quarter note, and the songs' lengths track their `.ESS` copies' more closely (coefficient of variation 7% against 21%).

_Source: [the DRIVER files and the AIL calls](../../../work/2026-12/2897_music-driver/journal.md#2026-12-21-the-driver-files-and-the-ail-calls), [song length, and why intervals are 1/120 s](../../../work/2026-12/2581_audio-docs/journal.md#2026-12-12-song-length-and-why-intervals-are-1120-s)._

### 3.3 What the Songs Use

- **Meta events:** each song has one tempo (`0x51`), one time signature (`0x58`, 4/4 in all 29), one key signature (`0x59`), port events (`0x21`) and the end (`0x2F`); no song changes tempo or meter.
- **Controllers:** 1 (modulation), 7 (volume; none in `.XMI`) and 64 (sustain).
  None of XMIDI's own controllers 110-120 occurs, so no song carries loop markers (116, 117), which the drivers' controller handler tests for: a song loops only when its cue asks the player to restart it ([`sound.md` § 4.2](../../playone-exe/sound.md#42-a-songs-life)).
- **Channels:** drums are in channel index 9 (MIDI channel 10), as in General MIDI.

`[Established]`, every item read.

### 3.4 The Four Copies

| File | Music device | Notes against `.XMA` | Programs |
|---|---|---|---|
| `.XMA` | AdLib/Sound Blaster (`DRIVER3.BIN`) | The reference | AdLib bank numbers, in MT-32 order (§ 3.5) |
| `.XMM` | Roland MT-32 (`DRIVER1.BIN`) | Identical in 24 songs; differs in Bump #5, Bump #8, Chase #1, Humor #1, Theme | MT-32 order (§ 3.5) |
| `.XMI` | None | Same as `.XMM` in 27 songs; differs in Humor #1 and Theme | Same as `.XMM` in 28 songs |
| `.XMP` | PC speaker (`DRIVER2.BIN`), or Use Sound Device with the PC-speaker sound device | One channel; its notes a subset of `.XMA`'s in 21 songs | At most one program change |

Theme's `.XMA` is another version: written at 82 BPM and 3,690 ticks long, where the other three copies are 122 BPM and 3,968 ticks.
`[Established]` for the differences, and for the devices from `MAKEONE.EXE`'s device table, which pairs each driver with its music file and names no `.xmi` ([`sound.md` § 1](../../playone-exe/sound.md#1-the-devices)); the device names are `[Supported Inference]`.

_Source: [the XMIDI songs](../../../work/2026-12/2581_audio-docs/journal.md#2026-12-12-the-xmidi-songs), [the sound files in RES](../../../work/2026-12/2581_audio-docs/journal.md#2026-12-12-the-sound-files-in-res), [how the player picks its devices](../../../work/2026-12/2897_music-driver/journal.md#2026-12-21-how-the-player-picks-its-devices)._

### 3.5 Program Numbers

The program numbers are in the Roland MT-32's preset order, not General MIDI's, in the AdLib copy too `[Supported Inference]`.
The preset names used here are ScummVM's ([`Mt32PresetTimbreMaps`](https://github.com/scummvm/scummvm/blob/aa0b8442f5ff7f91248a131ebfe3eee933bdc637/engines/sci/sound/drivers/map-mt32-to-gm.h)); they stand in for Roland's manual, which was not read.

- **AdLib envelopes.**
  The two readings, classed by instrument name, differ in whether a held note keeps sounding at 40 of the 128 programs; most synths and effects are left unclassed.
  The timbres in `VDATA.BIN` agree with the MT-32 at 32 of them: for example 16-23 (harpsichords, clavinets and celestas, against organs, accordion and harmonica), 57-58 (harps, against trombone and tuba) and 59-61 (guitars, against muted trumpet, French horn and brass section) die away.
  The other 8 agree with General MIDI: 62 (an electric guitar) and 64 and 66-71 (basses) hold, as General MIDI's synth brass, saxophones, oboe, English horn, bassoon and clarinet would.
- **Registers.**
  In the `.XMA` songs, programs 64-68 (MT-32 basses) play in the bass, the median key of each part 33 to 48, below the range of the oboe General MIDI puts at 68; program 101 (MT-32 glockenspiel) plays at median key 91.
- **The driver's defaults.**
  The programs the driver gives channels 1-8 before a song sends one ([`music-driver.md`](music-driver.md)) are the eight that ScummVM gives as the MT-32's power-on instruments ([`MT32_DEFAULT_INSTRUMENTS`](https://github.com/scummvm/scummvm/blob/aa0b8442f5ff7f91248a131ebfe3eee933bdc637/audio/mt32gm.cpp)).
- **`.XMM`.**
  This rests on the device: the copy is the MT-32's, and the player installs no timbres for that card.
  Of nine film copies that play an `.XMA` song's notes under other program numbers, one plays program 68, in one part of 96 notes at median key 42, a bass's register again; they were not matched against the `.XMM` files, which were not at hand.

A General MIDI instrument set therefore needs each number translated by its MT-32 name.
The two readings have not been compared by ear.

_Source: [which instruments the songs' program numbers mean](../../../work/2026-12/2937_modern-music-bank/journal.md#2026-12-22-which-instruments-the-songs-program-numbers-mean)._

---

## 4. Open Questions & Analysis Backlog

| ID | Topic | Current evidence | Tier | Handling |
| :--- | :--- | :--- | :---: | :--- |
| **Q-XMI-02** | Whether the MT-32 plays each program number with its preset of that number | The numbers read as MT-32 presets (§ 3.5) and the player installs no timbres for that card ([`sound.md` § 4.1](../../playone-exe/sound.md#41-loading-the-driver)); no MT-32 rendering has been made. | `[Hypothesis]` | [`music-analysis.md`](music-analysis.md) still names instruments as General MIDI. |

---

## 5. Attribution & Provenance

- **Adrian Stephens**: engine author of `PLAYONE.EXE`, which hands type-3 items to the music driver.
- XMIDI is the Miles Sound System's format (Miles Design); the layout here was read from the game's own items, not from a published description.
- The corpus archives whose music chunks [`music-tracks.md`](music-tracks.md) counts are `corpus/siarchive/Films/` and the demo's `corpus/stisldem/`.
