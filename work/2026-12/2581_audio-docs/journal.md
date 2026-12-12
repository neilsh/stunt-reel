---
title: "Sound and music: the shipped files, the XMIDI songs and their timing"
date: 2026-12-12
issue: 2581
---

# Sound and music: the shipped files, the XMIDI songs and their timing

Static reading of the patched retail game's `RES\` (`builds/patched/RES`, fetched with `mise run cloud-assets -- fetch corpus-patched-retail`) and of the corpus archives (`corpus-community-films-all` and `corpus-stisldem`), for #2581.
The scripts were throwaway and are not committed (the research rule for one-off parses); they split each file by [`res.ksy`](../../../research/formats/res.ksy), read each XMIDI item's IFF chunks and event stream, and hashed the archives' chunks.
A first analysis of the songs ran earlier the same day in a project thread (the Claude Doc "Stunt Island: the 29 music tracks"); this entry re-runs it and corrects its timing.

## 2026-12-12: the sound files in RES

- **Question**: which `RES\` files hold sound, what each item's type byte is, and how the items map to chunk ids.
- **Method**: each file split by `res.ksy`; the first byte of every item counted; item 0 read as text.
- **Result**:

  | File | Res index | Items after the name list | Type bytes of those items | Bytes |
  |---|---|---|---|---|
  | `MUSIC1.XMA`, `.XMM`, `.XMI`, `.XMP` | `0xC0` | 15 | all `03` | 25,843, 25,527, 25,182, 9,849 |
  | `MUSIC1.ESS` | `0xC0` | 15 | all `02` | 849,994 |
  | `MUSIC2.XMA`, `.XMM`, `.XMI`, `.XMP` | `0xC1` | 14 | all `03` | 29,814, 30,254, 29,075, 9,978 |
  | `MUSIC2.ESS` | `0xC1` | 14 | all `02` | 1,252,010 |
  | `COMMNSND.SMP` | `0xC3` | 32 | 6 of `00`, 26 of `02` | 310,668 |
  | `COMMNSND.ZCR` | `0xC3` | 32 | all `04`; 28 are the 1-byte stub | 2,953 |
  | `SNDFX1.SMP` | `0xC4` | 75 | 68 of `02`; 7 one-byte `00` stubs | 933,182 |
  | `SNDFX2.SMP` | `0xC5` | 105 | 103 of `02`; 2 one-byte stubs | 975,651 |
  | `DIALOG.RES` | `0xBF` | 110 | all `02` | 888,884 |

  Item 0 of every file is a name list, NUL-separated: `Music #1`, then the song names (`Action #1` ... `Country`) in `.XMA`, `.XMM` and `.XMP`; lower-case short names (`action1` ...) in `.ESS`, after the title; the short names alone, with no title, in `.XMI`.
  `COMMNSND` names its sounds (`*Prop`, `*Piston Prop 2`, ...; the `.ZCR` copy brackets them), `SNDFX1` and `SNDFX2` title themselves `Sound Effects #1` and `#2`, and `DIALOG.RES`'s list is the text of each spoken line.
  By the chunk-id rule of [`linking.md` § 2](../../../research/makeone-exe/linking.md#2-the-chunk-id), the name list is item `0x..01` and song *k* of a file is `0x..(k + 1)`: `MUSIC1`'s Action #1 is `0xC002` and its Country `0xC010`, the id the demo's `CTRY.ALL` holds.
  All 336 type-2 items longer than one byte (in `.ESS`, `.SMP` and `DIALOG.RES`) open with a byte below `0x10`, so each sets its first delta row before its first code.
  The game directory also holds `DRIVER1.BIN` (its text names a Roland MT-32 or LAPC-1), `DRIVER2.BIN` (the PC speaker) and `DRIVER3.BIN` (the AdLib card).
- **Verdict**: adopted.
- **Lives in**: [`sound-files.md`](../../../research/formats/audio/sound-files.md).

## 2026-12-12: the XMIDI songs

- **Question**: how the music items are built, and how the `.XMA`, `.XMM`, `.XMI` and `.XMP` copies of a song differ.
- **Method**: every type-3 item's IFF chunks listed; each event stream parsed (interval bytes below `0x80` summed; a note-on followed by velocity and a variable-length duration; other channel messages with their MIDI lengths; `FF` meta events with a variable-length size); notes, programs, controllers and meta types compared across the four copies.
- **Result**:
  - Every item is `03`, then `FORM XDIR` holding `INFO` (2 bytes, a song count of 1, little-endian), then `CAT XMID` holding one `FORM XMID` with `TIMB` and `EVNT`; one `.XMP` song has no `TIMB`.
    IFF sizes are big-endian; `TIMB`'s count and its (patch, bank) pairs are little-endian.
    Banks used: 0 and 127.
    No item holds any other chunk (no `RBRN`).
  - Every stream parses to its end event (no running status); in 57 of the 116 items one `00` byte follows it inside `EVNT`, making the chunk's length even. Every item also parses to its last byte with `xmidi.ksy`.
  - Meta events: one tempo (`0x51`), one time signature (`0x58`, 4/4 in all 29), one key signature (`0x59`), port events (`0x21`) and the end (`0x2F`) in every song; no song changes tempo.
    Songs with a drum kit play it in channel index 9 (MIDI channel 10), whose notes fall on the General MIDI drum keys.
    Controllers: 1 (modulation), 7 (volume; none in `.XMI`) and 64 (sustain); none of the XMIDI controllers 110-120, so no loop markers (116, 117) in any copy.
  - Notes, as (tick, channel, key) sets: `.XMA` and `.XMM` are identical in 24 songs; they differ in Bump #5 (2 notes), Bump #8 (16), Chase #1 (7 extra in `.XMM`), Humor #1 (about 38) and Theme.
    `.XMM` and `.XMI` are identical in 27 songs and differ in Humor #1 and Theme; their program changes are the same in 28 songs, while `.XMA`'s differ from `.XMM`'s in 28 (AdLib bank numbers).
  - Theme's `.XMA` is another version: tempo 82 BPM and 3,690 ticks, against 122 BPM and 3,968 ticks in `.XMM`, `.XMI` and `.XMP`.
  - Every `.XMP` song is one channel (channel index 1); in 21 songs its (tick, key) pairs are a subset of `.XMA`'s.
- **Verdict**: adopted.
- **Lives in**: [`xmidi.md`](../../../research/formats/audio/xmidi.md).

## 2026-12-12: song length, and why intervals are 1/120 s

- **Question**: how long each song is.
  The first analysis read intervals as 60 ticks per quarter note at the song's tempo.
- **Method**: each song's end tick read at 60 ticks per quarter, and at 120 ticks a second (the Miles AIL convention, which keeps the tempo event only as information), as bars of 4/4 at the song's tempo; then the `.ESS` digital copy of each song decoded with the type-2 rule and its length compared.
- **Result**: at 120 ticks a second, 20 of the 29 songs end within 0.05 bar of a whole bar (all eight Bumps but #2, Country at 16.00, Heroic #2 at 8.00, Suspense #1 at 9.00, Win at 13.00); at 60 per quarter, 4 do.
  Decoded at the mixer's 13,889 Hz, the `.ESS` copies run 1.57 to 2.04 times shorter than the 120 Hz length (coefficient of variation 7%), against 1.35 to 3.07 times shorter than the 60-per-quarter length (21%), so the 120 Hz reading also tracks the digital copies more closely.
  Figures per song, with each song's corpus use: [`songs.csv`](songs.csv).
  So the songs run 5.1 to 30.8 s, 8 min 17 s in all (`.XMA`), not the 4 to 45 s first reported; Theme's 45 s was its 3,690 ticks at 82 BPM.
  Bar numbers, per-bar chords and form letters in the first analysis assumed a 240-tick bar, so they are wrong for every song not at 120 BPM; they were recomputed with a bar of 28,800 / BPM ticks.
- **Verdict**: adopted as `[Supported Inference]`: no disassembly of the music driver confirms the 120 Hz rate.
  The `.ESS` rate is open.
- **Lives in**: [`music-tracks.md`](../../../research/formats/audio/music-tracks.md), [`xmidi.md`](../../../research/formats/audio/xmidi.md) § 3.

## 2026-12-12: which films use which song

- **Question**: how often the corpus films use each song.
- **Method**: every `.ALL` under the data root's `corpus/` read, duplicates by hash dropped (264 archives), and the chunk ids under `0xC0` and `0xC1` counted per archive.
- **Result**: 120 of the 264 archives hold music; most hold one song, and a few hold up to 17.
  Action #3 (`0xC004`, 39 archives), Action #1 and Suspense #2 (30 each) lead; Leave (3), Bump #7 and Humor #2 (5 each) trail.
  Of the music chunks that match a shipped item byte for byte, 210 are `.ESS`, 142 `.XMA`, 20 `.XMM` and 18 `.XMP` copies; none is `.XMI`.
  102 chunks (66 under `0xC0`, 36 under `0xC1`) match no item of the patched build; [`linking.md` § 1](../../../research/makeone-exe/linking.md#1-chunks-are-copies) reads such chunks as sound data from other releases, unchecked.
- **Verdict**: adopted.
- **Lives in**: [`music-tracks.md`](../../../research/formats/audio/music-tracks.md).

## 2026-12-12: chords, form and instruments per song

- **Question**: what each song does musically, for [`music-analysis.md`](../../../research/formats/audio/music-analysis.md).
- **Method**: per bar (28,800 / BPM ticks), pitch classes weighted by sounding time, matched to the nearest triad, seventh, sus4 or diminished chord; the lowest sounding note as the bass; bars given the same letter when their per-channel pitch-class vectors have a cosine of 0.93 or more; the key a Krumhansl-Schmuckler fit over the whole song; instrument names read from the `.XMM` program numbers as General MIDI.
  Mood and scene readings come from the first analysis, rechecked against the corrected bars.
- **Result**: the tables and readings in the note.
  No one has listened to a rendering.
- **Verdict**: adopted, chords and form as `[Supported Inference]`, mood as `[Hypothesis]`.
- **Lives in**: [`music-analysis.md`](../../../research/formats/audio/music-analysis.md).
