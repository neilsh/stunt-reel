---
title: "Draw the viewer looks on unsnapped vertices"
started: 2026-12-01
issue: 1488
outcome: "The modern and diagnostic looks draw every vertex where it projects (`ModernUniform::raster`); the Mode 13h look is byte-identical on seven stills; `location`'s shore needs no fix, since the unsnapped Mode 13h look matches the capture at five ticks."
---

# Draw the viewer looks on unsnapped vertices

Piece 1 of [#1477's handoff](../1477_modern-unsnapped-spike/README.md#handoff), planned on #1488: a uniform flag only the viewer looks write turns the Mode 13h pixel snapping off for them, so on a large page their edges move a page pixel at a time.
Piece 2, the shore, was dropped on Neil's decision: the unsnapped shore is the one `PLAYONE` draws, and the parity look's overshoot is #1496.
The findings are in [`truncated-vertices.md` § 5](../../../research/parity/drawing/truncated-vertices.md#5-the-viewer-looks-on-unsnapped-vertices) and the runs in the [journal](journal.md).

## Handoff

Done in one PR; nothing is left here.
#1489 (hill fins and `traintnl`'s wall) is judged on this branch's renders, and #1490 (Hor+) starts from it.
