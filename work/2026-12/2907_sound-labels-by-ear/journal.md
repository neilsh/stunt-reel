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
For the last 95 rows, the owner wrote "does all seem correct" and, asked whether they had listened to all 95 and whether to commit, answered "commit".
As a control, one batch carried three wrong sample names that the model was not told about.

**Result.**

- **Rows:** 189 effect rows marked `confirmed`, each with a new note; 9 changed category (`0xC416`, `0xC446`, `0xC508`, `0xC53B`, `0xC53D`, `0xC53E`, `0xC566`, `0xC568`, `0xC56A`).
  Not marked: the two 1 ms Silence items, `0xC308`-`0xC313` (their row quotes the dialogue line with the same bytes) and the nine stubs.
- **Wrong names:** the model described all three as the wrong name, so it caught 0 of 3.
  Whistle named Dog Bark became "very short sharp clipped single dog bark", Busy Freeway named Crowd Cheering became "muffled crowd cheering roar swelling and fading out", and Prop-Engine Fly-By named Jet Fly-by #4 became "low roaring jet turbine pass".
  Those rows were drafted again under their real names before they were approved.

**Verdict.**
Adopted: the approved notes and categories.
Gemini Helium's agreement with a name it was given is not a check.

**Lives in.**
[`sound-labels.toml`](../../../research/formats/audio/sound-labels.toml), [`sound-effects.md`](../../../research/formats/audio/sound-effects.md).

## 2026-12-22: later blasts inside three explosions

**Question.**
When do the further blasts heard in `0xC409`, `0xC43F` and `0xC441` start?

**Method.**
At `0b4d71140`: `mise run sound-catalogue -- --game $STUNT_DATA_ROOT/builds/patched --wav-dir build/sound-wav --only 0xC409,0xC43F,0xC441`, then `mise exec -- uv run python work/2026-12/2907_sound-labels-by-ear/envelope.py build/sound-wav`: the RMS about `0x80` of successive 347-sample (25 ms) windows.
A blast's start is read as the window where the envelope jumps again.

**Result.**

| Id | Jumps read as the heard blasts (window start, RMS before to after) |
|---|---|
| `0xC409` | 0.95 s (3 to 25), 1.25 s (5 to 17, then 35 at 1.27 s) |
| `0xC43F` | 0.22 s (20 to 62), 0.95 s (22 to 49) |
| `0xC441` | 1.02 s (4 to 33, up to 65 at 1.10 s) |

The window at 1.35 s of `0xC409` peaks at 44, above the 26 reached after 0.95 s.
`0xC441` before 1.02 s peaks at 51.
`0xC43F` also rises at 1.25 s (10 to 31), which the note does not count as a blast.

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
- The items either side, `0xC445` Grenade #2 and `0xC447` Helicopter #1, were approved by ear under their names.

**Verdict.**
The shipped item holds this sound.
The decode uses the player's rules as our code has them, so it does not test those rules.
Why the item has this name is not known.

**Lives in.**
[`sound-effects.md`](../../../research/formats/audio/sound-effects.md) § Ruled out.
