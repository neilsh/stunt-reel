---
title: "Widen the viewer looks to the page (Hor+)"
started: 2026-12-01
issue: 1490
outcome: "the modern and diagnostic looks fill a page or window wider than 4:3 edge to edge (Hor+); the Mode 13h look stayed byte-identical on the seven reference stills at 320x200 and 1280x720"
---

# Widen the viewer looks to the page (Hor+)

The modern and diagnostic looks drew a wide page inside #1385's 4:3 pillarbox; this item widens their view to the page at the same vertical field (Hor+), piece 4 of [#1477's handoff](../1477_modern-unsnapped-spike/README.md#handoff).
The plan is the issue's `## Tentative plan` comment; the evidence is in the [journal](journal.md).

What changed: `Offscreen::widescreen` and `Offscreen::widening`, `CameraController::widen`, `ModernUniform::raster`'s columns, the label image's width, the credits' rectangle and the sphere drop in the viewer looks (`crates/stunt-render`); the current facts are in [`render-a-film.md`](../../../docs/howto/render-a-film.md#render-at-2-or-4) and [`truncated-vertices.md` § 5](../../../research/parity/drawing/truncated-vertices.md#5-the-viewer-looks-on-unsnapped-vertices).
