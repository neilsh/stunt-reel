---
title: "Spike: what breaks if the modern look stops snapping to the 320x200 raster"
started: 2026-12-01
issue: 1477
outcome: "Spike done: unsnapped viewer looks lose the shore on `location` 6464-6550, hide the hill fins and swap two props on `traintnl` 1145; nothing else broke on 17 spans; Hor+ loses nothing to the cull on four spans. Sized in the handoff."
---

# Spike: what breaks if the modern look stops snapping to the 320x200 raster

The modern look reuses the parity look's pixel snapping, so on a large page its geometry steps a Mode 13h pixel at a time and its view stays 4:3.
This spike lists every place it depends on the 320x200 raster, draws it unsnapped on the seven reference films through a throwaway switch ([`unsnap-draft.diff`](unsnap-draft.diff), never on `main`), and reports what breaks; the findings are in [`truncated-vertices.md` § 5](../../../research/parity/drawing/truncated-vertices.md#5-the-viewer-looks-on-unsnapped-vertices) and the runs in the [journal](journal.md).

## Handoff

What broke unsnapped, on the 17 spans looked at: the ocean covers `location`'s shore at 6464 to 6550 (a real loss), the hill fins hide inside their hills on `ctry`, `land` and `location` (by geometry right, and it removes a seam and a strip), and two props swap order along `traintnl` 1145's wall (not judged).
Terrain's per-fragment depth (ADR 0059) changes no region on the 17 spans once nothing slides, and unsnapped discs and spheres change no region either.

A size for the full change, as pieces (each small unless marked; one PR each unless joined):

1. **Unsnapped vertices for the viewer looks**: a flag in `ModernUniform` (the viewer looks alone write it, so the Mode 13h look stays byte-identical) that makes `playone_vertex` and `snap_edges` return their input, `snap_disc` return its input and `sphere_corner` centre on the true centre; `vs_terrain` can then leave its plane zero for those looks, and `modern_surface_point`'s re-intersection becomes optional (`mode13h.wgsl`, `camera.rs`).
   Its tests: the viewer looks' existing decal and terrain tests at the unsnapped setting.
2. **The shore** (small to medium; with 1 or right after it): first confirm `location`'s shore patches lie below sea level, then let terrain win its tie with the ocean in the viewer looks (the ocean drawn in the ground's walk order, or terrain's depth clamped to the ocean's when below it) (`mode13h.wgsl`, `pipeline.rs`).
3. **The fins and `traintnl`'s wall**: an owner's look at the clips decides whether either needs anything; likely nothing.
4. **Hor+ for the viewer looks** (medium, one or two PRs): the projection's aspect, `line_half_ndc.x` and `sky_camera`'s basis from the page's aspect, the page drawn edge to edge instead of #1385's 4:3 letterbox, the diagnostic labels and credits on a raster as wide as the view (`camera.rs`, `renderer/mod.rs`, `letterbox.rs`, `labels.rs`, `credits.rs`); `stunt-core`'s cull bounds may stay as they are (widening them changed no pixel on four spans) or widen for the widest frame a run draws.
   Line widths, `is_back_facing`'s threshold and a block's square stay in Mode 13h pixels as a style.

Hor+: **yes, if** the viewer looks take piece 4; in the code it does not need piece 1 (it widens the raster the snap uses), but only the unsnapped Hor+ view was rendered here.
A view wider than about 2.13:1 (21:9 included) would also meet the sphere's 256-pixel drop.

Next: owner's call on pieces 1 to 4; piece 1 with piece 2's check is the first PR.
