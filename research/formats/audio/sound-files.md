---
summary: "Every RES\\ file that holds sound or music: res index, item count, item types, the sound setting it serves; which copies films carry; type counts across the corpus archives."
sidebar_label: "Sound files"
---
# Sound and Music Files

The game keeps its sound in fifteen files of `RES\`, all in the `.RES` layout ([`res.ksy`](../res.ksy)) whatever their extension, whose items are [sound chunks](sound-chunk.md).
Item 0 of each is a name list, and an item's chunk id is `(res_index << 8) | (segment + 1)` ([`linking.md` § 2](../../makeone-exe/linking.md#2-the-chunk-id)), so the name list is `0x..01` and the first sound `0x..02`.
Several files share a res index, one per sound setting, so a film's `.ALL` holds whichever copy `MAKEONE.EXE` was set up for ([`linking.md` § 5](../../makeone-exe/linking.md#5-the-sound-setting)).

## The Files

`[Established]` for the patched retail build's `RES\`, every item read.

| File | Res index | Items | Item types | Holds | Setting |
|---|---|---|---|---|---|
| `MUSIC1.XMA` | `0xC0` | 15 | `03` | Songs: Action #1-#3, Bump #1-#8, Chase #1-#3, Country ([`music-tracks.md`](music-tracks.md)) | AdLib/Sound Blaster music |
| `MUSIC1.XMM` | `0xC0` | 15 | `03` | The same songs | Roland MT-32 music |
| `MUSIC1.XMI` | `0xC0` | 15 | `03` | The same songs; its name list has no title | None |
| `MUSIC1.XMP` | `0xC0` | 15 | `03` | The same songs, one line each | PC Speaker music, or Use Sound Device with the PC Speaker sound device |
| `MUSIC1.ESS` | `0xC0` | 15 | `02` | The same songs as digital audio, 19-104 KB each (`MUSIC2.ESS`: 59-138 KB) | Use Sound Device with a digital sound device |
| `MUSIC2.XMA`, `.XMM`, `.XMI`, `.XMP`, `.ESS` | `0xC1` | 14 | as `MUSIC1` | Generic #1-#5, Heroic #1-#2, Humor #1-#2, Leave, Suspense #1-#2, Theme, Win | as `MUSIC1` |
| `COMMNSND.SMP` | `0xC3` | 32 | 6 `00`, 26 `02` | Common sounds named in item 0 (`*Prop`, `*Piston Prop 2`, `*Dual Prop` ...) | Digital |
| `COMMNSND.ZCR` | `0xC3` | 32 | `04` | The same names, bracketed; 28 items are the 1-byte stub | PC speaker |
| `SNDFX1.SMP` | `0xC4` | 75 | 68 `02`, 7 one-byte `00` stubs | `Sound Effects #1` | Digital |
| `SNDFX2.SMP` | `0xC5` | 105 | 103 `02`, 2 one-byte stubs | `Sound Effects #2` (`Jet Fly-By #2`, `Jet Takeoff #2` ...) | Digital |
| `DIALOG.RES` | `0xBF` | 110 | `02` | Spoken lines; item 0 holds each line's text | Digital |

