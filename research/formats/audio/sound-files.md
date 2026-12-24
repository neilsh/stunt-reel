---
summary: "Every RES\\ file that holds sound or music: res index, item count, item types, the sound setting it serves; what corpus films carry and cue, and the chunks no shipped item matches."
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
The users' own sound banks (`Usersnd`, [`GLOSSARY.md`](../../../GLOSSARY.md)) are added with `ADDSNDS.EXE`; their files were not read, but 3,798 type-2 corpus chunk groups sit on `0xC8__`-`0xCC__`, five res indices that fit five banks `[Supported Inference]` ([below](#chunks-no-item-matches)).

_Source: [the sound files in RES](../../../work/2026-12/2581_audio-docs/journal.md#2026-12-12-the-sound-files-in-res)._

## What Films Carry

`[Bounded Observation]`, the corpus archives.

- **Music copies:** in the 264 distinct `.ALL` archives under `corpus/`, 120 hold music; of their music chunks that match a shipped item, 210 are `.ESS` copies, 142 `.XMA`, 20 `.XMM` and 18 `.XMP`, and none is `.XMI`.
  102 match no item of the patched build: they are type-1 chunks on song ids, the original `MUSIC*.ESS` recordings `[Supported Inference]` ([`sound-chunk.md` § 3.3](sound-chunk.md#33-type-1-companded-blocks)).
  Which songs films use: [`music-tracks.md`](music-tracks.md).
- **Effects and dialogue:** [`sound-effects.md`](sound-effects.md) and [`sound-dialogue.md`](sound-dialogue.md) list every item, its length and how many films cue it.
- **Common sounds:** `MAKEONE` copied `COMMNSND.SMP` 300 times and `COMMNSND.ZCR` 31 times ([`linking.md` § 5](../../makeone-exe/linking.md#5-the-sound-setting)).
- **Types across the corpus:** 7,579 chunks of type 2, 244 of type 1, 192 of type 0, 180 of type 3 and 31 of type 4 in the 276 corpus archives.
  Type 1 occurs in no file of the patched `RES\`; it is how the unpatched build stores 40 effect items, which Patch #3 re-encoded as type 2 ([below](#chunks-no-item-matches)), and the form of the song-id chunks above.
  Patch #3 has no player for it ([`sound.md` § 2](../../playone-exe/sound.md#2-from-cue-to-start)).
- **The demo's films hold no digital samples:** `CTRY.ALL`, `INTRO.ALL` and `SCENE01.ALL` hold only type-4 (PC speaker) sound chunks besides their music, so nothing of theirs plays through the mixer.
  `CTRY.ALL` (`9de1bc1e`) holds `0xC302` and `0xC31E` as the 1-byte stub and `0xC319` as 1,839 bytes, all type 4, where `MAKEONE` writes `0xC302` as 16,978 bytes, `0xC319` as 17,005 and `0xC31E` as 12; it keeps its music chunk `0xC010` (Country, 3,561 bytes) whole and lacks `MAKEONE`'s `0xC56A`.
- **Captures** replace every chunk in `0xC000`-`0xCFFF` with one byte ([ADR 0043](../../../docs/adr/0043-captures-play-with-the-archives-sound-samples-stubbed.md), [capture note](../../playone-exe/capture-dosbox-automation.md) § 4.4).

_Source: [which films use which song](../../../work/2026-12/2581_audio-docs/journal.md#2026-12-12-which-films-use-which-song), [the sound chunks of the corpus archives](../../../work/2026-12/2247_web-player-sound/journal.md#2026-12-11-the-sound-chunks-of-the-corpus-archives), [type 1 is block-companded PCM](../../../work/2026-12/2898_sound-chunk-types/journal.md#2026-12-22-type-1-is-block-companded-pcm)._

## What Films Do With the Effects

`[Bounded Observation]`, the 406 distinct corpus films.

- **Cue counts by class:** `COMMNSND.SMP` ids 4,855 cues in 322 films (3,253 looping), `SNDFX1`/`SNDFX2` ids 9,300 in 321 (2,198 looping) of 170 distinct ids, user-bank ids 5,595 in 186 (436 looping) of 1,180 ids, songs 1,195 in 228 of 29 ids; no `0xBF` id.
- **Loops:** `0xC302`-`0xC307` (the six starred props, jet and hang glider) carry 2,936 cues, 2,913 of them looping, in 226 films, so films use them as continuous loops.
  They are the engine ids `STUNT.EXE`'s cockpit scripts name, cued while a plane flies ([`sound-triggers.md` § 2](sound-triggers.md#2-the-trigger-table)) `[Established]`; that the star in the name marks this is `[Hypothesis]`.
  51 effect ids are cued with the loop bit at least half the time, among them `0xC31B` M.Gun Blast, Jet Idle, Taxiing Jet #1, Train, Wind and Blizzard.
- **Silence is cued in more films than any other sound:** `0xC31E` in 178 films, 870 cues, and `0xC52C` in 59 films, 302 cues; a cue replaces what its mixer channel plays, so a Silence cue ends a sound, `[Supported Inference]` from the cue rule ([`flm.md` § 3.6](../flm.md#36-audio-cue-event-dispatch)).
- **Never cued:** one non-stub effect, `0xC532` Train #7; 120 items in all (with the 9 stubs and 110 dialogue lines) have no cue.
- **The film's own archive lacks the cued chunk** in 36 film/id pairs of 21 films (12 common-sound pairs, 7 of `SNDFX1`/`SNDFX2`, 15 user-bank, 2 songs): `ASESINO` `C302`; `BALLOON` `C307 C565`; `COL7` `C302`; `CPROMO`, `EXTREME`, `JOYRIDE`, `TW1-2`, `WOW#4` `C306`; `CTRY` `C010 C302 C319 C31E C56A` (the siarchive `NewPLAY` copy; the demo's own `CTRY.ALL` holds all but `C56A`); `DING` `C540`; `FLASH` `CB04`; `INTRUD2` `C425 C444 C445`; `PROMO` `CB35`; `RACE` `C802 C808 C809`; `REXBRUCE` `C502`; `SIFA1` `C923 C925`; `SOLDIER` `C824 C825 CC03-CC06`; `T2` `C819`; `THE` `CC02`; `WINGWLK` `C00C`; `ZERO` `C302`.
  Those cues play nothing without the sound in the viewer's own game.
- **No archive:** 146 of the 400 films with cues have no `.ALL` beside the copy read, so their cues are not checked against one.

_Source: [the effect and dialogue catalogue](../../../work/2026-12/2899_sound-effects-catalogue/journal.md#2026-12-21-the-effect-and-dialogue-catalogue)._

## Chunks No Item Matches

`[Bounded Observation]`: the 264 distinct `.ALL` archives under `corpus/` (by SHA-256), every chunk in `0xBF00`-`0xCFFF` that is not byte-equal to an item of any sound or music file of the patched `RES\`, grouped by id and bytes (3,860 groups; `mise run sound-catalogue -- --corpus DIR --table other` lists them with their archives).

**User banks.** 3,798 type-2 groups sit in `0xC8__`-`0xCC__`, the five res indices of the five `Usersnd` banks `ADDSNDS.EXE` fills (`USERSND1`-`USERSND5`, strings of the unpacked `ADDSNDS.EXE`; up to 253 sounds each, [`GLOSSARY.md`](../../../GLOSSARY.md)); that fits ids and counts, `[Supported Inference]`, since no bank file was available.

| Ids | Groups | Distinct ids | Chunks in archives | Bytes |
|---|---|---|---|---|
| `0xC8__` | 943 | 240 | 1,010 | 675-65,060 |
| `0xC9__` | 603 | 192 | 760 | 277-64,706 |
| `0xCA__` | 847 | 248 | 907 | 717-65,011 |
| `0xCB__` | 511 | 248 | 562 | 744-65,382 |
| `0xCC__` | 894 | 252 | 928 | 1,094-62,699 |
| all | 3,798 | 1,180 | 4,167 | |

Three groups of 0 bytes (`0xCC1A`, `0xCCD8`, `0xCCD9`) and two odd chunks in `FLASH.ALL` (`0xC802` starts `0x20`, `0xC804` starts `0xDB`) are also in these banks.

**Banked chunks.** The 244 type-1 chunks of the corpus are 57 groups, each at the id of a shipped item whose bytes differ, 240 chunks in the 264 archives:

| Where | Distinct ids | Groups | Chunks in archives | Bytes |
|---|---|---|---|---|
| songs, `0xC0__` | 15 | 15 | 66 | 17,075-78,374 |
| songs, `0xC1__` | 11 | 11 | 36 | 42,475-102,860 |
| `COMMNSND.SMP` `0xC31F` | 1 | 1 | 17 | 3,068-3,068 |
| `SNDFX2.SMP` `0xC545`-`0xC56A` | 30 | 30 | 121 | 799-13,890 |

- **Origin:** the unpatched build's `SNDFX2.SMP` and `COMMNSND.SMP` hold 40 items as type 1 where the patched build holds the same ids as type 2: `0xC31F` and `0xC544`-`0xC56A` (the `†` rows of [`sound-effects.md`](sound-effects.md#catalogue); `0xC542` is `Wind #2` there, renamed `Wind`).
  31 of the 40 unpatched items are byte-equal to a corpus chunk, so the type-1 chunks on effect ids are the unpatched game's items, `[Established]`.
- **Songs:** the 102 type-1 chunks on song ids (66 and 36) match no `.XMA`, `.XMM` or `.XMP` item; they are the original `MUSIC1`/`MUSIC2` digital copies, which Patch #3 re-encoded as type 2 (`MUSIC1.ESS`, `MUSIC2.ESS`), `[Supported Inference]`: each decodes to the length and nearly the waveform of the patched item of its id ([`sound-chunk.md` § 3.3](sound-chunk.md#33-type-1-companded-blocks)), but the unpatched `RES\` has no `.ESS` file to compare.
- **The two forms:** each of the 31 pairs decodes to the same sample count and nearly the same waveform ([`sound-chunk.md` § 3.3](sound-chunk.md#33-type-1-companded-blocks)).

_Source: [the effect and dialogue catalogue](../../../work/2026-12/2899_sound-effects-catalogue/journal.md#2026-12-21-the-effect-and-dialogue-catalogue), [type 1 is block-companded PCM](../../../work/2026-12/2898_sound-chunk-types/journal.md#2026-12-22-type-1-is-block-companded-pcm)._

## Ruled out

- **Type-1 chunks as add-on sounds or another release's recordings** for the effect ids: 31 of the 40 items the unpatched build holds as type 1 equal corpus chunks, so those chunks are the shipped game's own originals.
  _Source: [the effect and dialogue catalogue](../../../work/2026-12/2899_sound-effects-catalogue/journal.md#2026-12-21-the-effect-and-dialogue-catalogue)._
- **A setting that reads `.XMI`:** neither `PLAYONE.EXE` nor `MAKEONE.EXE` names it ([how the player picks its devices](../../../work/2026-12/2897_music-driver/journal.md#2026-12-21-how-the-player-picks-its-devices)).
- **The `.ESS` music as XMIDI:** its items are type-2 digital audio, not MIDI ([the sound files in RES](../../../work/2026-12/2581_audio-docs/journal.md#2026-12-12-the-sound-files-in-res)).

## Open questions

1. What the `Usersnd` bank files hold: the corpus chunks on `0xC8__`-`0xCC__` are type 2 with 1,180 ids, but no bank file was read and no file read names the sounds.
2. What a film means by a Silence cue with the loop bit (132 of `0xC31E`'s 870 cues loop).
