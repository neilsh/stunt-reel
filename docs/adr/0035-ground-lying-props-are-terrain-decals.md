# Ground-lying props are terrain decals

## Status

accepted 2026-11-04. Implements the change that
[`world-scene-residuals.md` section 6](../../research/playone-exe/world-scene-residuals.md#6-what-the-renderer-gets-wrong-and-the-change-it-licenses)
licenses, for [#69](https://github.com/neilsh/stunt-reel/issues/69); answers
[#176](https://github.com/neilsh/stunt-reel/issues/176). Applies `[I5]` to a class of props that
the SOD decode does not mark as decals.

amended 2026-11-11 for [#254](https://github.com/neilsh/stunt-reel/issues/254): `SCENERY3.RES`
#1, 2, 5, 6 are `OP_TAP` hill fins, not tiles
([`sod-vm.md` section 5](../../research/playone-exe/sod-vm-tap.md#hill-fins)), so the rule rightly
leaves them out and the open item under Consequences is closed.

superseded in part 2026-11-13 by [ADR 0045](0045-flat-ground-is-painted-in-walk-order.md): geometry
flat on the ground plane `y = base_y` is painted in walk order in its own pass, not routed to
`WORLD_DECAL`. The **Rule** and **Snap** below stand, and **Route** still holds off that plane. The
"back to front" of the Context below is a fixed walk order: `SP_2NODE` does not swap its children
on the eye's side.

amended 2026-11-22 for [#966](https://github.com/neilsh/stunt-reel/issues/966): a flat prop that is
not ground-lying but lies on an earlier flat prop (every vertex on its triangles, within 10 cm,
inside its plan box) is a decal of that prop, snapped onto it and routed as above, so it is drawn
after it as `PLAYONE`'s walk paints it. `LOCATION`'s castle green strip on its moat, 75 m up,
was an exact tie the depth compare settled differently on the GPU and lavapipe
([`world-scene-ground-pass.md` section 6.9](../../research/playone-exe/world-scene-ground-pass.md#69-locations-castle-moat-and-the-green-strip-on-it)).
It is the prop counterpart of [`world-scene-residuals.md` section 6.5](../../research/playone-exe/world-scene-residuals.md#65-a-later-leaf-lies-over-an-earlier-one-on-the-same-plane)'s patch overlays. It takes the earlier prop in
our placement order as the one painted first, which holds where the two leaves part at an
`SP_2NODE`, not an eye-dependent `SP_XPLANE` or `SP_ZPLANE` order (`world-scene-ground-pass.md` open question 4).

## Context

`PLAYONE.EXE` has no depth buffer. It walks the scenery tree back to front, so a scenery tile laid
on the ground is painted after the ground leaf under it and always covers it. Our renderer has a
depth buffer, and the tiles tie the terrain exactly: measured against the `MAP.BIN` triangle under
each vertex, the 16 airfield and sand tiles sit within 8 mm of it, most within 1 mm
([`world-scene-residuals.md` section 6.1](../../research/playone-exe/world-scene-residuals.md#61-how-far-the-tiles-sit-from-the-terrain)).
The tile quads and the fan triangles of the patch are different triangulations of one plane, so
their depths differ by rounding and the terrain wins about half the pixels. The base pass draws
them all with `Less`, so the tile shows only where it happens to round in front. On the pixels the
render draws as terrain, 71% (`CTRY`) and 54% (`INTRO`) are the wrong colour.

Two candidates that need no change to the world were measured and kept as probes: sinking the
terrain by a constant (0.8649 / 0.7971 SSIM on `CTRY` / `INTRO`) and a third pipeline drawing the
terrain with a positive slope-scale bias (0.8640 / 0.7943).

## Decision

`build_world_ir` classifies each placed prop and treats a ground-lying one as a decal of the
terrain:

* **Rule.** A prop is ground-lying when its shape is flat (every vertex within 5 cm of one
  height), at least one vertex has terrain below it, and every vertex that does is within 10 cm of
  it. The data separate the groups widely: the largest offset of anything picked is 3.2 cm, the
  smallest of a flat prop left out is 22 cm.
* **Snap.** Each vertex over terrain takes the height of the terrain triangle at its `x, z`
  (the triangle nearest in height where patches overlap in plan). The tile then ties its patch in
  plane and depth instead of rounding either way.
* **Route.** Every mesh of a ground-lying prop goes to the `WORLD_DECAL` node, which the renderer
  draws after the base pass under `[I5]` (`LessEqual`, negative bias; under reversed depth since
  [ADR 0054](0054-depth-is-reversed-and-infinite.md), `GreaterEqual`, positive bias). The terrain
  is not moved.
  Terrain nearer the camera still hides a decal, because the decal pass keeps the depth test.

## Consequences

* `CTRY` 0.8298 to 0.8645 and `INTRO` 0.7745 to 0.7973 SSIM, mask IoU unchanged, no `CTRY` tick
  down by more than 0.002 and two `INTRO` ticks (1086 and 1317). It matches the terrain sink within
  0.0004 without that candidate range limit (a constant that shrinks as a fraction of the depth step
  the further the camera is) and without moving any mountain leaf. Ticks 2918-2973, which the biased
  terrain pass lost, are unchanged. At `INTRO` tick 1086 a decal now covers pixels that a base-pass
  prop won; that prop is not identified (open question 3 of
  [`world-scene-residuals.md`](../../research/playone-exe/world-scene-residuals.md#open-questions)).
* The rule also takes flat markings and patches that lie on the ground (`0x03BE..0x03C3`, `0x064A`,
  `INTRO` `0x05CB..0x05D7` and others), which is the same kind of object. Flat props that hover
  (`INTRO` `0x0790..0x07B4`, 2 m up) stay in the base pass.
* Cost: one terrain-triangle scan per vertex of each flat instance when the world is built, nothing
  per frame.
* Depth precision: `Depth24Plus` with the existing bias held at 1, 1.5, 2, 4 and 8 km at a grazing
  angle in the renderer tests, for tiles snapped as above. Reversed-Z with `Depth32Float` was not
  adopted because nothing needed it; revisit it if a tile on a patch whose corners are not coplanar
  flickers far away. [ADR 0054](0054-depth-is-reversed-and-infinite.md) has since reversed depth,
  kept in `Depth24Plus`, for lavapipe and GPU agreement (#637).
* Open: `SCENERY3.RES` #1, 2, 5, 6 are not flat in our decode and are not covered (then an open question; now
  [`world-scene-residuals.md` § Ruled out](../../research/playone-exe/world-scene-residuals.md#ruled-out)).
  Closed 2026-11-11: they are hill fins, not tiles (see Status).

## Considered Options

* **Sink the terrain by 5 cm.** Same score, but it moves every polygon, was not checked far from
  the camera, and loses `INTRO` tick 1086 as the prototype does.
* **Bias the terrain pass.** Loses 37 `INTRO` ticks, ticks 2918-2973 by up to 0.04.
* **Draw all terrain first without depth writes.** Would lose the occlusion of a prop by a nearer
  mountain leaf.
