# Per-frame Gouraud polygons are filled by PLAYONE's edge walk

## Status

accepted 2026-12-01 for [#1465](https://github.com/neilsh/stunt-reel/issues/1465), by the adoption rule on the evidence track; the owner agreed the plan on 2026-12-01.
Amended 2026-12-03 for [#1664](https://github.com/neilsh/stunt-reel/issues/1664): the walk decides a walked polygon's coverage as well as its colour (Decision, last bullet but one).
Amended 2026-12-24 for [#3420](https://github.com/neilsh/stunt-reel/issues/3420): a polygon with a clipped corner is filled flat (Decision, "Per-frame shapes, except an actor of our own shape").
Amended 2026-12-25 for [#3619](https://github.com/neilsh/stunt-reel/issues/3619): an actor of our own shape is not walked (Decision, "Per-frame shapes, except an actor of our own shape").
Amends the **No CPU Software Rasterizer** line of [`SPEC.md`](../SPEC.md) § 2.1 as [ADR 0056](0056-sphere-shapes-are-drawn-in-list-order.md) does: within a per-frame shape's Gouraud polygon, other than on an actor of our own shape, the fragment stage replays `PLAYONE`'s span rule instead of interpolating a triangle's corners.

## Context

`PLAYONE` fills a `GVPOLY`/`GVPOLY16` polygon from each vertex's 8.8 shade, `(palette index << 8) | fraction`: the span-table builder `0xCA5D` steps columns and then shades down the polygon's left and right edges, and the filler `0x75DB` steps the shade across each row and writes its high byte ([`terrain-shade.md` § 6](../../research/playone-exe/terrain-shade.md#6-the-filler-writes-an-index-ramp)).
We fanned each polygon into triangles over whole vertex levels and rounded a screen-linear interpolation per fragment.
On ten aircraft frames that left 10,461 actor pixels differing from the capture; #1434 measured the dropped fraction at 2.9% of its 10,463, and an approximate simulation of the walk on BOMB's polygon interiors gave about 15% fewer mismatches than the fan ([`aircraft-shading.md`](../../research/parity/aircraft/aircraft-shading.md)).
[#1278](https://github.com/neilsh/stunt-reel/issues/1278) kept the world's fan and shared vertices: un-welding every world Gouraud polygon would grow the static world, which is streamed each frame ([ADR 0060](0060-the-static-world-is-streamed-each-frame-not-uploaded.md)).

The prototypes and the sweep are in the [work folder's journal](../../work/2026-12/1465_gouraud-edge-walk/journal.md).

## Decision

* **The decoder keeps the 8.8 shade.**
  `vm.rs` gives each `GVPOLY`/`GVPOLY16` corner its 8.8 value (`shade_value`); `tessellate.rs` lists each Gouraud polygon of a shape in `SodModelIr::gouraud`, with its corners in stream order, their values and the index range of its fan.
  A vertex's palette index stays the value's high byte, so a consumer that ignores `gouraud` draws as before.
* **The rule is written once in integers.**
  `stunt_core::sod::gouraud::walk_value` is `0xCA5D`'s two walks and `0x75DB`'s span step; the shader's walk and coverage are tested against it and `walk_covers` on 300 seeded polygons, and a five-corner actor drawn through the whole renderer against them at every pixel it covers (`crates/stunt-render/tests/gpu/gouraud_walk.rs`).
* **Per-frame shapes, except an actor of our own shape.**
  An actor whose shape is one of ours (`SodModelIr::decode` is `None`) is not walked: `PLAYONE` draws no such shape, and on a page larger than 320x200 the walk, with the corner placement on its pixels, broke up marks about one of its pixels wide.
  Its fragments floor its 8.8 shade interpolated in perspective, so that a face reaching behind the eye keeps within its corners' shades ([`truncated-vertices.md` § 3](../../research/parity/drawing/truncated-vertices.md#3-decal-ties-on-world-props)).
  A shape the renderer places per frame (an actor) gets each Gouraud polygon's corners as vertices of their own (`crates/stunt-render/src/gouraud.rs`), numbered in the apex stream's shape word, which a shape's vertices do not otherwise use, and one corner record each in a storage buffer at `@group(3)`.
  The fragment stage projects the polygon's corners to `PLAYONE`'s pixels and walks them (`mode13h.wgsl` `walk_shade`); a polygon with a corner behind the eye, or 256 or more pixels from the view's centre, is one colour throughout, its flat index (`GouraudPolygon::flat`: from the first corner's shade for `GVPOLY16`, the ramp base for `GVPOLY`), as `PLAYONE` fills a polygon it clips ([`terrain-shade.md` § 5](../../research/playone-exe/terrain-shade.md#5-index-composition)).
  The renderer tests every walked actor's corners, where `PLAYONE` flags only those of an object that fails its bounding test (`0x9126..0x914D`, [`sod-animate.md`](../../research/playone-exe/sod-animate.md)); the plan's trial of that exact condition scored the same on the pages it sampled.
  A polygon of more than 16 corners, a corner off the view but within that reach, an orthographic view and a non-finite pixel fall back to the fan's value, as does a clipped polygon with no flat index (a view-facing stand-in model's; a stand-in drawn as an actor is not walked).
  The vertex stage gives a copied corner its 8.8 shade and the fragment stage floors the fan's interpolation of it (screen-linear for a fallback, in perspective for an actor of our own shape), so it still carries the fraction.
* **The walk clips its polygon's coverage** (#1664): where the walk runs, a fragment of a walked polygon, its outline quads' included, outside the rows and inclusive spans `0xCA5D` walks is discarded (`stunt_core::sod::gouraud::walk_covers`, `mode13h.wgsl` `walk_covers`); a polygon that falls back to the fan, a clipped one filled flat, and every flat polygon, keeps the rasteriser's coverage and its outline quads.
* **The world is unchanged**: scenery and the ground keep the fan, whole vertex levels and shared vertices, by #1278's decision.

## Consequences

* On lavapipe the sweep's rule adopts the walk (`target idx +0.0063`, worst target frame −0.0022, no frame down by more than 0.005); mean SSIM over the seven reference films rises from 0.9298 to 0.9306, `balloon` most (+0.0037), and the gain is near the noise floor of 0.002 ([sweep](../../work/2026-12/1465_gouraud-edge-walk/sweeps/gouraud-edge-walk.toml)).
  On the ten aircraft frames the actor mismatches fall from 10,461 to 6,164.
* The lavapipe expected scores are repinned with the change.
* The coverage clip (#1664) took the 229 of 302 over pixels on seven paired aircraft frames that were a walked face's outline quad past its span; on lavapipe it moved mean SSIM over the seven reference films from 0.9599 to 0.9610, every film up and no frame down by more than 0.005 ([sweep](../../work/2026-12/1664_walked-face-clip/sweeps/walked-face-clip.toml), [journal](../../work/2026-12/1664_walked-face-clip/journal.md)).
* A per-frame shape's vertex count grows by its Gouraud polygons' corners; its index count does not.
  The relit shape is rewritten in place when only its shades change, its corner buffer with it.
* A walked fragment costs a loop over its polygon's corners: BOMB's whole parity run took 23.6 s against 22.1 s on lavapipe.
* The modern and diagnostic looks draw per-frame shapes through the same vertex stage without the walk: the modern look shades with the 8.8 value interpolated over the fan, and the diagnostic look rounds it.
* The walk takes the polygon's corners on `PLAYONE`'s view pixels and models none of its clipping (`0xCBA9`, `[0x41C6]`, `[0x2294]`); a polygon with a corner off the view but within 256 pixels of its centre falls back to the fan.
* The bind-group layout gains a fourth group; a draw with no corners binds a buffer of one zeroed corner.

## Considered Options

* **The 8.8 fraction over the fan** (sweep variant 1, #1434's `DBG_SHADE_FRAC`): 2.8% of the actor mismatches, target idx +0.0012.
* **The walk for polygons of four or more corners, the floored 8.8 fan for triangles** (variant 2): target idx +0.0057, short of the whole walk, which moves some of a triangle's pixels too.
* **The walk on the world too**: needs the world's Gouraud polygons un-welded and streamed, against #1278's decision; not measured.
* **A CPU span filler**: excluded by § 2.1.
