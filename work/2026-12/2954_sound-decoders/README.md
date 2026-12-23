---
title: "Decode sound chunk types 1 (banked) and 4 (PC speaker) in stunt_core::sound"
started: 2026-12-22
issue: 2954
outcome: "stunt_core::sound decodes types 1 and 4; all 244 corpus type-1 chunks match the #2898 walk byte for byte and have the sample count of the patched item of their id."
---

# Decode sound chunk types 1 (banked) and 4 (PC speaker) in stunt_core::sound

**Question.** Play the type-1 and type-4 chunks that `decode_sample` returned `None` for.

- **Entries:** [`journal.md`](journal.md).
- **What changed:** [`sound.rs`](../../../crates/stunt-core/src/sound.rs) and [`sound-chunk.md`](../../../research/formats/audio/sound-chunk.md) § 3.3.
