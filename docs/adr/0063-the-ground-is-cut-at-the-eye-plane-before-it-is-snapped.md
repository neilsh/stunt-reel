# The ground is cut at the eye plane before it is snapped

## Status

accepted 2026-12-01 for [#1496](https://github.com/neilsh/stunt-reel/issues/1496): the owner approved the [revised plan](https://github.com/neilsh/stunt-reel/issues/1496#issuecomment-7323151422), decision 2 asking for this ADR, and its sweep adopted the cut ([journal](../../work/2026-12/1496_ground-eye-plane-clip/journal.md#2026-12-01-clip-the-ground-at-the-eye-plane-before-the-snap)).
Amended 2026-12-01 for [#1531](https://github.com/neilsh/stunt-reel/issues/1531): the cut takes the world draw's base and decal lists too ([journal](../../work/2026-12/1531_raised-terrain-eye-plane-clip/journal.md#2026-12-01-cut-the-worlds-base-and-decals-at-the-eye-plane-too)), and `PLAYONE`'s four side planes after the near plane, which the owner chose over the near plane alone ([journal](../../work/2026-12/1531_raised-terrain-eye-plane-clip/journal.md#2026-12-01-cut-at-playones-side-planes-as-well)).
Amended 2026-12-26 for [#3693](https://github.com/neilsh/stunt-reel/issues/3693): the cut takes a game actor that reaches behind the eye too ([journal](../../work/2026-12/3693_actor-eye-cut/journal.md#2026-12-26-cut-a-close-actor-at-the-eye-before-the-snap)); the title's "ground" is where it began.
It narrows [`SPEC.md` § 2.1](../SPEC.md#21-explicit-scope-boundaries--non-goals)'s non-goal of CPU clipping to the near plane and `PLAYONE`'s side planes on the world draw's three lists and on a game actor reaching behind the eye, and leaves [ADR 0059](0059-terrain-takes-its-depth-per-fragment-from-its-own-plane.md) standing, and works inside [ADR 0060](0060-the-static-world-is-streamed-each-frame-not-uploaded.md)'s per-frame stream.

## Context

The Mode 13h look draws each vertex on the pixel `PLAYONE` truncates it to (`playone_vertex` in `mode13h.wgsl`), then the GPU clips.
On an edge from a vertex hundreds of metres ahead to one behind the eye, the far vertex's sub-pixel snap moves it metres sideways, so the segment the GPU clips turns about the near end and the visible edge pivots about the far pixel: `location`'s left shore landed 6 to 14 rows below the capture's in columns 40 and 80 ([spike](../../work/2026-12/1496_ground-eye-plane-clip/journal.md#2026-12-01-spike-which-vertex-moves-the-shore)).
`PLAYONE`'s polygon clipper works in view coordinates before it projects and truncates (`0xC50E`, `0xC6AF`; [`sod-vm-lines-spans.md` §§ 8.13 and 8.14](../../research/playone-exe/sod-vm-spans.md#the-clip-volume-has-no-near-plane)); `[Supported Inference]` that the ground-leaf clipper (`0xBF82`, not read) does too, since the anchor transform projects only an anchor whose outcode is 0 ([`memory-map-main.md`](../../research/playone-exe/memory-map-raster.md)), and the capture's shore lies on the true line.
A vertex shader sees one vertex, not its triangle, and which triangles cross the eye plane changes every frame.
Taking the ground's depth per fragment, as ADR 0059 does for raised terrain, moved no pixel: the error is coverage, not depth.

## Decision

* **Cut on the CPU, in the stream.**
  `WorldStream::restage` (`world_stream.rs`) cuts the world draw's ground, base and decal lists at the GPU's own near plane, `w = near_clip`, before the shader snaps it (`EyeClip`): a triangle crossing the plane becomes the polygon in front of it, fanned into triangles, one wholly behind is dropped, and an outline edge is cut or dropped the same way.
  The world is already copied on the CPU each frame (ADR 0060), so this adds no pass and no buffer.
* **And at `PLAYONE`'s side planes.**
  After the near plane the cut takes the four side planes of `PLAYONE`'s view pyramid, `x' = ±z'` and `y' = ±z'`, 256 pixels from the centre (§ 8.13), on every flat-coloured triangle and edge with a corner outside any of the five planes.
  Crossings on the near plane, a tenth of a metre ahead of the eye, drew `intro` 2432's grass edge ragged, `[Supported Inference]` by tilting each cut triangle's edge a little differently (the mechanism is untested); one on a side plane lies off the view, where `PLAYONE`'s own crossings lie.
  Cutting at the side planes only the triangles that cross the near plane split edges their uncut neighbours keep whole, and the snap opened one-pixel cracks along them (`location` 7536), so every triangle leaving the pyramid is cut.
* **The crossing is a vertex like any other.**
  It lies on the true segment, copies the end in front of the plane but for its position, and is shared, within a slice, by every triangle and edge that cuts that segment; the shader snaps it as it snaps every vertex, by under a pixel, and slides it horizontally, which keeps the ground's ties.
* **Every flat-coloured triangle of the world draw.**
  Terrain, ocean and flat props in the ground list alike; a Gouraud triangle, a line corner and a disc are left to the GPU, since a cut cannot carry their interpolation.
  The sweep scored this against terrain only and chose it (owner's decision 1).
  Raised terrain in the base slice and the world's decals snap the same way, so #1531 cut them too: its sweep chose every flat-coloured triangle of both lists over their class-2 terrain alone.
  The props a walk step draws after a sprite are not cut.
* **An actor that reaches behind the eye.**
  Under the film's camera, once any vertex of a game shape's actor lies behind the near plane, every flat-coloured triangle of it with a corner outside any of the five planes is cut the same way, in eye-relative space, from the decode before its outlines are built (`cut_actor` in `eye_clip.rs`).
  A back face that leaves the view by one side and returns by another also gets the triangles `PLAYONE` fills of it (`back_face.rs`, [#3846](https://github.com/neilsh/stunt-reel/issues/3846)).
  The cut mesh is uploaded for that draw alone, so a model kept for an unchanged pose is never a cut one, and the shadow is drawn from the uncut mesh, whose part behind the eye the ground still takes.
  The edges the cut creates get no outline, and a triangle wholly cut away stays as one degenerate triangle, so that no mesh node or place of the paint order empties.
  Gouraud polygons, lines and discs are left to the GPU, as in the world, and a shape of our own is not cut: it is not snapped.
* **The parity look only.**
  The viewer looks snap nothing (`unsnapped`), so the cut is skipped for them, and for an orthographic view.

## Consequences

`[Bounded Observation]`, lavapipe, one sweep against `main` ([journal](../../work/2026-12/1496_ground-eye-plane-clip/journal.md#2026-12-01-clip-the-ground-at-the-eye-plane-before-the-snap)):

* `location`'s shore lies within one row of the capture at 6469, 6480, 6524, 6535 and 6546 in columns 40 and 80.
* No film mean falls; `location` rises by 0.00056, `land` by 0.00037 and `intro` by 0.00035, film-mean gains within the ±0.002 noise floor; the target range rises by +0.0124 SSIM.
  `intro` 2608 falls by 0.0051 near the edge of a sand strip at the view's bottom right, `[Hypothesis]` a flat prop of the ground list (not traced; the journal).
* `PLAYONE` cuts at the view pyramid's side planes, not a near plane; the renderer cuts at both, since the GPU still needs a near plane, so most of its crossings lie off the view as `PLAYONE`'s do; only geometry the near plane cuts inside the pyramid keeps a crossing on the view.
* Cutting the base and decal lists too ([#1531](https://github.com/neilsh/stunt-reel/issues/1531)), on every reference film: class-2 base triangles cross the eye plane on most rendered frames, the SSIM of 102 of 1,687 scored frames moves, `traintnl` rises by 0.00015 and the other film means are level to four places, within the noise floor; no frame falls by more than 0.005 ([journal](../../work/2026-12/1531_raised-terrain-eye-plane-clip/journal.md#2026-12-01-cut-the-worlds-base-and-decals-at-the-eye-plane-too)).
* The side planes ([#1531](https://github.com/neilsh/stunt-reel/issues/1531)), against the near-plane cut alone: `intro` 2432's grass edge is one row, as in the capture; film means rise on six films (`land` by 0.0009, `ctry` by 0.0007) and `traintnl` falls by 0.0002, within the noise floor; 7 frames fall by more than 0.005, and on `intro` 3103, the one of them inspected, a hill's long ridge edge lies a row off along its length ([journal](../../work/2026-12/1531_raised-terrain-eye-plane-clip/journal.md#2026-12-01-cut-at-playones-side-planes-as-well)).

`[Bounded Observation]`, lavapipe, the actors' cut ([#3693](https://github.com/neilsh/stunt-reel/issues/3693), [journal](../../work/2026-12/3693_actor-eye-cut/journal.md#2026-12-26-cut-a-close-actor-at-the-eye-before-the-snap)): inside `egalloc-egalloc5`'s tunnel the 70 pages of ticks 7150-7920 rise from 0.856 to 0.938 equal palette indices; six reference film means are level or up and `traintnl` falls by 0.0002.

## Considered Options

* **Per-fragment plane depth for flat ground** (the first plan, an amendment to ADR 0059): it moved no pixel.
* **Leave far vertices unsnapped**: it fixes the shore, and at `location` 6535 removes about 1,350 terrain mismatch pixels while adding about 110 ocean ones, but gives up the horizontal slide's ties out there by construction (unmeasured).
* **A compute pass that cuts on the GPU**: the same cut, at the cost of a new pass and buffer, when the CPU already copies the ground each frame.
