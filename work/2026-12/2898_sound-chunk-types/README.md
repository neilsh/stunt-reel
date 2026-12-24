---
title: "Sound chunk types 1 (banked) and 4 (PC speaker) are not decoded"
started: 2026-12-22
issue: 2898
outcome: "Both layouts are recorded and in the schema: type 1 is block-companded PCM, type 4 a list of PC-speaker edge times; Patch #3 has no type-1 player; the decoder is #2954."
---

# Sound chunk types 1 (banked) and 4 (PC speaker) are not decoded

**Question.** What do the type-1 and type-4 sound chunks encode (Q-SND-01, Q-SND-02)?

- **Entries:** [`journal.md`](journal.md).
- **The walk over the chunks:** [`walk_chunks.py`](walk_chunks.py) and its output [`walk.txt`](walk.txt).
- **What changed:** [`sound-chunk.md`](../../../research/formats/audio/sound-chunk.md) § 3.3 and § 3.4, [`sound_chunk.ksy`](../../../research/formats/audio/sound_chunk.ksy) and [`sound.md`](../../../research/playone-exe/sound.md).
