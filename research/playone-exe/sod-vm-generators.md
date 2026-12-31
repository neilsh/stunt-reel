---
summary: "The SOD VM's model frame: `OP_VECTORS` and the `OP_IPG` cube and quads turned to [I1], the generator table, the `ROT*` angle bank, and view-facing type-8 shapes."
sidebar_label: "SOD VM model frames"
---

# `PLAYONE.EXE`: SOD VM Model Frames

Part of the SOD VM notes: [`sod-vm.md`](sod-vm.md#the-sod-vm-notes) lists them and states the binary and method.

## Model Frame: Cube Corners and `OP_VECTORS`

`[Established]` for the instruction sequences, static, read from `build/re/playone.img` with Capstone (2026-11-06); nothing observed live.
`[Supported Inference]` that this is why stock shapes decoded upside down, from the shape census and the sweep below.

Both vertex loaders store `M · v` into a register, with `M` the 3×3 matrix at `work:0x808A` (three words a row) and the sum shifted right by `work:0x806F`:

| Handler | Image offset | Stores |
|---|---|---|
| `OP_VECTORS` (`0x0075`) | `0x9C51` | `count` stream vectors into consecutive registers, each `M · (x, y, z)` with the stream's own signs. |
| `OP_IPG` type 0, cube (`dx, dy, dz, reg`) | `0x965F` calls the word table at `work:0x1954` (type 0: VM `0x3035`, image `0xB275`) | Corners `reg + 0..7` = `M ·` `(+dx, +dy, −dz)`, `(+dx, +dy, +dz)`, `(−dx, +dy, +dz)`, `(−dx, +dy, −dz)`, `(+dx, −dy, −dz)`, `(+dx, −dy, +dz)`, `(−dx, −dy, +dz)`, `(−dx, −dy, −dz)`. It computes four and writes each one's negation as its antipode. |

`vm.rs` writes the cube as PLAYONE's turned half a turn about z (every corner with x and y negated), and its `TAP` writes `(−x, −y, z)`.
So the reconstruction's model frame is the raw frame turned 180 degrees about z, which puts the shapes' raw −y, up in their authoring, at `[I1]` +y.
`OP_VECTORS` was the exception: it stored `(x, y, z)` unturned.
A shape that adds `OP_VECTORS` deltas to cube corners then decodes with those parts turned over, and one built from `OP_VECTORS` alone decodes wholly upside down.
That is the "construction delta" correlate in [`hero-aircraft-orientation.md`](../parity/aircraft/hero-aircraft-orientation.md) section 1.

**Adopted: `OP_VECTORS` turned the same way** (store `(−x, −y, z)`; measured first with the temporary switch `DBG_VECNEG`).
All 14 inverted stock `0x7Fxx` aircraft stand upright, as do the two unclear ones (`0x7F18`, `0x7F21`); the 9 that were upright, and the `OP_IPG`-led aircraft, are unchanged.
Of the 397 stock shapes holding the word `0x0075`, 229 export different geometry; the rest are unchanged, and 19 export nothing either way (terrain patches without anchors, empty shapes).
In side views none turns over and many are righted: the masts of the sailing ships `0x4114`..`0x4117`, `0x414D`, `0x414E` and `0x4153` (below the hull before), the conning tower of `0x3E19`, the antennas of `0x3D47`/`0x3D48`, the wheels of trucks and tanks, and the sign `0x063D`, which now reads "STUNT / ISLAND" top to bottom.
`CTRY.FLM` and `INTRO.FLM` SSIM rose with IoU unchanged, and at `CTRY` tick 499 the biplane matches the capture, wing stripes included, which the hand-picked mirror culled.
_Source: [OP_VECTORS turned, swept and adopted](../../work/2026-11/distill-sod-vm/journal.md#2026-11-06-op_vectors-turned-swept-and-adopted)._

The light of [`SHADE` colour](sod-vm.md#polygon-colour-at-shade-time) needs no change: `SHADES` dots the raw-frame light with the raw normal words, which this turn does not touch.
`REJ` takes its points from registers, so it follows them.

**Ruled out: a per-shape term in the draw path.**
The actor entry (`0x1C00` → `0x1CFB`) builds its matrix from the slot's three angles at `+0x10/+0x12/+0x14` (`0x04E5`) and the view (`0x060A`) alone.
`0x1D5F` hands the VM only slot `+0x16` (stored at `work:0x8124`) and the shape fetched by `0x4C41`, a cache lookup with no transform.

**The `ROT*` angle bank.**
`ROTZ` (`0xA807`), `ROTX` (`0xA8F3`) and `ROTY` (`0xA906`) take their angle from the word at `work:0x810E + operand` and skip a zero.
The draw path fills that bank: operand `0x16` is slot `+0x16` (`0x1D5F`), and `0x1D96` writes the rest once per frame for the whole film, never per actor: `0x10` the film clock `<< 12`, `0x12` var 10's change since the previous frame saturated at 255 `<< 8`, `0x14` the previous frame's `(var 10 & 0xFF) << 8`, and `0x18`/`0x1A` `±var 12` ([`angle-bank.md`](angle-bank.md), `[Established]`, static and by breakpoint).
The stock aircraft use `0x14` with `ROTZ` on propellers, `0x12` with `BVGT` to pick the propeller's solid or spinning arm in the two read, `0x7F04` and `0x7F1A` ([`angle-bank.md`](angle-bank.md) § 4), and `0x18`/`0x1A` with `ROTX` and `ROTZ`.
`PUSHRELMAT` (`0xA99A`) pushes the nine words at `0x808A` and the light at `0x8072..0x8076` ([`memory-map-vm.md`](memory-map-vm.md)); `POPRELMAT` (`0xA9B8`) restores them.

**How each `ROT*` turns.**
`[Established]`, static, read with `mise run re-tool -- disasm` of `0xA807..0xA9D0` (2026-11-17); nothing observed live.
Each post-multiplies the draw matrix, `M ← M · R`, so a vertex loaded after it is `M · R · v`: the part turns about the shape's origin, the current centre (`MOVECENTRE`) moving it into place.
`ROTX` and `ROTY` call the builder `0x8725` ([`coordinates-and-units.md`](../formats/concepts/coordinates-and-units.md) § 3.4) with the angle as its pitch (`BP`, `0xA8F7`) and as its yaw (`SI`, `0xA90B`), the other two angles 0, so `R = Rx(a)` and `R = Ry(−a)`, and multiply through `0x884A` into `0x808A`.
`ROTZ` turns the matrix's first two columns in place, `(c₀ cos a + c₁ sin a, c₁ cos a − c₀ sin a)` for each row (`0xA823..0xA8B8`), which is `R = Rz(a)`, and then turns the light's x and y words the same way (`0xA8BC..0xA8EB`), `L ← Rz(a)ᵀ · L`; `ROTX` and `ROTY` leave the light alone.
All three look the angle up as `angle >> 4` in the 4,096-entry sine table, so a bank word is a 16-bit angle, 65,536 to a turn.
`vm.rs` follows this: a decode takes an angle bank ([`AngleBank`](../../crates/stunt-core/src/sod/bank.rs)), and the renderer decodes an actor's shape again in the pose its bank words give at each tick, from film variables 10 and 12 as [`angle-bank.md`](angle-bank.md) § 2 describes.
Scenery and view-facing shapes draw at rest.
In a `sod-census --rot` audit of the 31 retail, demo and FreeFlight archives (`2,473` unique `.SOD` models, `0` stops, `[Bounded Observation]`), `54` shapes execute `ROT*` (`52` in `PLANES.RES`, `0x3E57` and `0x3E39` in `MILITARY.RES`; `46` placed as film actors, `8` unplaced across the 22 corpus films), `0` are `SCENERY.scn` props or `HEADER_FACES_VIEW` shapes, and only operands `0x14`, `0x18` and `0x1A` appear (`0` uses of `0x10`, `0x12` or `0x16`).
`OP_BVLT` (an unhandled `OP_SPECS` entry) and unwalked branches are excluded by the walk, though a raw byte scan finds `0` aligned `ROT*` words across all `1,504` models in `SCENERY1`..`SCENERY6.RES`, `0` in all `64` `HEADER_FACES_VIEW` `.RES` shapes and `0` `ROT*` patterns paired with `0x10`, `0x12` or `0x16` across `.RES` or the four `.ALL` archives, so leaving scenery and view-facing draws at rest leaves no stock `ROT*` unposed in those archives ([`angle-bank.md`](angle-bank.md) § 5).
_Source: [the `ROT*` handlers read and the bank driven](../../work/2026-11/271_rot-angles/journal.md#2026-11-17-the-rot-handlers-read-and-the-bank-driven), [corpus `ROT*` census finds no scenery or view-facing reader and no `0x12` rotation](../../work/2026-11/681_sod-rot-census/journal.md#2026-11-19-corpus-rot-census-finds-no-scenery-or-view-facing-reader-and-no-0x12-rotation)._

_Found 2026-11-06; see the [parity log](../../work/2026-10/parity-log/log.md)._

## Model Frame: the Other Generators

`[Established]` for the instruction sequences, static, read from the unpatched load image with `mise run re-tool -- vm-handler` and `mise run re-tool -- disasm` (2026-11-11, [#272](https://github.com/neilsh/stunt-reel/issues/272)); nothing observed live.
`OP_IPG` (`0x965F`) reads its type word and calls the word table at `work:0x1954` with `BX` = the type.
Each quad handler reads `a, b, reg`, computes two corners as `M · v` ([cube corners and `OP_VECTORS`](#model-frame-cube-corners-and-op_vectors)) and writes each one's negation as its opposite corner, as the cube does.
The quads floor each product's high word apart before they sum or difference them ([vector accumulator](sod-vm.md#vector-accumulator)), which the register tape reproduces for the ground quad ([facing flags](sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis)).
`vm.rs` stores every corner turned half a turn about z, `(−x, −y, z)`, the frame of [cube corners and `OP_VECTORS`](#model-frame-cube-corners-and-op_vectors).

| Generator | Handler (image) | Stream operands | Writes (raw, before the turn) | `vm.rs` |
|---|---|---|---|---|
| `OP_IPG` type 2, ground quad | `0xB41E` (VM `0x31DE`) | `a, b, reg` | `reg + 0..3` = `(+a, 0, −b)`, `(+a, 0, +b)`, `(−a, 0, +b)`, `(−a, 0, −b)`: the order of the cube's corners 0..3 | matches |
| `OP_IPG` type 8, vertical quad | `0xB4B5` (VM `0x3275`) | `a, b, reg` | `reg + 0..3` = `(+a, +b, 0)`, `(−a, +b, 0)`, `(−a, −b, 0)`, `(+a, −b, 0)` | fixed: corners 1 and 3 were swapped, the reverse winding |
| `OP_IPG` type 4, object bucket | `0xB54C` (VM `0x330C`) | `w` | No register. When the head `DGROUP:0x2346 + w` is nonzero it saves the 23-word block at `work:0x806E` (shift, translation, matrix), hands that pending-object list to `0x1B75`, which takes the head and sorts and draws its actors, and restores the block; the scenery walk's `SP_LEAF` fills the head with the actors whose probe recorded bucket `w` at that object ([`scene-walk-actors.md` § 3](scene-walk-actors.md#3-buckets)). | matches (one word, no effect) |
| `OP_IPG` type 6, streamer | `0xB58D` (VM `0x334D`) | none | Registers 4..10, whatever the stream says: point `i` (0..6) is `(M · (x_i, 0, 2(i + 1)) >> work:0x806F) + (BX, DX, BP)`, the CPU registers it was entered with, saved at `work:0x41B0..0x41B4`: `BX` = 6, the type word the dispatcher `0x965F` loads, and `DX`, `BP` as the previous opcode's handler left them, since `0x965F` sets no other register. `x_i = (sin(p + (i + 1) · 0x1000) / 2 − sin(p) / 2) / 2` from the table at `work:0x19AA`, phase `p = (DGROUP:0x22B8 & 0x3F) << 10`, one turn per 64 ticks. | fixed: it read two words; the registers are not written, and no model searched reaches type 6 (below) |
| `OP_SPHERE` | `0x9DB5` | `reg, radius` | No register. Unless the register's flag byte (`+0x0A`) is set, it passes the register's projected point and the screen radius `((radius · work:0x8070) >> 8) / (z + work:0x8088)` to `0xCF39`, which builds a filled circle's rows ([`memory-map-raster.md`](memory-map-raster.md)), then to the flat filler `0x8010`, or plots one pixel (`0x7FFB`) when the radius is 0. No facing test. [The arithmetic](sod-vm-screen-shapes.md#op_sphere-the-screen-disc) is below. | fixed: one polygon of four corners (`VERTEX_FLAG_SPHERE`) that the renderer draws as `0xCF39`'s disc ([#1166](https://github.com/neilsh/stunt-reel/issues/1166)), where a 20-face icosahedron drew a hexagon; centre from the register, as before |
| `OP_BLOCK` (`0x02D9`) | `0xA405` | `reg, size` | No register. `OP_SPHERE`'s handler with a square: unless the register's flag byte (`+0x0A`) is set, it takes `h = ((size · work:0x8070) >> 8) / (z + work:0x8088)`, plots one pixel (`0x7FFB`) when `h` is 0, and otherwise passes the screen rectangle `(sx − h, sy − h)`..`(sx + h, sy + h)` about the register's projected point to `0xBECE`, which clamps it to the viewport `0x41C0..0x41C6`, returns carry when no row is left, and writes the same inclusive span `x0..x1` for every row `y0..y1`, then to the flat filler `0x8010`: `2h + 1` columns by `2h + 1` rows. No facing test. [The read](sod-vm-screen-shapes.md#op_block-the-screen-square) is below. | fixed: one polygon of four corners (`VERTEX_FLAG_BLOCK`) that the renderer draws as `0xBECE`'s square ([#1425](https://github.com/neilsh/stunt-reel/issues/1425)), where a cube of half-side `size` drew the cube's silhouette, not the square; before [#1032](https://github.com/neilsh/stunt-reel/issues/1032) it was read and dropped, so city-block stand-ins such as `BOMB`'s `0x066E` drew their trees and none of their houses |
| `OP_PERFDISK` | `0xA040`, operands read by `0xA08E` | `centre_reg, radius, axis_reg` | No register. It skips while the shadow mode `work:0x806C` is set or the centre's depth `z + work:0x8088` is below `0x80` (signed), else builds, from the centre, `(radius · work:0x8070) >> 16` and the normal `regs[centre] − regs[axis]`, a quadratic form that it hands to the flat filler `0x8010`: the screen outline of a disc, `[Supported Inference]`. The normal enters the outline's quadratic form only through products of its components, and no branch tests its sign, so the disc draws from both sides (`[Supported Inference]`). | fixed: a 64-gon of `radius` about the centre, perpendicular to the raw normal, one face for each side ([#392](https://github.com/neilsh/stunt-reel/issues/392)), drawn without an outline and moved onto the pixels `0xD11D` fills (`snap_disc`, [#898](https://github.com/neilsh/stunt-reel/issues/898); [the renderer's disc pixels](sod-vm-perfdisk.md#the-renderers-disc-pixels)), which the renderer squeezes along the view's depth by the lens zoom ([#754](https://github.com/neilsh/stunt-reel/issues/754)) and skips in shadow mode (`work:0x806C`, `0xA045`, [#690](https://github.com/neilsh/stunt-reel/issues/690)); radius scale checked on one `BOMB` disc at ticks 2058 and 2070, on lavapipe and the GPU on `LOCATION`'s ground disc, and on the GPU on `INTRO`'s triplane wheels at four ticks, in [`sod-vm-perfdisk.md`](sod-vm-perfdisk.md#op_perfdisk-and-the-disc) |
| `OP_VEC` (`0x004B`) | none | none | Not a dispatched opcode ([`sod-opcodes.md`](../formats/sod-opcodes.md) § 1): `CS:0x004B` is image `0x828B`, two bytes into slot `0x0048`'s patch store, where the bytes `FE F4` begin no defined instruction. | moot: three words, no effect |

Walking the 2,425 unique models in the data root's corpus reaches type 0 in 2,192 steps, type 2 in 320, type 4 in 152, type 8 in 57, `SPHERE` in 1,584 and `PERFDISK` in 2,531, and type 6 and `OP_VEC` in none (`[Bounded Observation]`, `trace_sod` over every `0x000C`-magic entry).
No model holds the words `0x0063 0x0006` at any even offset either, so none reaches type 6 on a path the walk does not follow (`[Bounded Observation]`, the same models and the seven reference films' archives, 2,428 in all; the 2,428 are the 2,425 of `corpus/` plus the models only the reference archives under `captures/` add, which the journal's Method scopes but does not itemise, so the three-model difference is likely, not checked, those).
The type-8 fix reverses the winding of any polygon that uses corners 1 or 3, so such a face that drew from the wrong side should now draw from the right one (`[Supported Inference]`: not checked against a capture).
_Source: [the #479 read](../../work/2026-11/479_perfdisk-sliced-streamer/journal.md#2026-11-17-sliced-discs-the-type-6-registers-and-the-disc-skips-read-statically)._
Drawing `BLOCK`s at all, as a cube, raised `BOMB` and `LAND` and moved no other reference film past the bounds ([#1032](https://github.com/neilsh/stunt-reel/issues/1032)); [the square](sod-vm-screen-shapes.md#op_block-the-screen-square) replaced the cube.
_Source: [the far town's stand-ins draw no `OP_BLOCK`](../../work/2026-11/1032_block-stand-ins/journal.md#2026-11-24-the-far-towns-stand-ins-draw-no-op_block), [`OP_BLOCK` drawn as a cube](../../work/2026-11/1032_block-stand-ins/journal.md#2026-11-24-op_block-drawn-as-a-cube)._

The `OP_PERFDISK` disc (the instruction read, the pixels `0xD11D` fills, the sliced ops and the skips, the renderer's disc, the lens squeeze and the disc's pixels) is in [`sod-vm-perfdisk.md`](sod-vm-perfdisk.md#op_perfdisk-and-the-disc).

_Source: [the generators read](../../work/2026-11/272_generator-model-frame/journal.md#2026-11-11-the-raw-coordinate-generators-read-statically)._

**Type-8 shapes turn with the camera's heading** ([#399](https://github.com/neilsh/stunt-reel/issues/399)).
`[Established]` for the instruction sequences, static, read with `mise run re-tool -- disasm` from the unpatched load image (2026-11-11); `[Supported Inference]` for the header byte they test and for the census tie; nothing observed live.
The flat trees are single-sided in `PLAYONE` as in the renderer, but they are drawn through a matrix that keeps them facing the camera's heading:

* **One face, drawn from one side.**
  The pines `0x03A3` and `0x03A7` (`INTRO.ALL`) are an `OP_IPG` type 8 quad and two `POLYZ` triangles wound the same way; no second, reversed face exists.
  `POLYZ` (`0x9B78`) draws through the edge builder `0xC9D4`, which takes its left edge by walking backward from the topmost vertex, and the flat filler `0x7571` skips a row whose right end is left of its left (`sub ax,cx; jl` at `0x75A1`, [two-vertex polygons](sod-vm-lines.md#polygons-of-two-vertices)).
  So a `POLYZ` face fills only where its vertices run clockwise on screen, the side the renderer's `FrontFace::Cw` cull keeps, clipped or not except where the clipper adds view corners to a back face; [the span test](sod-vm-facing.md#back-faces-the-span-test) gives the rows a back face still draws.
* **Two view matrices.**
  The view setup builds the camera's rotation with `0824:04E5` from the view slot's words `+0x10`, `+0x12`, `+0x14` (roll, pitch, yaw, [`memory-map-main.md`](memory-map-main.md)) and transposes it into `0x80C0` (`0x12A7..0x12BD`).
  It then zeroes `SI`, the yaw (`xor si,si` at `0x12C2`), and builds `0x809C` the same way from roll and pitch alone (`0x12C4..0x12DA`; with the view selector `DS:0x2285` at 0, as in film playback, the words go in unchanged, and its other values swap or negate roll and pitch but still zero the yaw).
  With the builder's `Ry(−yaw) · Rx(pitch) · Rz(roll)`, a shape drawn through `0x809C` is turned in the world by `Ry(−yaw)`, the camera's yaw about the vertical, whatever the pitch and roll.
* **The header picks one.**
  The scenery draw copies `0x809C` into the draw matrix `0x808A` when `byte [es:9] & 1` is set, else `0x80C0` (`0x21A8..0x21D0`); its position still goes through `0x80C0` (`0x2195`).
  The actor entry copies `0x809C` and skips the slot's own rotation when entry byte `+0x0F` bit 0 is set (`0x1CFC..0x1D12`), a byte the queue fills from `[es:9]` (`0x1B6C`, `0x1AF0`).
  `ES` addresses the cached shape two bytes before its `.SOD` header: `0x9100`'s caller runs the stream from `SI = [es:2]` (`0x21E2`), the magic word `0x000C`, which puts the first opcode at file offset `0x0A`; `[es:4]` is read as the cull radius (`0x1B2C`) and `[es:8]` as the scale shift (`0x21D8`, `0x1AF7`), the header's `bounding_size` and `scale_index`.
  So `[es:9]` is the header byte `0x07`, `header_flags` ([`sod.md`](../formats/sod.md) section 2.1), and bit 0 means "face the view", not flat shading.
* **Who sets it** (`[Bounded Observation]`, the two reference archives).
  In `INTRO.ALL` 21 shapes set bit 0: the 18 that open with an `OP_IPG` type 8 quad and `0x0105`..`0x0107`, which stop at `OP_ANIMATE`.
  In `CTRY.ALL` 9 do: its 8 type-8 shapes and `0x0107`.
  No type-8 shape in either leaves it clear.

**Adopted** (evidence-backed): a shape with header bit 0 is drawn turned about `+Y` so that its `+Z` lies along the camera's look direction seen from above.
That heading is taken to equal the yaw of `Ry(−yaw)` (`[Supported Inference]`: the sign was checked only by the trees drawing rather than culling); past vertical pitch it is half a turn off, and a camera looking straight down gets heading 0 where `PLAYONE` keeps its yaw word.
A view-facing prop also skips the per-placement `OP_TAP` decode and the ground-decal snap; the type-8 trees of the reference archives run no `OP_TAP`.
Props with the bit leave the static world mesh and are drawn each frame as props, behind their `SP_1NODE` gates; actors with it drop the slot's rotation, while their shadow keeps it, since `0x1C0D` builds the shadow matrix from the slot's angles.
At `INTRO.FLM` tick 2080 the hill pines, missing before, stand facing the camera as in the capture; at tick 3301 the foreground pines still draw.
_Source: [scores](../../work/2026-11/distill-sod-vm-generators/journal.md#2026-11-11-view-facing-shapes-scored); [view-facing shapes adopted and scored](../../work/2026-11/distill-sod-vm/journal.md#2026-11-11-view-facing-shapes-adopted-and-scored)._

_Source: [type-8 shapes face the view](../../work/2026-11/399_view-facing-shapes/journal.md#2026-11-11-type-8-shapes-face-the-view)._

## Open questions

* **The other generators** ([#272](https://github.com/neilsh/stunt-reel/issues/272)).
  Every generator but `OP_VEC`, which has none, is read against its handler (the slot combiners `0xBCE0`, `0xBDC7`, `0xBDA5`, `0xBE7D` not read), and the type-8 trees are checked against `INTRO.FLM`; the disc's questions are in [`sod-vm-perfdisk.md`](sod-vm-perfdisk.md#open-questions).
  _Source: [the questions closed](../../work/2026-11/distill-sod-vm-generators/journal.md#2026-11-22-the-open-questions-as-they-stood)._
  Open: whether the archives outside this data root (the full `siarchive`) hold type 6.
