# Journal: distilling `lod.md`

The dated rounds and superseded results of [`lod.md`](../../../research/playone-exe/lod.md) as of commit `32f8bdf`, moved here verbatim when the note was distilled to current truth.
Only relative link paths changed; a section number in the moved text names the note as it stood at `32f8bdf` (`git show 32f8bdf:research/playone-exe/lod.md`).

## 2026-10-23: per-frame selection from view-space depth

From sections 2.1 and 5 of the note, as it stood at `32f8bdf`:

  A per-frame level-of-detail patch carried `var[view_obj]` and reproduced `0x120A..0x124D`, but it was not adopted (section 5).

* **Per-frame `SP_1NODE` selection from view-space depth.**
  `world.rs` kept both branches of every node whose camera path came within `(threshold at scale 1 + half) / 0.82 + half` (0.82 is the depth-to-distance floor of the 45 degree 4:3 frustum), each branch a transform group gated by `VisibilityCondition::ViewDepth`; `stunt-render` evaluated the gates per frame from the drawn camera's view matrix, with `detail_scale()` reproducing `0x120A..0x124D` at detail `0xFFFF`.
  `DBG_LOD_SCALE` sweep (CTRY / INTRO): lens scale 0.7737 / 0.6838; fixed 0.5 0.7738 / 0.6841; fixed 1.0 0.7737 / 0.6838.
  Against the static rule (0.7733 / 0.6856) CTRY gains at most 0.0005 and INTRO loses 0.0015 to 0.0018, under the 0.002 bound, so the patch was reverted.
  The zoomed INTRO shots moved neither score at four decimals.
  Per frame, more nodes show their stand-in than under the static rule, so either the stand-ins render worse than PLAYONE's or `CX` is not metres at these lenses (the `0x229E` exponent, section 2.2); neither was probed and no pixels were inspected.
  The second was the cause: section 2.2 now reads `CX` as half the depth shifted by `0x229E`, and the gate scored with both is adopted (section 4.1).
  _Found 2026-10-23 at `9db36aa`._

**Lives in** [`lod.md`](../../../research/playone-exe/lod.md) section 5.

## 2026-10-23: the lens sets the field of view

From section 4.3 of the note, as it stood at `32f8bdf` ([the parity log](../../2026-10/parity-log/log.md)):

  Before 2026-11-02 the base was 45° and the formula was `2 × atan(tan(22.5°) / zoom)`.
* **Parity effect (`DBG_LENS_FOV`, one build):** CTRY 0.7733 unchanged; INTRO 0.6856 to 0.7175 (+0.0319), IoU 0.9203 to 0.9501.
  Adopted under the one-film rule.
* **Scorer sensitivity.**
  A first version used the raw zoom `0x7FFF / 0x8000` at the default lens, which draws CTRY at 45.0012° on every frame.
  That 0.003% scale change alone moved CTRY by -0.0028, past the 0.002 bound.
  Any later change to the base projection needs both films rescored, as the 2026-11-02 change to 256 px square pixels was.
  _Source: the [parity log](../../2026-10/parity-log/log.md)._

_Found 2026-10-23 at `63bc0d5`; see the [parity log](../../2026-10/parity-log/log.md)._

**Lives in** [`lod.md`](../../../research/playone-exe/lod.md) section 4.3.

## 2026-11-02: the lens angles at the old 45° base

From section 2.2 of the note, as it stood at `32f8bdf`:

* **Field of view.**
  The renderer's base vertical field of view stands for the default lens, so a lens `L` draws at `2 × atan(tan(base / 2) / zoom(L))`.
  The base was 45° until 2026-11-02 and is now 42.67°, a 256 px focal length on square raster pixels ([`../parity/framing-and-actors.md`](../../../research/parity/drawing/framing-and-actors.md) § 2).
  At the old 45° base this gave 8.8° at 44236, 18.8° at 20480 and 35.3° at 10649.

**Lives in** [`lod.md`](../../../research/playone-exe/lod.md) section 2.2.

## 2026-11-11: why CTRY drew no hill fins

