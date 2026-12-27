---
title: "A character's cap in egalloc5 is drawn smaller than the game's and with letters"
started: 2026-12-26
issue: 3695
outcome: "Adopted: under the film's camera, the parity look lowers a frame's near plane when a visible game actor has a referenced vertex closer than 0.1 m inside EyeClip's side planes; egalloc5's 24 cap pages rise from 0.85642 to 0.95010 equal palette indices and all 7 reference films hold +0.0000000."
---

# A character's cap in egalloc5 is drawn smaller than the game's and with letters

In `egalloc-egalloc5` ticks 7404 to 7646 and 7911, the `0.1` m default near plane cuts shape `0x3B14`'s dark red cap peak (`0x13DA`, `w` down to `0.0409` m), exposing the `S I` band behind it (`w` from `0.1007` m).
Lowering the global near plane to `0.04` m regresses five of seven reference films; under the film's camera, lowering a frame's near plane when a visible game actor has a referenced vertex in `(0, near_clip)` inside `EyeClip`'s side planes restores the cap without changing any reference film: [`journal.md`](journal.md), [`truncated-vertices.md` § 2](../../../research/parity/drawing/truncated-vertices.md#2-the-slide-plane), [`sod-vm-spans.md`](../../../research/playone-exe/sod-vm-spans.md#the-clip-volume-has-no-near-plane).
