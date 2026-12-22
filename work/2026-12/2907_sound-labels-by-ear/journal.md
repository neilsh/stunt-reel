---
title: "Sound effect descriptions by ear: the run"
date: 2026-12-22
issue: 2907
---

# Sound effect descriptions by ear: the run

## 2026-12-22: the effect rows checked by ear

**Question.**
Do the category and waveform note of each effect in [`sound-labels.toml`](../../../research/formats/audio/sound-labels.toml) describe what the sample sounds like?

**Method.**
Run with the `sound-catalogue` code of `main` at `0b4d71140`.
WAV previews from `mise run sound-catalogue -- --wav-dir build/sound-wav --only <ids>`.
An audio-capable model (Gemini Helium, through T3 Code's Antigravity provider) drafted notes in batches, each clip given with its sample name, current category and script-written note.
The owner played the clips and approved or corrected the drafts, and a row was marked `heard = "confirmed"` on that approval.
The last 95 rows (every `unsure` row but `0xC412`, `0xC419`, `0xC422`, `0xC50F`, `0xC514`, `0xC52F` and `0xC53C`) were approved together; asked in review whether they had listened to all of them, the owner answered "Not all of them", so those rows are `heard = "unsure"`.
As a control, one batch carried three wrong sample names that the model was not told about.

**Result.**

- **Rows:** 189 effect rows have a new note, 94 of them approved by ear and 95 `unsure`; seven of the 94 were reworded and set to `unsure` afterwards ([below](#2026-12-22-eleven-notes-the-envelope-contradicts)), which leaves 87 `confirmed` and 102 `unsure`.
  9 rows changed category (`0xC416`, `0xC446`, `0xC508`, `0xC53B`, `0xC53D`, `0xC53E`, `0xC566`, `0xC568`, `0xC56A`).
  Not marked: the two 1 ms Silence items, `0xC308`-`0xC313` (their row quotes the dialogue line with the same bytes) and the nine stubs.
- **Wrong names:** the model described all three as the wrong name, so it caught 0 of 3.
  Whistle named Dog Bark became "very short sharp clipped single dog bark", Busy Freeway named Crowd Cheering became "muffled crowd cheering roar swelling and fading out", and Prop-Engine Fly-By named Jet Fly-by #4 became "low roaring jet turbine pass".
  Those rows were drafted again under their real names.

**Verdict.**
Adopted: the notes and categories, those of the 95 rows as `unsure`.
Gemini Helium's agreement with a name it was given is not a check.

**Lives in.**
[`sound-labels.toml`](../../../research/formats/audio/sound-labels.toml), [`sound-effects.md`](../../../research/formats/audio/sound-effects.md).

## 2026-12-22: later blasts inside three explosions

**Question.**
When do the further blasts noted in `0xC409`, `0xC43F` and `0xC441` start?

**Method.**
At `0b4d71140`: `mise run sound-catalogue -- --game $STUNT_DATA_ROOT/builds/patched --wav-dir build/sound-wav --only 0xC409,0xC43F,0xC441`, then `mise exec -- uv run python work/2026-12/2907_sound-labels-by-ear/envelope.py build/sound-wav`: the RMS about `0x80` of successive 347-sample (25 ms) windows.
A blast's start is read as the window where the envelope jumps again.

**Result.**

| Id | Jumps read as the noted blasts (window start, RMS before to after) |
|---|---|
| `0xC409` | 0.95 s (3 to 25), 1.25 s (5 to 17, then 35 at 1.27 s) |
| `0xC43F` | 0.22 s (20 to 62), 0.95 s (22 to 49) |
| `0xC441` | 1.02 s (4 to 33, up to 65 at 1.10 s) |

The window at 1.35 s of `0xC409` peaks at 44, above the 26 reached after 0.95 s.
`0xC441` before 1.02 s peaks at 51.
`0xC43F` also rises from 0.47 to 0.60 s (27 to 64) and at 1.25 s (10 to 31), which the note does not count as blasts.

**Verdict.**
Adopted: the times in the three notes.

**Lives in.**
[`sound-labels.toml`](../../../research/formats/audio/sound-labels.toml).

## 2026-12-22: Truck Explode is a rising whine

**Question.**
`0xC446`, named Truck Explode, sounds like a rising whine with no blast: is the item read or decoded wrongly?

**Method.**
At `0b4d71140`: `mise exec -- uv run python work/2026-12/2907_sound-labels-by-ear/check_item.py . $STUNT_DATA_ROOT/builds`, on the `unpatched`, `patched` and `patch3` builds.
It decodes type 2 with the delta table read from `stunt_core::sound`, and takes the pitch of each 0.1 s window by autocorrelation.
`mise run sound-catalogue -- --corpus $STUNT_DATA_ROOT/corpus --table other` lists the archive chunks that no shipped item matches.

**Result.**

- The item is the same in all three builds: type 2, 11,215 bytes, SHA-256 starting `6c78719b`.
- It decodes to 20,294 samples (1.46 s at 13,889 Hz), its end marker closing the 11,214 data bytes, with no 8-bit wrap.
- The pitch rises from 158 Hz in the first window to 302 Hz in the last full one, never falling.
- No unmatched archive chunk has the id `0xC446`.
- Of the items either side, `0xC447` Helicopter #1 was approved by ear under its name; `0xC445` Grenade #2 is one of the `unsure` rows.

**Verdict.**
The shipped item holds this sound.
The decode uses the player's rules as our code has them, so it does not test those rules.
Why the item has this name is not known.

**Lives in.**
[`sound-effects.md`](../../../research/formats/audio/sound-effects.md) § Ruled out.

## 2026-12-22: eleven notes the envelope contradicts

**Question.**
Does the loudness envelope of each of the 189 sounds agree with the words of its note that say how loudness changes or how many shots there are?

**Method.**
On the branch of PR 3002 at `f42c5b43c`, WAV previews of every effect as in the entries above; a 24-step loudness bar of each of the 189 was read against its note by the reviewing agent and, separately, twice by a fresh reviewer.
Each mismatch was then measured with `mise exec -- uv run python work/2026-12/2907_sound-labels-by-ear/envelope.py build/sound-wav C412 C419 C422 C42C C50E C50F C510 C513 C514 C52F C53C` (RMS of 25 ms windows).
The readers were agents, so nothing here was heard.

**Result.**

| Id | Note as drafted | Envelope |
|---|---|---|
| `0xC412` | "fading out" | 42 to 52 in the last 0.2 s, against a peak of 58 at 4.37 s |
| `0xC419` | "quickly fading out" | peaks at 35 at 0.62 s and is still 23 at 1.15 s, 0.2 s before the end |
| `0xC422` | "decaying" | rises from 4 to a peak of 103 at 1.45 s, then falls to 8 |
| `0xC42C` | "decaying abruptly" | falls from 82 at 0.20 s to 30 at 1.10 s, with 49 half way |
| `0xC50E` | "sustained steady" | three bursts from 0, 0.80 and 1.35 s, with 6 to 9 between them |
| `0xC50F` | "sustained rapid burst" | bursts from 0, 0.70, 1.15 and 1.52 s, down to 1 or 2 between them |
| `0xC510` | "steady ... burst" | two bursts from 0 and 0.47 s, with 5 to 17 between them |
| `0xC513` | "tapering slightly" | falls from 46 at 0.35 s to 2 at 0.50 s |
| `0xC514` | "fading quickly" | rises from 41 to 69, the last full window at 58 |
| `0xC52F` | "single" | two peaks, 40 at 0.02 s and 34 at 0.07 s, with 15 between them |
| `0xC53C` | "fading slightly at the end" | falls from 24 at 0.95 s to 4 at 1.35 s |

The first reading missed six of the eleven, so other notes may still hold one.
The bar says nothing about timbre, pitch or what makes the sound.

**Verdict.**
Adopted: the eleven notes were reworded to fit the envelope and are `heard = "unsure"` until someone listens again.
`0xC53D` and `0xC53E`, noted as tyre screeches, moved from `sound effect` to `vehicle / machine`, the category of the other three tyre sounds (`0xC41F`, `0xC53C`, `0xC548`).

**Lives in.**
[`sound-labels.toml`](../../../research/formats/audio/sound-labels.toml), [`sound-effects.md`](../../../research/formats/audio/sound-effects.md) § Open questions.
