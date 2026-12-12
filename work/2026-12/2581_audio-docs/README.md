---
title: "docs(research): give sound and music their own format pages"
started: 2026-12-12
issue: 2581
outcome: "Sound and music have their own pages in research/formats/audio/ (sound chunk, XMIDI, shipped files, song catalogue, song analysis) and playone-exe/sound.md; song lengths corrected to 1/120 s intervals."
---

# docs(research): give sound and music their own format pages

What the repo knew about sound was split over `all.md` § 3.3, `flm.md` § 3.6, `res.md` § 3.4 and `linking.md` § 5, and the analysis of the 29 songs was outside the repo.
Neil agreed the layout on 2026-12-12 ([proposal](https://claude.ai/artifact/Ky9ocNPrZfGVT8YpKbEvcv)), asking also for a page for chords and moods:

- [`research/formats/audio/`](../../../research/formats/audio/): `sound-chunk.md` and `sound_chunk.ksy`, `xmidi.md` and `xmidi.ksy`, `sound-files.md`, `music-tracks.md`, `music-analysis.md`.
- [`research/playone-exe/sound.md`](../../../research/playone-exe/sound.md): how `PLAYONE.EXE` starts and plays a cue.

The evidence is [`journal.md`](journal.md), with the per-song figures in [`songs.csv`](songs.csv).
Re-running the analysis found that XMIDI intervals are 1/120 s, not 1/60 of a quarter note, so the first analysis's lengths, bar numbers and per-bar chords were wrong for every song not at 120 BPM; the note carries the corrected figures.

`all.md`'s Q-ALL-03 (sound pre-caching) became `sound-chunk.md`'s Q-SND-04, narrowed by the 2247 reading that `0x4E99` loads a chunk when its cue starts; Q-ALL-06 and its Ruled out entry moved there too.

Left open: an XMIDI reader in `stunt-core`, which music in the web player needs and which could regenerate the catalogue (filed as a follow-up); the type-1 banked form; type-4 PC-speaker data; the `.ESS` music's rate; which sound setting reads `.XMI`.
