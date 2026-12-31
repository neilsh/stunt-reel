---
summary: "`OP_ANIMATE` (`0x01F8`) blits frame `(count × bank word) >> 16` of its image table as a square centred on a projected point; selector `0x16` is the slot's animate word, `0x10` the clock."
sidebar_label: "OP_ANIMATE resource-draw"
---
# `PLAYONE.EXE`: `OP_ANIMATE` Resource-Draw Semantics

* **Binary**: `PLAYONE.EXE`, the unpatched load image (`build/re/playone.img` in the data root).
* **Method**: Static disassembly with `mise run re-tool -- disasm`, `mise run re-tool -- xref` and `mise run re-tool -- vm-handler`; corpus cross-check against the data root's `.ALL` archives and loose `.BIN` models, and the slot keys of `CTRY.FLM` and `INTRO.FLM`.
* **Scope**: `OP_ANIMATE` (`0x01F8`) dispatch, operands, frame selection, the slot word that drives it, and the blit.
* **Anchor**: `# [FMT-SOD-ANIMATE]`, `# [MEM-SOD-VM]`

Image offsets below are the unpatched load image's; the notebook offsets of the first session are the VM segment's (`CS:0x3AAC` is image `0xA9DC`).
A breakpoint on the handler in the first session never stopped; the live observations below are #1566's DOSBox-X trace of `INTRO`, Patch #3.

---

## 1. Dispatch and Operands

`[Established]`, static.
Dispatch slot `0x01F8` (image `0x843E`) jumps to the handler at image `0xA9DC`.
Its operands:

```text
OP_ANIMATE (0x01F8)
  vertex_reg_off : u16          byte offset into the 12-byte register arena
  size           : u16          side of the drawn square, in shape units
  selector       : u16          byte offset into the angle bank at work:0x810E
  resource_count : u16
  resource_ids   : u16[resource_count]
```

While the shadow mode `work:0x806C` is set, or the register's flag byte (`+0x0A`) is set, the handler skips the operands and runs the next opcode; it always consumes `4 + resource_count` words, so the walk continues after the table either way.

