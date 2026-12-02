---
title: "Stop the Mode 13h look over-extending location's shore"
started: 2026-12-01
issue: 1496
outcome: "The world restage cuts the ground list at the eye plane before the shader snaps it (ADR 0063); `location`'s shore lies within one row of the capture at five ticks and no film mean falls."
---

# Stop the Mode 13h look over-extending location's shore

A spike refuted the first plan's cause (the slide's change of depth): a far ground vertex's sub-pixel snap pivots an edge whose other end is behind the eye.
The [revised plan](https://github.com/neilsh/stunt-reel/issues/1496#issuecomment-7323151422) cuts the ground at the eye plane on the CPU first; its sweep adopted the cut on every flat-coloured ground triangle.
The findings are in [`truncated-vertices.md` § 2](../../../research/parity/drawing/truncated-vertices.md#2-the-slide-plane) and [ADR 0063](../../../docs/adr/0063-the-ground-is-cut-at-the-eye-plane-before-it-is-snapped.md), the runs in the [journal](journal.md).

## Handoff

Done in one PR.
Raised terrain and ground decals, which still snap before the GPU clips, are #1531.
