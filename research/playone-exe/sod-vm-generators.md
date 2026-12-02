---
summary: "The SOD VM raw-coordinate generators: the model frames, two-vertex polygons, and the sphere disc and block square; the `PERFDISK` disc, lines and polygon spans are in their own notes."
sidebar_label: "SOD VM model frames"
---

# `PLAYONE.EXE`: SOD VM Model Frames and Two-Vertex Polygons

Part of the SOD VM notes: [`sod-vm.md`](sod-vm.md) lists the files and states the binary and method; section numbers run across the files.

### 8.8 Model Frame: the Other Generators

`[Established]` for the instruction sequences, static, read from the unpatched load image with `mise run re-tool -- vm-handler` and `mise run re-tool -- disasm` (2026-11-11, [#272](https://github.com/neilsh/stunt-reel/issues/272)); nothing observed live.
`OP_IPG` (`0x965F`) reads its type word and calls the word table at `work:0x1954` with `BX` = the type.
Each quad handler reads `a, b, reg`, computes two corners as `M · v` ([section 8.7](sod-vm-execution.md#87-model-frame-cube-corners-and-op_vectors)) and writes each one's negation as its opposite corner, as the cube does.
`vm.rs` stores every corner turned half a turn about z, `(−x, −y, z)`, the frame of [section 8.7](sod-vm-execution.md#87-model-frame-cube-corners-and-op_vectors).

| Generator | Handler (image) | Stream operands | Writes (raw, before the turn) | `vm.rs` |
|---|---|---|---|---|
| `OP_IPG` type 2, ground quad | `0xB41E` (VM `0x31DE`) | `a, b, reg` | `reg + 0..3` = `(+a, 0, −b)`, `(+a, 0, +b)`, `(−a, 0, +b)`, `(−a, 0, −b)`: the order of the cube's corners 0..3 | matches |
| `OP_IPG` type 8, vertical quad | `0xB4B5` (VM `0x3275`) | `a, b, reg` | `reg + 0..3` = `(+a, +b, 0)`, `(−a, +b, 0)`, `(−a, −b, 0)`, `(+a, −b, 0)` | fixed: corners 1 and 3 were swapped, the reverse winding |
| `OP_IPG` type 4, object bucket | `0xB54C` (VM `0x330C`) | `w` | No register. When the head `DGROUP:0x2346 + w` is nonzero it saves the 23-word block at `work:0x806E` (shift, translation, matrix), hands that pending-object list to `0x1B75`, which takes the head and sorts and draws its actors, and restores the block; the scenery walk's `SP_LEAF` fills the head with the actors whose probe recorded bucket `w` at that object ([`scene-walk-actors.md` § 3](scene-walk-actors.md#3-buckets)). | matches (one word, no effect) |
| `OP_IPG` type 6, streamer | `0xB58D` (VM `0x334D`) | none | Registers 4..10, whatever the stream says: point `i` (0..6) is `(M · (x_i, 0, 2(i + 1)) >> work:0x806F) + (BX, DX, BP)`, the CPU registers it was entered with, saved at `work:0x41B0..0x41B4`: `BX` = 6, the type word the dispatcher `0x965F` loads, and `DX`, `BP` as the previous opcode's handler left them, since `0x965F` sets no other register. `x_i = (sin(p + (i + 1) · 0x1000) / 2 − sin(p) / 2) / 2` from the table at `work:0x19AA`, phase `p = (DGROUP:0x22B8 & 0x3F) << 10`, one turn per 64 ticks. | fixed: it read two words; the registers are not written, and no model searched reaches type 6 (below) |
| `OP_SPHERE` | `0x9DB5` | `reg, radius` | No register. Unless the register's flag byte (`+0x0A`) is set, it passes the register's projected point and the screen radius `((radius · work:0x8070) >> 8) / (z + work:0x8088)` to `0xCF39`, which builds a filled circle's rows ([`memory-map-main.md`](memory-map-main.md)), then to the flat filler `0x8010`, or plots one pixel (`0x7FFB`) when the radius is 0. No facing test. [The arithmetic](#op_sphere-the-screen-disc) is below. | fixed: one polygon of four corners (`VERTEX_FLAG_SPHERE`) that the renderer draws as `0xCF39`'s disc ([#1166](https://github.com/neilsh/stunt-reel/issues/1166)), where a 20-face icosahedron drew a hexagon; centre from the register, as before |
| `OP_BLOCK` (`0x02D9`) | `0xA405` | `reg, size` | No register. `OP_SPHERE`'s handler with a square: unless the register's flag byte (`+0x0A`) is set, it takes `h = ((size · work:0x8070) >> 8) / (z + work:0x8088)`, plots one pixel (`0x7FFB`) when `h` is 0, and otherwise passes the screen rectangle `(sx − h, sy − h)`..`(sx + h, sy + h)` about the register's projected point to `0xBECE`, which clamps it to the viewport `0x41C0..0x41C6`, returns carry when no row is left, and writes the same inclusive span `x0..x1` for every row `y0..y1`, then to the flat filler `0x8010`: `2h + 1` columns by `2h + 1` rows. No facing test. [The read](#op_block-the-screen-square) is below. | fixed: one polygon of four corners (`VERTEX_FLAG_BLOCK`) that the renderer draws as `0xBECE`'s square ([#1425](https://github.com/neilsh/stunt-reel/issues/1425)), where a cube of half-side `size` drew the cube's silhouette, not the square; before [#1032](https://github.com/neilsh/stunt-reel/issues/1032) it was read and dropped, so city-block stand-ins such as `BOMB`'s `0x066E` drew their trees and none of their houses |
| `OP_PERFDISK` | `0xA040`, operands read by `0xA08E` | `centre_reg, radius, axis_reg` | No register. It skips while the shadow mode `work:0x806C` is set or the centre's depth `z + work:0x8088` is below `0x80` (signed), else builds, from the centre, `(radius · work:0x8070) >> 16` and the normal `regs[centre] − regs[axis]`, a quadratic form that it hands to the flat filler `0x8010`: the screen outline of a disc, `[Supported Inference]`. The normal enters the outline's quadratic form only through products of its components, and no branch tests its sign, so the disc draws from both sides (`[Supported Inference]`). | fixed: a 64-gon of `radius` about the centre, perpendicular to the raw normal, one face for each side ([#392](https://github.com/neilsh/stunt-reel/issues/392)), drawn without an outline and moved onto the pixels `0xD11D` fills (`snap_disc`, [#898](https://github.com/neilsh/stunt-reel/issues/898); [the renderer's disc pixels](sod-vm-perfdisk.md#the-renderers-disc-pixels)), which the renderer squeezes along the view's depth by the lens zoom ([#754](https://github.com/neilsh/stunt-reel/issues/754)) and skips in shadow mode (`work:0x806C`, `0xA045`, [#690](https://github.com/neilsh/stunt-reel/issues/690)); radius scale checked on one `BOMB` disc at ticks 2058 and 2070, on lavapipe and the GPU on `LOCATION`'s ground disc, and on the GPU on `INTRO`'s triplane wheels at four ticks, in [`sod-vm-perfdisk.md`](sod-vm-perfdisk.md#881-op_perfdisk-and-the-disc) |
| `OP_VEC` (`0x004B`) | none | none | Not a dispatched opcode ([`sod-opcodes.md`](../formats/sod-opcodes.md) § 1): `CS:0x004B` is image `0x828B`, two bytes into slot `0x0048`'s patch store, where the bytes `FE F4` begin no defined instruction. | moot: three words, no effect |

Walking the 2,425 unique models in the data root's corpus reaches type 0 in 2,192 steps, type 2 in 320, type 4 in 152, type 8 in 57, `SPHERE` in 1,584 and `PERFDISK` in 2,531, and type 6 and `OP_VEC` in none (`[Bounded Observation]`, `trace_sod` over every `0x000C`-magic entry).
No model holds the words `0x0063 0x0006` at any even offset either, so none reaches type 6 on a path the walk does not follow (`[Bounded Observation]`, the same models and the seven reference films' archives, 2,428 in all; the 2,428 are the 2,425 of `corpus/` plus the models only the reference archives under `captures/` add, which the journal's Method scopes but does not itemise, so the three-model difference is likely, not checked, those).
The type-8 fix reverses the winding of any polygon that uses corners 1 or 3, so such a face that drew from the wrong side should now draw from the right one (`[Supported Inference]`: not checked against a capture).
_Source: [the #479 read](../../work/2026-11/479_perfdisk-sliced-streamer/journal.md#2026-11-17-sliced-discs-the-type-6-registers-and-the-disc-skips-read-statically)._
Drawing `BLOCK`s at all, as a cube, raised `BOMB` and `LAND` and moved no other reference film past the bounds ([#1032](https://github.com/neilsh/stunt-reel/issues/1032)); [the square](#op_block-the-screen-square) replaced the cube.
_Source: [the far town's stand-ins draw no `OP_BLOCK`](../../work/2026-11/1032_block-stand-ins/journal.md#2026-11-24-the-far-towns-stand-ins-draw-no-op_block), [`OP_BLOCK` drawn as a cube](../../work/2026-11/1032_block-stand-ins/journal.md#2026-11-24-op_block-drawn-as-a-cube)._

The `OP_PERFDISK` disc (the instruction read, the pixels `0xD11D` fills, the sliced ops and the skips, the renderer's disc, the lens squeeze and the disc's pixels) is in [`sod-vm-perfdisk.md`](sod-vm-perfdisk.md#881-op_perfdisk-and-the-disc).

#### `OP_SPHERE`: the screen disc

([#1166](https://github.com/neilsh/stunt-reel/issues/1166); `[Established]` for the instruction sequence, static, from the unpatched image with `mise run re-tool -- disasm 0x9DB5 0x9E2A`; nothing observed live.)
The handler reads `reg, radius` and runs the next opcode when the register's flag byte `+0x0A` is nonzero.
That byte is the clip outcode ([`sod-animate.md`](sod-animate.md) § 1, "The register flag"): bit 0 for a depth `z + work:0x8088` at most 0, bits 1 to 4 for `|x'| ≥ z'` or `|y'| ≥ z'`, which under the zoomed view matrix is 256 raster pixels off the projection centre ([`lod.md` § 2.2](lod.md#22-how-the-lens-scales-the-projection)); the handler has no other depth test.
Only the clipping projector `0x9D3A` sets that byte; the other, `0x9CF1`, which `0x9100` selects for an object that passes its bounding test, stores 0, so on that path the handler makes no x or y test.
It multiplies the radius word by `work:0x8070` with a signed `imul`, shifts the 32-bit product right by 8 with three byte moves and `cbw`, and divides by `z + work:0x8088` with an unsigned `div`, so the screen radius is truncated, `r = floor(radius · 0x8070 / (256 · (z + 0x8088)))` for a positive radius.
With `0x8070 = 0x8108 >> work:0x806F` ([`memory-map-vm.md`](memory-map-vm.md)), the scale and lens shifts cancel, as for `OP_PERFDISK` [in section 8.8.1](sod-vm-perfdisk.md#881-op_perfdisk-and-the-disc), and `r` is `trunc(256 · zoom · R / z)` for a sphere of `R` metres at depth `z` metres.
For `r ≥ 1` it passes the register's projected point (words `+6`, `+8`, truncated toward the projection centre by `0x9CF1` or `0x9D3A`, [`sod-vm-lines-spans.md` § 8.14](sod-vm-lines-spans.md#814-projected-points-are-truncated-toward-the-centre)) and `r` to `0xCF39`, rows `cy − r` to `cy + r − 1` and row `i` from the centre spanning `round(sqrt(r² − i²))` either side ([`memory-map-main.md`](memory-map-main.md)), and on no carry fills them with `0x8010`.
`0x8010` fills in index 0 in shadow mode (`work:0x806C`) and the handler does not test it, so a shadow draws the disc; for `r = 0` it plots the point with `0x7FFB` when it lies within the viewport `0x41C0..0x41C6`, and `0x7FFB` draws nothing in shadow mode ([`actor-shadow.md`](actor-shadow.md#2-shadow-mode-work0x806c)).

The renderer draws it so.
`vm.rs` emits one polygon per sphere, a regular tetrahedron of corners `centre + R · (±1, ±1, ±1)` flagged `VERTEX_FLAG_SPHERE` (`VERTEX_FLAG_DISC` with `VERTEX_FLAG_LINE_SIDE`), each corner's `normal` the vector to the centre, so its corners bound the sphere's box for culling and for a list-ranked shape's rank sphere.
The vertex shader (`sphere_corner`) moves each corner to a corner of a screen square about the centre's truncated pixel, one pixel past the disc, at the radius above with the focal length of the projection's x row, and collapses the square for a centre at or behind the eye or 256 or more pixels off centre in perspective (on every projector path, where `PLAYONE` makes the 256-pixel test only on the clipping path), and in shadow mode at `r = 0`; the fragment stage keeps `0xCF39`'s pixels, or the centre pixel at `r = 0`, and discards the rest (`outside_sphere`).
A list-ranked shape's sphere takes its rank sphere's depth as before; an unranked one takes the depth of its point nearest the eye, outside shadow and orthographic draws, which take its centre's.
A GPU test checks the pixels against `0xCF39` computed on the CPU at `r` = 0, 1, 7, 23 and 60, from three headings, as a world prop, at 251 and 261 px off centre, and, in a shadow, counts the pixels drawn in index 0 at `r` above (more than 100) and at 0 (none), without comparing them to the disc (`crates/stunt-render/tests/gpu/sphere.rs`).
At `LOCATION` tick 1717 (`[Bounded Observation]`, one tick, mesa-dist-win's lavapipe) the crowns' same-index regions match the capture's on all four sides in two of the six read and on three in two more, where the icosahedron's were up to 11 px narrower or wider and 23 rows off; index mismatch outside the readout mask (the overlay mask and HUD timer) fell from 18.2 % to 2.1 %.
_Source: [`0x9DB5` read and the crowns at 1717](../../work/2026-11/1166_sphere-disc/journal.md#2026-11-30-0x9db5-read-and-the-crowns-at-location-1717)._
Against the icosahedron, the disc raised SSIM over the crown ticks of `LOCATION` and `BOMB` by 0.0672 and film SSIM in six of the seven reference films, with no frame down more than 0.005, and adopted on the evidence track.
_Source: [the sphere disc swept](../../work/2026-11/1166_sphere-disc/journal.md#2026-11-30-the-sphere-disc-swept-over-the-seven-films)._

#### `OP_BLOCK`: the screen square

([#1425](https://github.com/neilsh/stunt-reel/issues/1425); `[Established]` for the instruction sequence, static, from the unpatched image with `mise run re-tool -- disasm 0xA405 0xA490` and `disasm 0xBECE 0xBF23`; nothing observed live.)
`0xA405` is [`OP_SPHERE`'s handler](#op_sphere-the-screen-disc) with a rectangle for the circle: the same flag-byte skip, the same signed `imul` of `size` by `work:0x8070`, `>> 8` and unsigned `div` by `z + work:0x8088`, so `h` is truncated, and the same `0x7FFB` point within the view at `h = 0`; `vm.rs` reads `size` unsigned, and whether any model holds one of `0x8000` or more is not checked.
For `h ≥ 1` it hands `0xBECE` the corners `(sx − h, sy − h)` and `(sx + h, sy + h)` in `AX`, `BX`, `CX`, `DX`.
`0xBECE` clamps each to its side of the view, writes the header `x0, x1, y0, y1` and a zero word at `[work:0x1952]`, returns carry when the clamped `y1` is less than `y0`, and otherwise writes `y1 − y0 + 1` rows of the one span `x0, x1` from `[work:0x1952] + 0x0A`, which `0x8010` fills inclusive ([`sod-vm-lines-spans.md`](sod-vm-lines-spans.md)).
So the square is columns `sx − h..sx + h` by rows `sy − h..sy + h`, `2h + 1` of each, where `0xCF39`'s disc has `2r` rows.
Neither routine reads the shadow mode, so a shadow draws the square in index 0 at `h ≥ 1` and nothing at `h = 0`, as for the disc.
`0xBECE` makes no carry test on `x`, so a square wholly beside the view writes rows whose left word exceeds the right, which the flat filler `0x7571` behind `0x8010` skips ([`sod-vm-lines-spans.md`](sod-vm-lines-spans.md) section 8.11): it draws nothing.
_Source: [`0xA405` and `0xBECE` read](../../work/2026-12/1425_block-square/journal.md#2026-12-01-0xa405-and-0xbece-read)._

The renderer draws it on the sphere's path.
`vm.rs` emits the sphere's tetrahedron over `size` flagged `VERTEX_FLAG_BLOCK` (`VERTEX_FLAG_SPHERE` with `VERTEX_FLAG_LINE_END`, `0x70`), which every sphere-corner test also takes, and `sphere: false`, so a block counts as no sphere towards a shape's list-order test ([ADR 0056](../../docs/adr/0056-sphere-shapes-are-drawn-in-list-order.md)) and takes no decal match.
`sphere_corner` places the corners as for a sphere with `h` for `r`, and `outside_sphere` keeps the pixels with `max(|dx|, |dy|) ≤ h` about the centre pixel; glTF export writes a cube of half-side `size`, having no screen.
A GPU test checks the pixels against the square at `h` = 0, 1, 7, 23 and 60, from three headings, as a world prop, at 251 and 261 px off centre, and beside a sphere, and checks a shadow's index-0 pixels equal the square at its own depth (`h` = 37 about pixel (160, 92)) with the block clear of it, and nothing at 13 km (`crates/stunt-render/tests/gpu/block.rs`).
Of the reference films' `.ALL` archives, `bomb` holds 5 models stepping on 181 `BLOCK`s, `location` 10 on 207, `land` 4 on 71, `intro` 2 on 20, `traintnl` 1 on 2, and `ctry` and `balloon` none (`[Bounded Observation]`, `trace_sod` over each archive's unique `0x000C`-magic entries; `.RES` archives not walked).
_Source: [which models and films hold an `OP_BLOCK`](../../work/2026-12/1425_block-square/journal.md#2026-12-01-which-models-and-films-hold-an-op_block)._
Against the cube, the square raised SSIM over `bomb`'s far-town ticks by 0.0118 and `bomb`'s film SSIM from 0.9299 to 0.9327, left `ctry` and `balloon` bit-identical, and lowered no frame by more than 0.005, adopted on the evidence track.
_Source: [the block square swept](../../work/2026-12/1425_block-square/journal.md#2026-12-01-the-block-square-swept-over-the-seven-films)._

Before [#1166](https://github.com/neilsh/stunt-reel/issues/1166) the sphere was an icosahedron at 0.92 of the radius; [#479](https://github.com/neilsh/stunt-reel/issues/479) found its faces wound so only the far half drew, and that at tick 1717 the capture draws each crown as a filled disc.
_Source: [the sphere winding scored](../../work/2026-11/479_perfdisk-sliced-streamer/journal.md#2026-11-17-the-sphere-winding-scored-and-seen-beside-the-capture)._

_Source: [the generators read](../../work/2026-11/272_generator-model-frame/journal.md#2026-11-11-the-raw-coordinate-generators-read-statically)._

**Type-8 shapes turn with the camera's heading** ([#399](https://github.com/neilsh/stunt-reel/issues/399)).
`[Established]` for the instruction sequences, static, read with `mise run re-tool -- disasm` from the unpatched load image (2026-11-11); `[Supported Inference]` for the header byte they test and for the census tie; nothing observed live.
The flat trees are single-sided in `PLAYONE` as in the renderer, but they are drawn through a matrix that keeps them facing the camera's heading:

* **One face, drawn from one side.**
  The pines `0x03A3` and `0x03A7` (`INTRO.ALL`) are an `OP_IPG` type 8 quad and two `POLYZ` triangles wound the same way; no second, reversed face exists.
  `POLYZ` (`0x9B78`) draws through the edge builder `0xC9D4`, which takes its left edge by walking backward from the topmost vertex, and the flat filler `0x7571` skips a row whose right end is left of its left (`sub ax,cx; jl` at `0x75A1`, section 8.9).
  So a `POLYZ` face fills only where its vertices run clockwise on screen, the side the renderer's `FrontFace::Cw` cull keeps, clipped or not; [section 8.12](sod-vm-lines-spans.md#812-back-faces-the-span-test) gives the rows a back face still draws.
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

### 8.9 Polygons of Two Vertices

`[Supported Inference]`, static (the unpacked image read with `mise run re-tool -- disasm`; no live trace of a two-vertex polygon, and no capture).
The instruction sequences are `[Established]`; what they do for a count of 2 is read from them.
`POLYZ` (`0x9B78`) has no count test of its own.
It calls the routine at `[0x8080]` and, on no carry, the flat gateway `0:8010` (`0x8010`), which calls the driver slot `[0x2246]`.
`0x9100` ([`light.md` § 1.1](light.md#11-the-entry-decodes-but-it-is-handed-its-light)) sets `[0x8080]` to `0x4794` or `0x42CE`, VM-segment offsets, so image `0xC9D4` (chosen when `0x9100`'s bounding test passes; it rejects a vertex whose flag is set) or `0xC50E` (the clipping variant, read for its operand reads only, [section 8.5](sod-vm-execution.md#85-polygon-colour-at-shade-time)).
The slot `0x2246` is the fourth word of the vector table copied from `DS:0x10A4` ([`palette-fade.md` § 4](palette-fade.md#4-driver-vector-table)), `0x7571`.

* **The edge builder takes a count of two.**
  `0xC9D4` reads the count into `CX`, copies each vertex's two screen words into a table at `work:0x4250` (written twice, `4 * count` bytes apart, so a walk wraps), and runs its vertex loop with `dec cx` before `loop`.
  That loop is right for two or more vertices.
  For a count of 0 or 1 it wraps `CX` to `0xFFFF` and reads some 65,000 words past the stream, writing 4 bytes per vertex into the table at `work:0x4250` as it goes.
  No shipped shape does (the census finds none), so `vm.rs` still stops on a count below 2.
* **Two edges.**
  It finds the topmost vertex, then fills a left and a right edge table by one walk each from it.
  The `GVPOLY` entry (`[0x812D] = 0xFF`, the Gouraud route) walks its left edge from `0xCAE7`; its right edge uses the same arithmetic from `0xCBA9` only when its top row is clipped, and otherwise jumps to the `POLYZ` forward walk (`jmp 0xCDE6` at `0xCBA6`).
  So left equals right on every row only for a top-clipped `GVPOLY`; unclipped, its right end is that of the `POLYZ` walk below (read, not traced).
  The `POLYZ` entry (`[0x812D] = 0`, walks from `0xCC53` and `0xCDAE`) is symmetric only for steep edges (`|dx| <= dy`, the integer stepper at `0xCCF5` and `0xCE4E`).
  For shallower ones the left walk takes the leftmost pixel of each row's run and the right walk the rightmost, each half a step from the edge's line ([section 8.12](sod-vm-lines-spans.md#812-back-faces-the-span-test)), so a `POLYZ` of two vertices is a connected run about `|dx/dy|` pixels wide per row there, in either vertex order (read from the instructions, not traced).
  When both vertices share a row (`[0x41D0] == [0x41D2]`) `0xCAB4` writes a single row spanning the smaller to the larger column.
* **The flat filler draws it.**
  The driver routine `0x7571` skips the table's first two words, reads the top and bottom row (the count is their difference) and, per row, `right - left`, skips a negative span, and `inc ax` before `rep stosw`: spans are inclusive, so left equal to right is one pixel.
  Clipping against `[0x2294]` and `[0x2296]` is applied first.
* **`GVPOLY16`** (`0x9A24`) runs the same edge builder, as does `OP_GVPOLY`'s handler `0x995C`, which differs only in shifting the shade by 1 where `0x9A24` shifts by 2.
  With `[0x806C]` nonzero it takes the flat route (`call [0x8080]`, gateway, colour 0, shade words skipped).
  Otherwise `[0x806B]` clear means the flat route with a colour from the first vertex's shade, and set means Gouraud: `0xC9D4` is called directly.
  The Gouraud route stores one shade per vertex (its loop counts down `CL`, right for two), and calls the Gouraud filler `0x75DB`, which tests `right - left + 1 > 0` per row: a thin line of interpolated shade.
  A vertex with its clip flag set sends the Gouraud route back through the flat route (`0x99BB`, `0x9A8A`).

So the reading is that `PLAYONE` draws a two-vertex polygon as a thin line, with no facing test: its two walks follow the same edge, whatever the vertex order ([section 8.12](sod-vm-lines-spans.md#812-back-faces-the-span-test)).
The clipping variant `0xC50E` keeps the order and runs the same builder; the vertex-rejection exit `0xC9CB` (a clip flag set) draws nothing for `POLYZ`.
One pixel per row for steep lines and a top-clipped `GVPOLY` (a shaded one), a connected run for shallow `POLYZ` lines, one row wide when horizontal; whether an unclipped `GVPOLY`'s two steppers agree on a steep line's rows was not worked out.
It is neither skipped nor an error.
`vm.rs` emits it as a line, which the renderer draws one Mode 13h pixel wide at any distance, as it draws `ZLINETO` (section 8.10): one pixel per row when `|dy| > |dx|` and per column otherwise, both ends included.
For steep lines and a top-clipped `GVPOLY` that is the reading above; for a shallow `POLYZ` it is one pixel per column where the reading gives a run about `|dx/dy|` wide per row, which covers about the same pixels (not compared pixel for pixel).
Two coincident vertices draw nothing where `PLAYONE` draws a pixel, and a `GVPOLY` line takes the mean shade level, not a gradient.
No parity reference film is known to place a shape with a two-vertex polygon ([`sod-opcode-coverage.md` § 2.1](../formats/sod-opcode-coverage.md#21-the-side-view-census-shapes-that-do-not-decode-whole)), so the score changes in section 8.10 are taken to come from `ZLINETO` lines.

_Source: [two-vertex polygons read](../../work/2026-11/393_two-vertex-polygons/journal.md#2026-11-11-the-two-vertex-polygon-read-statically)._

_Source: [the polygon span builder read for a facing test](../../work/2026-11/850_playone-back-face-cull/journal.md#2026-11-20-the-polygon-span-builder-read-for-a-facing-test)._

Lines, polygon spans, the back-face span test and the polygon clipper (sections 8.10 to 8.13) are in [`sod-vm-lines-spans.md`](sod-vm-lines-spans.md).

## Ruled out

The entries' full text, switches and positive controls included, is in [the journal](../../work/2026-11/distill-sod-vm-generators/journal.md#2026-11-22-the-ruled-out-entries-in-full).

* **`OP_BLOCK` as a cube of half-side `size`** (section 8.8, [#1032](https://github.com/neilsh/stunt-reel/issues/1032)): it matches the square only face on; `0xA405`'s screen square raised `bomb`'s far-town ticks by 0.0118 SSIM over it ([the block square swept](../../work/2026-12/1425_block-square/journal.md#2026-12-01-the-block-square-swept-over-the-seven-films)).
* **`OP_SPHERE` faces wound counter-clockwise from outside**, the winding before #272 (section 8.8): only each sphere's far half draws, and near tree crowns draw hollow ([the sphere winding scored](../../work/2026-11/479_perfdisk-sliced-streamer/journal.md#2026-11-17-the-sphere-winding-scored-and-seen-beside-the-capture)).

## 10. Open questions

* **The other generators** (section 8.8, [#272](https://github.com/neilsh/stunt-reel/issues/272)).
  Every generator but `OP_VEC`, which has none, is read against its handler (the slot combiners `0xBCE0`, `0xBDC7`, `0xBDA5`, `0xBE7D` not read), and the type-8 trees are checked against `INTRO.FLM`; the disc's questions are in [`sod-vm-perfdisk.md`](sod-vm-perfdisk.md#open-questions).
  _Source: [the questions closed](../../work/2026-11/distill-sod-vm-generators/journal.md#2026-11-22-the-open-questions-as-they-stood)._
  Open: whether the archives outside this data root (the full `siarchive`) hold type 6.