The music files' settings are `[Established]` from `MAKEONE.EXE`'s device table (the device names `[Supported Inference]`), which pairs each music device with its driver and file pattern and names no `.xmi` ([`sound.md` § 1](../../playone-exe/sound.md#1-the-devices)); the `.SMP` and `.ZCR` settings are `[Supported Inference]`: the player's digital sound devices name `res\*.smp` and its PC Speaker sound device `res\*.zcr`, through the same no-op pattern routine.
How the XMIDI copies of a song differ is in [`xmidi.md` § 3.4](xmidi.md#34-the-four-copies).
Patch #3 changes `COMMNSND.SMP`, `SNDFX2.SMP`, `MUSIC1.ESS` and `MUSIC2.ESS` ([`linking.md`](../../makeone-exe/linking.md#open-questions), open question 4).
The users' own sound banks (`Usersnd`, [`GLOSSARY.md`](../../../GLOSSARY.md)) are added with `ADDSNDS.EXE`; their files were not read, but 3,798 type-2 corpus chunk groups sit on `0xC8__`-`0xCC__`, five res indices that fit five banks `[Supported Inference]` ([`sound-effects.md`](sound-effects.md#chunks-no-item-matches)).

_Source: [the sound files in RES](../../../work/2026-12/2581_audio-docs/journal.md#2026-12-12-the-sound-files-in-res)._

## What Films Carry

`[Bounded Observation]`, the corpus archives.

- **Music copies:** in the 264 distinct `.ALL` archives under `corpus/`, 120 hold music; of their music chunks that match a shipped item, 210 are `.ESS` copies, 142 `.XMA`, 20 `.XMM` and 18 `.XMP`, and none is `.XMI`.
  102 match no item of the patched build: they are type-1 chunks on song ids, the original `MUSIC*.ESS` recordings `[Supported Inference]` ([`sound-chunk.md` § 3.3](sound-chunk.md#33-type-1-companded-blocks)).
  Which songs films use: [`music-tracks.md`](music-tracks.md).
- **Effects and dialogue:** [`sound-effects.md`](sound-effects.md) and [`sound-dialogue.md`](sound-dialogue.md) list every item, its length and which films cue it.
- **Common sounds:** `MAKEONE` copied `COMMNSND.SMP` 300 times and `COMMNSND.ZCR` 31 times ([`linking.md` § 5](../../makeone-exe/linking.md#5-the-sound-setting)).
- **Types across the corpus:** 7,579 chunks of type 2, 244 of type 1, 192 of type 0, 180 of type 3 and 31 of type 4 in the 276 corpus archives.
  Type 1 occurs in no file of the patched `RES\`; it is how the unpatched build stores 40 effect items, which Patch #3 re-encoded as type 2 ([`sound-effects.md`](sound-effects.md#chunks-no-item-matches)), and the form of the song-id chunks above.
  Patch #3 has no player for it ([`sound.md` § 2](../../playone-exe/sound.md#2-from-cue-to-start)).
- **The demo's films are silent through the mixer:** `CTRY.ALL`, `INTRO.ALL` and `SCENE01.ALL` hold only type-4 sound chunks besides their music.
  `CTRY.ALL` (`9de1bc1e`) holds `0xC302` and `0xC31E` as the 1-byte stub and `0xC319` as 1,839 bytes, all type 4, where `MAKEONE` writes `0xC302` as 16,978 bytes, `0xC319` as 17,005 and `0xC31E` as 12; it keeps its music chunk `0xC010` (Country, 3,561 bytes) whole and lacks `MAKEONE`'s `0xC56A`.
- **Captures** replace every chunk in `0xC000`-`0xCFFF` with one byte ([ADR 0043](../../../docs/adr/0043-captures-play-with-the-archives-sound-samples-stubbed.md), [capture note](../../playone-exe/capture-dosbox-automation.md) § 4.4).

_Source: [which films use which song](../../../work/2026-12/2581_audio-docs/journal.md#2026-12-12-which-films-use-which-song), [the sound chunks of the corpus archives](../../../work/2026-12/2247_web-player-sound/journal.md#2026-12-11-the-sound-chunks-of-the-corpus-archives), [type 1 is block-companded PCM](../../../work/2026-12/2898_sound-chunk-types/journal.md#2026-12-22-type-1-is-block-companded-pcm)._

## Ruled out

- **A setting that reads `.XMI`:** neither `PLAYONE.EXE` nor `MAKEONE.EXE` names it ([how the player picks its devices](../../../work/2026-12/2897_music-driver/journal.md#2026-12-21-how-the-player-picks-its-devices)).
- **The `.ESS` music as XMIDI:** its items are type-2 digital audio, not MIDI ([the sound files in RES](../../../work/2026-12/2581_audio-docs/journal.md#2026-12-12-the-sound-files-in-res)).

## Open questions

1. What the `Usersnd` bank files hold: the corpus chunks on `0xC8__`-`0xCC__` are type 2, but no bank file was read.