**The register flag.**
`[Established]`, static.
The flag is the clip outcode the projector at `[work:0x8082]` stores for each register it projects.
The clipping projector (`0x1AFA`, image `0x9D3A`) sets bit 0 when the depth `z + work:0x8088` is at most 0, bits 1 and 2 when `x >= z` or `x < -z`, and bits 3 and 4 likewise for `y`; the other (`0x1AB1`, image `0x9CF1`) stores 0.
The object-entry routine `0x9100` selects the clipping one (`0x9167`) unless a bounding test (`0x9126..0x914D`) passes.
`OP_SPHERE` reads the same flag ([`sod-vm-screen-shapes.md`](sod-vm-screen-shapes.md#op_sphere-the-screen-disc)).
With the view matrix lens-zoomed ([`lod.md`](lod.md) § 2.2), `|x| < z` is 256 raster pixels from the screen centre, so, in the clipping path, the test skips a sprite whose centre is more than 256 pixels off-centre or behind the eye (the compare adds the origin words `0x8084`/`0x8086` to `x` and `y` first; an object whose depth less its bounding extent is at least `0x200` takes the zero-flag path with no `x`/`y` test, `0x9126..0x9130`); that the register was projected first is `[Supported Inference]` from the handler reading `+6` and `+8` as the screen point.

_Source: [what picks the OP_ANIMATE frame](../../work/2026-11/222_op-animate/journal.md#2026-11-11-what-picks-the-op_animate-frame)._

---

## 2. Frame Selection

`[Established]`, static.
The handler reads `[selector − 0x7EF2]`, which is `work:0x810E + selector`: the same word bank `ROTX`, `ROTY` and `ROTZ` read ([`sod-vm-generators.md`](sod-vm-generators.md#model-frame-cube-corners-and-op_vectors)).
The frame is `resource_ids[(resource_count × word) >> 16]` (`mul` at `0xAA13`, the product's high word as the index), so the word sweeps the table once per 65,536.

| Selector | Bank word | Written by | Value |
|---|---|---|---|
| `0x16` | `work:0x8124` | `0x1D66`, on every actor draw | The slot record's `+0x16`: the `.FLM` `animate` word, interpolated (below) |
| `0x10` | `work:0x811E` | `0x1DCA`, in the frame step | `[0x4888 + 0x0E] << 12`: the film clock `DS:0x4896` times 4,096, one sweep every 16 ticks |
| `0x12`, `0x14`, `0x18`, `0x1A` | `work:0x8120`..`0x8128` | `0x1D96`, in the frame step | Var 10's change over the frame, the previous frame's var 10, and `±var 12` ([`angle-bank.md`](angle-bank.md)) |

The frame step that writes `0x811E` is `0x0F4A`, which `0x4A2F` calls with `BX = 0x4888` ([`lod.md`](lod.md) § 2.1), so `[BX + 0x0E]` there is the active film clock.

**The slot record.**
`0x39AE` snapshots each slot as 12 words: the flag byte at `+1` (`SIF_MOVES` `0x08`, `SIF_ROTATES` `0x10`, `SIF_ANIMATES` `0x20`), position `+0x04..+0x0F`, angles `+0x10..+0x14` and the animate word at `+0x16`.
Each frame `0x3E6C` interpolates the slot between its start (`[di + 0x32]`) and end (`[di + 0x34]`) records by `frac = DS:0x22E0`.
For the animate word (`0x3EF8..0x3F13`, while `SIF_ANIMATES` is set) it is `start + ((end − start) × frac) >> 16` taken unsigned: when `end < start` the subtraction borrows and the result is corrected by `frac`, so the value falls straight from `start` to `end` and never wraps through 0.

**Corpus use.**
`[Bounded Observation]`; a census of every operand set of the corpus's unique models (92: selector `0x10` 72, `0` 12, `0x16` 8) found no use of `0x12`, `0x14`, `0x18` or `0x1A`, and every set with selector `0` has one frame.
The multi-frame tables use `0x16` (shapes `0x0105`–`0x010C` and `EXP1.BIN`–`EXP8.BIN`, 12 frames each) or `0x10` (`0x3A80`/`SMOKE.BIN`, 4 frames; `0x7E49`, 8 frames).
`SMOKE.BIN` is eleven such sprites in a column up the shape's axis, each sweeping cels `0x1F11` to `0x1F14` from its own one of the four, sized 600 at the foot to 3,600 in the middle and 600 at the top (the macro's sizes; `[Established]`, static, from the shipped bytes and `SMOKE.SOD`).
_Source: [Smoke column styles recorded](../../work/2026-12/1749_smoke-particles/journal.md#2026-12-05-smoke-column-styles-recorded)._
The single-frame ones (`MINE`, `DAVEFIRE`, the Death Star, the `MAC` logos, the `0x7Cxx` and `0x7E22`/`0x7E26` shapes) use `0x10` or `0`; with one frame the word does not matter.
`CTRY.FLM` keys its explosion slot (11, shape `0x0107`) at 0, 24576, 47104 and 4096 over ticks 851–885, and `CTRY.ALL` holds only frames `0x1F02`, `0x1F06` and `0x1F07` of the twelve: values the interpolated sweep passes through, not the keys themselves (`[Supported Inference]`, one film).

**Against the capture.**
`[Bounded Observation]`, two pages of `INTRO` on lavapipe.
At page 2740 slot 16 (shape `0x0107`, re-created with `SIF_ANIMATES` in the slice that keys 4096) falls from 51200 at tick 2736 to 4096 at 2744; at the paired state, 2738, the word is 39424 and the frame `(12 × 39424) >> 16` = 7, cel `0x1F08`, which the capture draws (97.3% of its opaque pixels on the capture's indices when stretched as `0x7DE6` does); a fall that wrapped up through 65536 would give frame 10.
That is § 2's reading of `0x3EF8..0x3F13`: the fall does not wrap, and the re-create at the slice's end does not reset the word to 0, which would give frame 0.
At page 1508 slot 12 (shape `0x0106`) rises from 43008 to 63488 and the capture draws cel `0x1F09`, frame 8, as our render does at the paired tick.
Live, on 20 draws at 18 slot clocks of `INTRO` (1487 to 1516, 2716 to 2741), `work:0x8124` at the draw is the slot record's `+0x16`, the keys interpolated at the slot pass's clock `DS:0x489A` by the fraction `0x22E0` that clock gives in its slice; the drawn id is the frame our render picks at that clock, and the view eye `DS:0x2A68` is ours there to 0.2 mm; the explosions do not move, so their squares move by the camera alone, at the word's clock: the cel does not lag the square (`[Bounded Observation]`, one film).
_Source: [PLAYONE's explosion square is its own view's](../../work/2026-12/1566_explosion-square-trace/journal.md#2026-12-02-playones-explosion-square-is-its-own-views-at-a-slot-clock-with-no-lag)._
_Source: [the paired render draws the capture's cel](../../work/2026-12/1548_intro-2740-explosion-cel/journal.md#2026-12-02-the-paired-render-draws-the-captures-cel-the-square-is-about-a-tick-later)._

_Source: [what picks the OP_ANIMATE frame](../../work/2026-11/222_op-animate/journal.md#2026-11-11-what-picks-the-op_animate-frame)._

**The game explosion cels' colours.**
In `BOMB.ALL`'s cels `0x1F01`-`0x1F09` (raw, 64×50), palette entries `216` (240,136,0), `217` (252,184,0), `218` (252,228,0) and `219` (252,244,236) are 60-69% of each cel's opaque pixels; the white `219` is 22-28% of the early cels and 4% of `0x1F09`.
The rest are greys (14-29%, more on the early cels), a tan range (entries 74-91, up to 25% in the last two) and a pale blue (entries 236/237, up to 6%, in `0x1F01`).
The open-model path tints its stand-in cels along `216`-`219`, dark to bright (`FIRE_RAMP` in `open_model_cels.rs`), so the fireball reads yellow-white; it adds no grey or tan (`[Bounded Observation]`: one film's archive, a visual match, not pixel parity).
_Source: [per-cel counts and method on #2029](https://github.com/neilsh/stunt-reel/issues/2029#issuecomment-7524687122); no journal._

**Where an explosion slot stands.**
`[Bounded Observation]`, two films, from the `.FLM` slots alone.
In `INTRO`, slot 10 draws shape `0x7F04` moving +x at about 0.06 m a tick until tick 2691, and from 2692 to 2723 draws the explosion `0x0106`, standing still a step further on; slot 16 (`0x0107`, 2710 to 2743) stands at the same point, so what blows up is the slot's own earlier shape, which no slot draws once the explosion starts.
The other slots within 3 m of that point at 2730 are two `0x0101` shapes at rest, 1.44 m and 2.06 m off, and the truck `0x4150` (slot 12), drawn with a camera `0x3A26` (slot 14) on it, about 2.1 m and 2.3 m off and moving +x at about 2.9 m/s, driving past.
In `CTRY`, the explosion slot 11 (`0x0107`, 851 to 884) stands exactly on slot 0 (`0x7F37`), at rest from 840 to 890.
_Source: [The INTRO check](../../work/2026-12/1741_modern-particles-production/journal.md#2026-12-04-particle-explosions-in-production)._

---

## 3. The Draw

`[Established]`, static.

* **Size.**
  `(size × work:0x8070) >> 8`, the 32-bit product shifted by the byte moves at `0xA9FC`, divided by the register's depth plus `work:0x8088`.
  A size of 0 pixels draws nothing.
  `OP_SPHERE`'s screen radius is the same expression ([`sod-vm-screen-shapes.md`](sod-vm-screen-shapes.md#op_sphere-the-screen-disc)), so a sprite of size `p` is as wide on screen as a sphere of radius `p` is in radius.
  Live, it is ours less 0.04 to 0.86 px on 18 of 20 `INTRO` draws and 0.05 and 0.08 px more on two, never larger by a pixel, as the truncating `div` gives; what makes the two larger is unmeasured (`[Bounded Observation]`).
* **Placement.**
  The handler passes the projected point (`+6`, `+8`), the size and the chosen id to `0x8073`, which looks the id up in the resource cache (`0x4C41`), puts the top-left corner at the point less `size >> 1` on both axes (`0x807E..0x8086`), and calls the blitter through `DS:0x2260` (`0x7DE6`).
  On the explosions' shapes the register is 0, `(0, 0, 0)`, so the point is the projected origin, `160 + trunc(256 x / z)` and `92 + trunc(256 y / z)` of `work:0x8084..0x8088`, truncated toward the view centre (all 20 `INTRO` draws, `[Bounded Observation]`).
* **Blit.**
  `0x7DE6` stretches the image to a square `size` pixels on a side, stepping the source by `width / size` and `height / size` in 16.16, clips it to the view rectangle `[0x2294..0x229A]`, and stores every non-zero byte; index 0 is transparent.
  The step's fraction starts at 0 (`[cs:0x7FD0]` cleared at `0x7DFB`, `[cs:0x7FCE]` at `0x7E62`) unless the square is clipped at the top or left, where it starts at the fraction of the clipped rows' or columns' steps, so destination pixel `j` shows source pixel `trunc(j × step)`, where a raster sampling at pixel centres shows `trunc((j + ½) × width / size)`.
  There is no depth test: the sprite lands in the object's place in the painter's order.
* **Image layout.**
  The cache allocates two bytes more than a chunk (`0x4CD3`) and sets `DI = 2` before its read (`0x4CE0`); the blitter reads width at `es:2`, height at `es:4` and the first pixel at `es:8`.
  So a frame is `width`, `height`, an encoding word, then `width × height` pixels from chunk byte 6 (`[Supported Inference]` that `0x024B` is the read, from the width and height the blitter finds at `es:2` and `es:4`).
  `0x7DE6` ignores the encoding word, which sends the unscaled draw (`0x7C2E`) to span-coded rows when non-zero ([`spr.md`](../formats/auxiliary/spr.md) § 2).
  All 2,815 frame chunks the corpus's tables name and its archives hold (144 named frames are absent) are `width × height + 6` bytes with a zero encoding word and zero last two pixels (`[Bounded Observation]`; other raw images end in non-zero pixels, so this is not a trailer); the layout is [`spr.ksy`](../formats/auxiliary/spr.ksy).

_Source: [what picks the OP_ANIMATE frame](../../work/2026-11/222_op-animate/journal.md#2026-11-11-what-picks-the-op_animate-frame)._
_Source: [PLAYONE's explosion square is its own view's](../../work/2026-12/1566_explosion-square-trace/journal.md#2026-12-02-playones-explosion-square-is-its-own-views-at-a-slot-clock-with-no-lag)._

---

## 4. Rust Mapping

* `sod/vm.rs` runs `OP_ANIMATE`: each one becomes a `ShapeSprite` on the shape (anchor and size in metres through the shape's scale, the selector and the id table).
  Its census skip entry is gone.
* `flm/interpolate/mod.rs` interpolates the animate word, joint slot 0 of `ActorTransform::joint_angles_bam`, as `0x3EFE` does, but without its `SIF_ANIMATES` (`0x20`) test: a record without slot 0 reads as 0.
* `scene/frame.rs` picks each sprite's frame from the word `angle_bank(..).word(selector)` reads (`scene/bank.rs`; the words are in [`angle-bank.md`](angle-bank.md)) and `scene/sprite.rs` places it at its anchor taken through the actor's world matrix; a frame the archive lacks is not drawn.
  Images are read from the `.ALL` chunks or `RES` items the tables name (`sprite.rs`); `sprite.rs` decodes a span-coded image, which `0x7DE6` would read as raw rows, but no frame the corpus's tables name that its archives hold is span-coded (§ 3).
* `stunt-render` draws each sprite as a camera-facing square, one quad per run of equal pixels, in its actor's layer, with no shadow draw.
  In the parity look the square is the blit's (`RasterSquare` in `scene_renderer.rs`): its side the floor of the projected size, its corner the centre's projection truncated toward the view centre less half the side, drawn half a pixel right of and below that corner so each pixel centre samples the texel `trunc(j × step)` gives (§ 3); the size comes from our perspective divide, not `PLAYONE`'s fixed-point formula.
  The draw's uniform marks a blitted image, so the shader leaves its run quads where they project: the polygon vertex snap (`playone_vertex`, the register projectors' truncation) had moved every corner toward the view centre and lost 1 to 3% of the covered pixels, 2 of 208 columns at `INTRO` 1508 (`[Bounded Observation]`, four frames of two films).
  Unsnapping it raised `INTRO` 0.9599 to 0.9601 and `BOMB` 0.9674 to 0.9675, and the blit's square on top of it `INTRO` to 0.9610 and `CTRY` and `BOMB` by 0.0002, `intro:2729` 0.849 to 0.971 (evidence-backed, adopted; one run each on lavapipe).
  _Source: [the raster snaps the run quads](../../work/2026-12/1683_explosion-square-size/journal.md#2026-12-03-the-raster-snaps-the-sprites-run-quads-like-polygon-vertices); [every sprite's run quads projected without the vertex snap](../../work/2026-12/1683_explosion-square-size/journal.md#2026-12-03-every-sprites-run-quads-projected-without-the-vertex-snap); [#1569's integer square and the blit's phase, on the unsnapped sprite](../../work/2026-12/1683_explosion-square-size/journal.md#2026-12-03-1569s-integer-square-and-the-blits-phase-on-the-unsnapped-sprite)._
  Against `PLAYONE` at the same slot clock (§ 3), on 20 `INTRO` draws, measured against our exact quad before #1683 drew the blit's square, the square sits 0.16 to 2.67 px left and 0.18 to 2.65 px up of ours at 1487 to 1516, and from 1.16 left to 1.39 right and 0.45 to 2.76 up at 2716 to 2741 (`[Bounded Observation]`, one film).
  Most of it is the view: `PLAYONE`'s `0x80C0` turns from ours by -0.3 to +12.7 BAM in yaw and -1.0 to +14.2 in pitch, mostly the low 4 bits its 12-bit angle lookup clears ([#1553](https://github.com/neilsh/stunt-reel/issues/1553); about 1 BAM, nearly always one way, is unexplained), and `INTRO`'s zoomed lens makes each BAM 0.13 px; the point truncated toward the view centre, the half row (centre 92 against our 92.5) and the truncated size do the rest; our render draws that rounding on its own view (above).
  On the explosion's path that offset from the exact quad is where our square is a tick later, which is what #1548's fit saw.
  _Source: [PLAYONE's explosion square is its own view's](../../work/2026-12/1566_explosion-square-trace/journal.md#2026-12-02-playones-explosion-square-is-its-own-views-at-a-slot-clock-with-no-lag)._
* `scene/frame.rs` gives each sprite the drawn props the scenery walk puts after its slot's entry (`SpriteDraw::after`, from `PlacementRecords::slot_order`, [`scene-walk-actors.md`](scene-walk-actors.md) § 4).
  `stunt-render` draws such a sprite after the depth-tested world, with no depth test or write, then those props again from their own runs of the world mesh (`MeshSpans`), depth-tested, and the actors the walk puts after it (under the film's camera in the Mode 13h and Modern looks, [ADR 0081](../../docs/adr/0081-actors-are-painted-over-each-other-in-the-scenery-walks-order.md), [ADR 0085](../../docs/adr/0085-the-modern-look-paints-actors-in-the-games-order.md)) or else those whose slots lie nearer the eye along the view axis than its own slot (`ActorDraw::position`, not the model matrix's origin, [`scene-walk-actors.md`](scene-walk-actors.md) § 6); the world's main draw leaves those props out, and the world stays depth-tested otherwise.
  Under the film's camera in the Mode 13h and Modern looks two placed sprites go by their places in the painted order; ties, and every other frame, go the one with more props after it first, then the one whose centre is farther from the eye.
  A prop goes after as many of them as the walk puts it after; the props-then-distance order is the walk's when the sprites' sets of props after them nest, as for sprites of one slot, and an approximation of it for sprites of different slots, which the sweeps did not test.
  In a frame with a giant ground shadow, the props count comes first and a sprite the walk puts before the last such shadow goes right after it, over the props walked between ([`actor-shadow.md` § 8](actor-shadow.md#8-what-a-wide-shadow-covers)).
  A sprite the walk gives no place (in the Mode 13h and Modern looks under the film's camera, that of an actor without a place too), or one whose props cannot be cut from the world draw's slices (`split` in `scene_renderer.rs`), is depth-tested as before.
* The § 1 clip flag is applied by `stunt-render`, not `vm.rs`: in the parity look under a perspective camera, `RasterSquare::snap` draws no sprite whose centre is at or behind the eye plane, or 256 or more raster pixels from the view centre on either axis.
  The viewer looks and parallel views keep every sprite.
  `britain-bob1` pages 198 and 199, an explosion 0.33 m in front of the eye and far off to one side, went from 12% and 15% index agreement to 95% each (evidence-backed, adopted on community films, as no reference film moved; one run on lavapipe).
  Ours tests every sprite, where `PLAYONE` tests only on the § 1 clipping path.
  It takes the other path only when the object's view depth word `work:0x8088`, lens-shifted, is at least its bounding size (`0x9124..0x912B`).
  `0x9100` shifts that size and the sprite's size scale `work:0x8070` by the same count (`0x911F..0x9124`).
  Of 3,432 distinct shapes in the `.ALL` archives of a cloud data root, 20 draw sprites, each with a bounding size at least 1.74 times its largest sprite, so on that path a sprite at the object's origin is at most 74 px wide at any lens, and one centred 256 px off does not reach the view; sprites anchored away from the origin were not bounded (`[Bounded Observation]`, one census).
  _Source: [the sprite clip flag](../../work/2026-12/3398_sprite-clip-flag/journal.md#2026-12-24-the-sprite-clip-flag)._
* The `SIF_ANIMATES` test (`0x3EF8`) needs no code: the slot player reads `animate` only from a slot with the flag and holds the word otherwise, as the record does.
  The held word is the last key's; `PLAYONE`'s record may hold the last interpolated step instead (`[Hypothesis]`: the `0x39AE` snapshot was not read for it).

Drawing it raised `INTRO` from 0.8344 to 0.8357 and `CTRY` from 0.8973 to 0.8974 (evidence-backed, adopted; one run on one GPU; the other five reference films did not fall).
_Source: [2026-11-11: drawing the OP_ANIMATE sprite](../../work/2026-11/222_op-animate/journal.md#2026-11-11-drawing-the-op_animate-sprite)._

_Source: [drawing the OP_ANIMATE sprite](../../work/2026-11/222_op-animate/journal.md#2026-11-11-drawing-the-op_animate-sprite)._

Drawing it at its place in the walk raised `CTRY`, `INTRO` and `BOMB` and put the `CTRY` tick 871 explosion over the tower and under the foreground hill, as in the capture (evidence-backed, adopted; one run on lavapipe; the other four reference films did not move).
_Source: [sprites drawn at their place in the partition order](../../work/2026-11/737_sprite-partition-order/journal.md#2026-11-20-sprites-drawn-at-their-place-in-the-partition-order)._
Drawing the nearer actors after it raised `INTRO` again, by less, with frames each way (evidence-backed, adopted; one run on lavapipe).
_Source: [actors nearer than a placed sprite, measured again](../../work/2026-11/737_sprite-partition-order/journal.md#2026-11-20-actors-nearer-than-a-placed-sprite-measured-again)._
Taking those depths at the slots' positions rather than the model matrices' origins put the `intro:1398` explosion back over the vehicle beside it and raised `INTRO` again (evidence-backed, adopted; one run on one GPU).
_Source: [actors and placed sprites by their slots' depth](../../work/2026-11/819_actor-slot-depth/journal.md#2026-11-22-actors-and-placed-sprites-by-their-slots-depth)._

---

## Ruled out

* **A joint rotation.**
  The opcode draws an image; it does not rotate geometry.
  The `.FLM` `animate` word reaches it through the bank word `0x8124` (selector `0x16`); selector `0x10` takes the film clock instead (§ 2).
* **Pushing the square toward the eye** by a fraction of its size, kept at its screen size, to approximate the painter's order: 0, 0.25, 0.5 and 1 times the size scored `CTRY` 0.8974 / 0.8974 / 0.8975 / 0.8971 and `INTRO` 0.8357 / 0.8360 / 0.8361 / 0.8362; heuristic, below the adoption bar ([pushing the sprite toward the eye](../../work/2026-11/222_op-animate/journal.md#2026-11-11-pushing-the-sprite-toward-the-eye)).

* **A depth-free sprite in the actor sort** (depth compare `Always`; sorted by actor eye distance with or without a depth write, or drawn after every decal): `CTRY` / `INTRO` / `BOMB` 0.8984 / 0.8404 / 0.8100, 0.8988 / 0.8418 / 0.8101 and 0.8984 / 0.8422 / 0.8101, against 0.8996 / 0.8418 / 0.8101 for the depth-tested draw; evidence-backed, not adopted: the explosion covers the hill the capture appears to keep in front of it at tick 871 ([the sprite in the sort](../../work/2026-11/407_sprite-draw-order/journal.md#2026-11-12-sprite-with-no-depth-test-in-the-actors-place-in-the-sort)).
  One run on one GPU; one frame, tick 871, was inspected, and the baseline is `main`'s at `dbfd0ed4`, later than § 4's.

* **A sprite masked by stencil against the world, drawn last over the actors that sort no nearer than its own** (heuristic): over world pixels it keeps the depth test, so it changed nothing at `CTRY` tick 871, where the tower and the foreground hill are both props (plane layer 3), not actors; marking every world prop as farthest put the explosion over the hill too (`CTRY` 0.9186 to 0.9174, worst target frame −0.0644); ranking each LOD group (`WORLD_LOD`, one per gate) by the distance from the eye to its box centre changed nothing there, because the two groups beside the explosion (20.3 m and 21.8 m, their meshes 19.3 to 21.9 m) rank nearer than its actor (22.3 m); how ungated base-batch props were ranked was not recorded.
  No variant adopts; lavapipe, one run ([the stencil mask](../../work/2026-11/407_sprite-stencil-mask/journal.md#2026-11-17-sprite-masked-by-stencil-against-the-world-over-farther-actors)).

* **A wrong cel at `INTRO` 2740** (#1548): at the paired render tick our render draws the capture's cel, `0x1F08`; the worst-frame sheet that showed `0x1F07` drew our render at the page's tag, a tick after the paired one ([the paired render draws the capture's cel](../../work/2026-12/1548_intro-2740-explosion-cel/journal.md#2026-12-02-the-paired-render-draws-the-captures-cel-the-square-is-about-a-tick-later)).

* **A cel word that lags the slot's position by a tick** (#1566), and **a size formula that draws the square larger than ours**: the word and the eye come from one slot clock, the explosions do not move, and the size is ours less under a pixel (twice more, by under 0.1 px) (§ 2, § 3; [PLAYONE's explosion square is its own view's](../../work/2026-12/1566_explosion-square-trace/journal.md#2026-12-02-playones-explosion-square-is-its-own-views-at-a-slot-clock-with-no-lag)).

* **`PLAYONE`'s integer square without the blit's phase, and our exact quad at the blit's phase** (#1569, #1683, evidence-backed, § 3): on the snapped sprite none of the three adopted while our square drew 2 px under its quad: the integer square lowered `INTRO`'s explosion frames by 0.0085 SSIM, and the two phased variants dropped `intro:1508` past the per-frame bound ([the target figures by film](../../work/2026-12/1581_explosion-square-target-split/journal.md#2026-12-02-1569s-target-figures-split-by-film); [the sweep again](../../work/2026-12/1626_intro-1508-explosion/journal.md#2026-12-02-1569s-integer-square-and-the-blits-phase-again-on-the-corrected-view)).
  On the unsnapped sprite the phased integer square adopts (§ 4); the integer square sampled at pixel centres scored `INTRO` 0.9605 against its 0.9610, `intro:1497` falling 0.035, and the exact quad at the phase lowered `INTRO` to 0.9596, `intro:1508` falling 0.087 (lavapipe, one run; [the sweep](../../work/2026-12/1683_explosion-square-size/journal.md#2026-12-03-1569s-integer-square-and-the-blits-phase-on-the-unsnapped-sprite)).

* **Ordering two placed sprites with as many props after them by their slot's view depth**, which ties two sprites of one slot and keeps them in the shape's stream order, instead of farther centre first: it lowered `intro:2718` by 0.0143 and moved no other scored frame (lavapipe, one run, measured as the unplanned difference between two sweeps' baselines; [the first actors sweep](../../work/2026-11/737_sprite-partition-order/journal.md#2026-11-20-actors-nearer-than-a-placed-sprite-drawn-after-it)).

## Open questions

* **`INTRO` 1508's square a pixel larger than our state's.**
  At page 1508 (state 1507) the capture's square is 218 px (#1626's fit) and ours, the floor of a 217.985 px quad, 217 px; `PLAYONE`'s size at a state is ours less 0.04 to 0.86 px on 18 of 20 draws and 0.05 and 0.08 px more on two (§ 3), so at state 1507 it would most likely draw 217 px, and the page's square looks a little later than our state (`[Hypothesis]`: the page's fractional slot clock was not read).
  The blit's square at our state lowers that page by 0.020 (§ 4).
  _Source: [#1569's integer square and the blit's phase, on the unsnapped sprite](../../work/2026-12/1683_explosion-square-size/journal.md#2026-12-03-1569s-integer-square-and-the-blits-phase-on-the-unsnapped-sprite)._

* **Draw order.**
  `PLAYONE` blits the sprite with no depth test, in the painter's order (§ 3); that this is its actor's place in the entry sort of [`actor-shadow.md`](actor-shadow.md#1-the-scene-walk-queues-a-shadow) is `[Supported Inference]`, not traced through `0x1C00`.
  Against the world's props our render now takes the scenery walk's order (§ 4); what it still leaves out:
  * Outside the film's camera or the Mode 13h look, 3D actors are ordered against a placed sprite by their slots' view depths, which the entry sort does only within one pending list; an actor whose entry parts from the sprite's at a plane is not ordered by that plane there ([`scene-walk-actors.md`](scene-walk-actors.md) § 6 and Open questions).
  * Props that face the view (the world's flat trees) and props' flat-ground runs stay in the world's main draw, under the sprite, wherever the walk puts them.
  * A placement the tree reaches by several paths keeps the first one's steps, and `PLAYONE` draws it once per path.
  * Whether slot 11 records a bucket at tick 871 ([`scene-walk-actors.md`](scene-walk-actors.md), Open questions).

  A sort of world nodes by Euclidean eye distance to their box centres puts the tower in front of the explosion at tick 871, which the capture does not (§ Ruled out), so `PLAYONE`'s order between an actor and the world's objects appears not to be that distance (`[Bounded Observation]`, one frame of one film; the sort's own depth value is not read, so this does not rule out depth sorting in general).
  _Source: [the sprite in the sort](../../work/2026-11/407_sprite-draw-order/journal.md#2026-11-12-sprite-with-no-depth-test-in-the-actors-place-in-the-sort); [the stencil mask](../../work/2026-11/407_sprite-stencil-mask/journal.md#2026-11-17-sprite-masked-by-stencil-against-the-world-over-farther-actors); [actors nearer than a placed sprite, measured again](../../work/2026-11/737_sprite-partition-order/journal.md#2026-11-20-actors-nearer-than-a-placed-sprite-measured-again)._
* **Bank words other than `0x10` and `0x16`.**
  The scene reads them as 0.
  No corpus table uses `0x12`..`0x1A`, and the tables using selector `0` have one frame, so deferred: nothing would draw differently (`[Bounded Observation]`, one census).
* **Visibility gates.**
  Only an `ActorState` gate is evaluated for a sprite; no gated `OP_ANIMATE` was seen in the corpus's shapes (`[Bounded Observation]`, not counted by a tool).
* **Live check.**
  The frame index is confirmed live (§ 2); no breakpoint has confirmed the image's pixel offset at run time.