From section 4.2 of the note, as it stood at `32f8bdf` ([#255's journal](../../2026-11/255_sp1node-lens/journal.md#2026-11-11-why-ctry-drew-no-hill-fins)):

`PLAYONE` drew the `OP_TAP` hill fins `0x0402`, `0x0403`, `0x0406` and `0x0407` in `CTRY`'s airfield shot ([`world-scene.md`](../../../research/playone-exe/world-scene.md) section 3).
They stand behind two `SP_1NODE`s: raw `(-128, 0, 3200)`, `ext` 2220, `splitdist` 2176 (`0x0402`–`0x0404`), and raw `(3021, 0, 2173)`, `ext` 2954, `splitdist` 2500 (`0x0405`–`0x0408`).
At tick 287 their view-space depths are 2539 and 3831 m and the thresholds 2175 and 2499, so on our camera path `PLAYONE` can have descended to the fins only if the depth it compares is at least 1.53 times smaller than true depth: halved, as section 2.2 reads it, 1269 and 1915 pass; 2539 and 3831 do not.
The runs that saw them were armed at ticks 290 and 300 (plans `ground-writer` and `ground-tiles`); the halved depth keeps both subtrees on every tick from 270 to 309.
The static rule, from a path distance of 3243 m against 1643, and the per-frame gate without the halving both drew the stand-ins.
The fins are consistent with section 2.2's reading of `CX` and rule out the unhalved one.
`[Supported Inference]`: the runs show the fins were drawn after those ticks, not on which.
Drawn, they still did not show through the hill patches in front of them before #1064's truncated vertices, in ours at ticks 287, 298 and 309 or in the capture at 287 and 309 ([`world-scene-residuals.md`](../../../research/playone-exe/world-scene-residuals.md) section 6.2).

**Lives in** [`lod.md`](../../../research/playone-exe/lod.md) section 4.2.

## 2026-11-11: rescoring the per-frame gate

From sections 4.1 and 5 of the note, as it stood at `32f8bdf` ([#255's journal](../../2026-11/255_sp1node-lens/journal.md#2026-11-11-rescoring-the-per-frame-gate)):

* It replaces a static stand-in rule, adopted 2026-10-23, that chose one branch per film by the camera path's Euclidean distance against the threshold at a fixed scale of 0.5.
  That rule left out the halving and the lens, so the threshold it used was between a quarter and a half of `PLAYONE`'s true-depth threshold at the default lens, and measured on distance rather than depth.
* **Parity effect** (mean SSIM, RTX 4070; the static rule first, as rendered at `1308da0`, which differs from the tables it replaces in `references.toml` by up to 0.0005): `CTRY` 0.8973 to 0.8995, `INTRO` 0.8344 to 0.8404, `LAND` 0.8656 to 0.8654, `BALLOON` 0.8008 to 0.8030, `TRAINTNL` 0.8511 to 0.8518, `BOMB` 0.7998 to 0.8098, `LOCATION` 0.7909 to 0.8068.
  Adopted on the evidence-backed track: no film falls by more than 0.002, and five rise by more than 0.002.
  The gain is in props the static rule had swapped for stand-ins, such as a ship in `LOCATION` that was missing at tick 5292.
  `INTRO` camera 1, at lens 44236, loses on every scored tick it holds, through sub-pixel lines rather than the gate (section 4.4).
  The two per-frame variants without the halving lose (section 5).

_Source: [2026-11-11: rescoring the per-frame gate](../../2026-11/255_sp1node-lens/journal.md#2026-11-11-rescoring-the-per-frame-gate)._

* **The per-frame gate without the halving, rescored 2026-11-11.**
  On one build, against the static rule (`CTRY` 0.8973, `INTRO` 0.8344, `LAND` 0.8656, `BALLOON` 0.8008, `TRAINTNL` 0.8511, `BOMB` 0.7998, `LOCATION` 0.7909): true depth against the mantissa threshold scored 0.8961, 0.8339, 0.8555, 0.8014, 0.8403, 0.7900, 0.7822; depth shifted by `0x229E` alone, the reading [#255](https://github.com/neilsh/stunt-reel/issues/255) proposed, 0.8961, 0.8340, 0.8565, 0.8014, 0.8489, 0.7900, 0.7832.
  Both lose 0.0077 to 0.0101 on `LAND`, `BOMB` and `LOCATION`, and 0.0108 and 0.0022 on `TRAINTNL`, so neither is adopted.
  _Source: [2026-11-11: rescoring the per-frame gate](../../2026-11/255_sp1node-lens/journal.md#2026-11-11-rescoring-the-per-frame-gate)._

**Lives in** [`lod.md`](../../../research/playone-exe/lod.md) sections 4.1 and 5.

## 2026-11-11: what camera 1 loses

From sections 4.4 and 5 of the note, as it stood at `32f8bdf` ([#403's journal](../../2026-11/403_intro-cam1-lod/journal.md#2026-11-11-what-camera-1-loses)):

* With the gate of section 4.1, `INTRO` camera 1 (lens 44236) loses 0.0012 to 0.0023 SSIM on each of its 17 scored ticks against the render before it.
  The difference is about 100 pixels per frame, in one band across the frame: a power line about 437 m away, which the capture draws as two continuous one-pixel cables.
* The gate keeps the line's finest spans, `0x058C`, between pylons `0x05B6`–`0x05B8`: at that depth `CX` is 27 against a span threshold of 61.
  `0x058C` and its stand-in `0x0590` draw only `MOVETO`/`ZLINETO` lines, which `line_polygons` in `sod/vm.rs` turns into ribbons 0.03 m wide.
  Our render draws this shot at a 17.76° field of view over 185 rows, a focal length of about 592 px (`render.json`), so at 437 m a ribbon is about 0.04 px wide and the cables show as scattered dots where the capture shows cables.
* Widened to 0.75 m, about a pixel there, on the line's eight shapes only, all 17 ticks score 0.0023 to 0.0050 above the render before the gate.
  So the loss is lines drawn sub-pixel, which the gate now keeps, the gap [#415](https://github.com/neilsh/stunt-reel/issues/415) tracks; the gate's threshold is not shown to be wrong.
  Which shapes the static rule drew on this line instead was not traced.
  Whether `PLAYONE` draws `0x058C` or `0x0590` here cannot be told from the frames, since both draw two lines.

`[Bounded Observation]` for the scores and pixels, `[Supported Inference]` for the cause.
_Source: [2026-11-11: what camera 1 loses](../../2026-11/403_intro-cam1-lod/journal.md#2026-11-11-what-camera-1-loses)._

* **A wrong gate threshold as the cause of `INTRO` camera 1's loss.**
  The pixels the gate changes there are a far power line's `MOVETO`/`ZLINETO` lines, which our 0.03 m ribbons draw sub-pixel; with 0.75 m ribbons (about a pixel there) on that line's eight shapes all 17 ticks gain (section 4.4).
  `[Supported Inference]`: the static rule's shapes on this line were not traced.
  _Source: [2026-11-11: what camera 1 loses](../../2026-11/403_intro-cam1-lod/journal.md#2026-11-11-what-camera-1-loses)._

**Lives in** [`lod.md`](../../../research/playone-exe/lod.md) sections 4.4 and 5.

## 2026-12-04: which gates keep PLAYONE's split distance

From section 5 of the note, as it stood at `32f8bdf` ([#1738's journal](../1738_modern-far-town/journal.md#2026-12-04-which-gates-keep-playones-split-distance)):

* **Keeping every gate with a missing shape behind it at `PLAYONE`'s split distance, at `--scenery-detail 8`.**
  It left `BOMB`'s town-centre block as squares at tick 1904, 14 of its 39 shapes missing from `BOMB.ALL`, though without the fallback the block draws the same with `BOMB.ALL` as with `SUPERSET.ALL`; the majority rule of section 4.5 is adopted.
  _Source: [2026-12-04: which gates keep `PLAYONE`'s split distance](../1738_modern-far-town/journal.md#2026-12-04-which-gates-keep-playones-split-distance)._

**Lives in** [`lod.md`](../../../research/playone-exe/lod.md) section 5.
