---
title: "Sound effects and dialogue catalogue: the run"
date: 2026-12-21
issue: 2899
---

# Sound effects and dialogue catalogue: the run

## 2026-12-21: the effect and dialogue catalogue

**Question.**
What is each effect and dialogue sample of the retail game, how long is it, which corpus films cue it, and which corpus sound chunks match no shipped item?

**Method.**
`stuntreel sound-catalogue` (new, `crates/stunt-cli/src/sound_catalogue.rs`) on the patched retail build (`builds/patched`, the `corpus-patched-retail` archive) and the corpus (`corpus-community-films-all` plus the demo and `stuntisl` films):
`mise run sound-catalogue -- --game $STUNT_DATA_ROOT/builds/patched --corpus $STUNT_DATA_ROOT/corpus [--table usage|other]`.
It reads `COMMNSND.SMP`, `SNDFX1.SMP`, `SNDFX2.SMP` and `DIALOG.RES` (`res_regions`), takes names from item 0, decodes types 0 and 2 with `stunt_core::sound::decode_sample` at 13,889 Hz, and hashes each item.
Films are every `.FLM` under the corpus root, deduplicated by SHA-256, walked for `0x9C` events; a film's archive is the `.ALL` of the same stem beside it.
The `other` table is every chunk in `0xBF00`-`0xCFFF` of every `.ALL` (deduplicated by SHA-256, 264 of 276 files) not byte-equal to an item of any sound or music file in the patched `RES\`.
The unpatched build was read with the same command (`--game $STUNT_DATA_ROOT/builds/unpatched`).
Waveform features: an opencode `muse-ember-1.1#medium` session (6 steps, 17,170 input and 3,126 output tokens, run from `build/scratch/snd/` with the WAVs in `wav/` beside it; the brief says 0.1-3 s, the real range is 0.00-4.83 s) wrote [`features.py`](features.py) from [`ember-brief.md`](ember-brief.md) over the 313 decodable items written by `--wav-dir`; [`bursts.py`](bursts.py) (paths set for `build/scratch/snd/wav`) counts the envelope peaks.
`STUNT.EXE` strings: `mise run unlzexe -- $STUNT_DATA_ROOT/builds/patched/STUNT.EXE out.bin`, then `strings`.

**Result.**

- **Items:** 212 effects (32 `COMMNSND.SMP`, 75 `SNDFX1.SMP`, 105 `SNDFX2.SMP`) and 110 dialogue lines; 9 stubs (`0xC402`-`0xC408`, `0xC51C`, `0xC51D`), 313 decoded.
  Durations in [`sounds.csv`](sounds.csv): effects 0.09-4.83 s (the two Silence items 0.00 s), total 286.6 s (37.8 + 121.9 + 126.9), median 1.01 s; dialogue 0.29-4.43 s, 117.0 s; 141 of the 313 peak at 100%; RMS -31.0 to -3.2 dB; DC offset at most 18 steps.
- **Shared bytes:** `0xC308`-`0xC313` equal `0xBF4D`-`0xBF58`; `0xC319 = 0xC439`, `0xC31A = 0xC428`, `0xC31F = 0xC566`, `0xC31E = 0xC52C`, `0xC533 = 0xC534`.
- **Films:** 435 `.FLM` files, 406 distinct films read (`SR71FLM.FLM` is one byte short and was skipped), 400 with `0x9C` cues, 258 with an archive beside them.
  Cues by class: `COMMNSND` ids 4,855 in 322 films (3,253 loop), `SNDFX1`/`SNDFX2` ids 9,300 in 321 (2,198 loop, 170 ids), user-bank ids 5,595 in 186 (436 loop, 1,180 ids), song ids 1,195 in 228 (29 ids), `0xBF` ids none.
  `0xC302`-`0xC307`: 2,936 cues, 2,913 loop, 226 films.
  `0xC31E` Silence: 178 films, 870 cues, 132 loop; `0xC52C`: 59 films, 302 cues.
  51 ids have at least half their cues looping (45 more than half); the only non-stub effect never cued is `0xC532`.
  36 film/id pairs in 21 films name a chunk the film's own archive lacks.
- **Other chunks:** 3,860 groups in 264 distinct archives.
  3,798 type-2 groups on `0xC8__`-`0xCC__` (943, 603, 847, 511 and 894 groups; 240, 192, 248, 248 and 252 ids; 4,167 chunks; 277-65,382 bytes); three 0-byte groups and the two odd `FLASH.ALL` chunks (`0xC802`: `0x20`, `0xC804`: `0xDB`).
  57 type-1 groups (240 chunks): songs 15 ids/66 chunks (`0xC0__`) and 11/36 (`0xC1__`), `0xC31F` 17, and 30 ids/121 chunks of `0xC545`-`0xC56A`.
- **Unpatched build:** 40 items differ from the patched build in bytes (`0xC31F`, `0xC544`-`0xC56A`), all type 1 there and type 2 patched; `0xC542` differs only in name (`Wind #2`).
  31 of the 40 unpatched items are byte-equal to a corpus type-1 chunk.
  The unpatched `RES\` has `MUSIC1.XMA` and `MUSIC2.XMA` only, so the 102 type-1 song chunks cannot be compared.
- **Pilot nicknames:** the 17 names after `I'm not listed` in `STUNT.EXE` (Ace to Vampire) are the 17 names in `DIALOG.RES`'s greeting, `O.K.` and winner lines.
- **Waveform notes:** [`features.csv`](features.csv) (28 columns, 313 rows); the page's shape, band, noisy, tone and burst words come from its `env_*`, `centroid_hz`, `flatness`, `pitch_*` columns and `bursts.py`.
  Ember's `onsets` column was not used: a 40 ms spacing floor made it read 40-60 ms for noisy sounds of every kind.
  Nobody listened to any sample.

**Verdict.**
Adopted: the two pages carry the rows as the task writes them; the category and the waveform words are labelled `[Supported Inference]` and `[Hypothesis]` there.

**Lives in.**
[`sound-effects.md`](../../../research/formats/audio/sound-effects.md), [`sound-dialogue.md`](../../../research/formats/audio/sound-dialogue.md), [`sound-files.md`](../../../research/formats/audio/sound-files.md), [`sound-chunk.md`](../../../research/formats/audio/sound-chunk.md) (Q-SND-01).
