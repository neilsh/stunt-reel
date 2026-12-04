---
title: "Modern look: hairline anti-aliased OP_ZLINETO lines at high resolution"
started: 2026-12-04
issue: 1699
outcome: "control: modern-look lines were already one Mode 13h pixel scaled to the page (#1474's FXAA smooths them); a GPU test pins it at 1280x960 and 3840x2160, the how-to says so, and a census finds ZLINETO in 1,222 of 2,516 stock shapes, 558 of them drawn in some vault film; no shader change"
---

# Modern look: hairline anti-aliased OP_ZLINETO lines at high resolution

Whether the modern look's `OP_ZLINETO` lines thin to hairs on a large page, which stock shapes have lines, and what FXAA does to them.
They do not: a line is one Mode 13h pixel scaled to the page, as [`render-the-modern-look.md` § Geometry](../../../docs/howto/render-the-modern-look.md#geometry) now says; the [journal](journal.md) holds the census and the comparison picture.
