---
summary: "The 107-opcode `.SOD` table ([FMT-SOD-OPCODES]), `OP_TAP` and `OP_ANIMATE` semantics, the facing flags, the shape assembler's macro encodings, and si-tools readings as hypotheses."
---
# `.SOD` Opcode Reference

This is the opcode-level companion to [`sod.md`](sod.md): the 107-opcode table, the semantics established for individual opcodes, and the community readings of opcodes not yet traced in the binary.
The general VM model (registers, accumulator, transform stack) is lab-notebook evidence in [`playone-exe/sod-vm.md`](../playone-exe/sod-vm.md#execution-model), with dispatch; the implementation queue for unhandled opcodes is [`sod-opcode-coverage.md`](sod-opcode-coverage.md).
Byte layouts of the container are in [`sod.ksy`](sod.ksy).

---

## 1. The Authoritative 107-Opcode Reference Table (`# [FMT-SOD-OPCODES]`)

In the original x86 16-bit real-mode Assembly Line engine, the SOD virtual machine dispatched bytecode instructions through an internal jump table where every handler entry was spaced by **9 bytes**.
Consequently, **every opcode `PLAYONE` dispatches is an exact multiple of 9** ($\text{Opcode} = \text{Index} \times 9$).
Two constants in `SOD.H` and `vm.rs` are not: `0x000C` (`OP_ID`) is the header magic, which `vm.rs` also skips when it meets it mid-stream, and `0x004B` (`OP_VEC`, `SOD.H:35`) has no handler slot: in the unpacked image the table sits at `0x8246` (runtime `CS:0x1316`), and the bytes at `+0x0C` and `+0x4B` are gap filler (`26 C7 44`), not `E9` jumps (`[Bounded Observation]`, static).
Neither is a dispatched opcode, so neither appears below.
The two builds of `PLAYONE.EXE` agree on every opcode up to `0x0333`.
The table numbers the Patch #3 build, whose handlers from `0x033C` up do what the names say; the unpatched build has one more slot, `0x033C`, which `SOD.H` does not name, and its opcode `n` from `0x0345` up is the table's `n - 9` (`[Established]`, static).
No `.SOD` stream the census walks reaches an opcode above `0x0333`, and the patch changed none ([`patch3.md` § 4.1](../playone-exe/patch3.md#41-the-patched-build-has-one-dispatch-slot-fewer)):

| Index | Opcode (Hex) | Opcode (Dec) | Mnemonic | Operands & Memory Signature | Semantic Description |
| :---: | :---: | :---: | :--- | :--- | :--- |
| **0** | `0x0000` | 0 | `OP_CLRV` | *none* | Clear accumulator: `cur_vert = [0, 0, 0]` |
| **1** | `0x0009` | 9 | `OP_GETV` | `reg_off: u16` | Load register: `cur_vert = regs[reg]` |
| **2** | `0x0012` | 18 | `OP_PUTV` | `reg_off: u16` | Store register: `regs[reg] = cur_vert` |
| **3** | `0x001B` | 27 | `OP_INTV` | `reg_off: u16` | Interpolate midpoint: `cur_vert = (cur_vert + regs[reg])/2` |
| **4** | `0x0024` | 36 | `OP_ADDV` | `reg_off: u16` | Vector addition: `cur_vert += regs[reg]` |
| **5** | `0x002D` | 45 | `OP_SUBV` | `reg_off: u16` | Vector subtraction: `cur_vert -= regs[reg]` |
| **6** | `0x0036` | 54 | `OP_NEGV` | *none* | Vector negate: `cur_vert = -cur_vert` |
| **7** | `0x003F` | 63 | `OP_SHLV` | `shift: u16` | Vector left shift: `cur_vert <<= shift` |
| **8** | `0x0048` | 72 | `OP_SHRV` | `shift: u16` | Vector arithmetic right shift: `cur_vert >>= shift` |
| **9** | `0x0051` | 81 | `OP_BLOKADD` | `src: u16, dst: u16, count: u16` † | Block add: `regs[dst+i] = regs[src+i] + cur_vert` |
| **10** | `0x005A` | 90 | `OP_BLOKNEG` | `src: u16, dst: u16, count: u16` † | Block negate: `regs[dst+i] = -regs[src+i]` |
| **11** | `0x0063` | 99 | `OP_IPG` | `type: u16, ...dims, reg: u16` | Procedural primitive generator: types 0, 2, 4, 6, 8 ([§ 2.1](#21-procedural-primitive-generator-op_ipg-0x0063)) |
| **12** | `0x006C` | 108 | `OP_CHECKPOINT`| *unknown* | Debug / synchronization checkpoint |
| **13** | `0x0075` | 117 | `OP_VECTORS` | `count: u16, reg: u16, count*3 words` | Batch upload 3D vectors into registers |
| **14** | `0x007E` | 126 | `OP_PUSHCENTRE`| *none* | Push rotation center origin onto stack |
| **15** | `0x0087` | 135 | `OP_POPCENTRE` | *none* | Pop rotation center origin from stack |
| **16** | `0x0090` | 144 | `OP_MOVECENTRE`| `reg_off: u16` | Move rotation center to `regs[reg]` |
| **17** | `0x0099` | 153 | `OP_PERS` | `count: u16, start_reg: u16` | Perspective divide 3D vectors into screen space; the count comes first ([§ 2.7](#27-the-shape-assemblers-macros)) |
| **18** | `0x00A2` | 162 | `OP_MOVETO` | `reg_off: u16` | Move pen to vertex `regs[reg]` |
| **19** | `0x00AB` | 171 | `OP_LINETO` | `reg_off: u16` | Draw line from pen to vertex `regs[reg]` |
| **20** | `0x00B4` | 180 | `OP_LINECOL` | `color: u16` | Set active line color index (`0..=255`) |
| **21** | `0x00BD` | 189 | `OP_ZLINETO` | `reg_off: u16` | One-pixel line from the pen register to `regs[reg]` (no depth test in `PLAYONE`) |
| **22** | `0x00C6` | 198 | `OP_HUGELINETO`| `reg_off: u16` | Extended coordinates line drawing |
| **23** | `0x00CF` | 207 | `OP_VLINETO` | `reg_off: u16` | Vertical axis constrained line drawing |
| **24** | `0x00D8` | 216 | `OP_VOTEVIS` | `face: u16` | Vote facet visible in culling accumulator |
| **25** | `0x00E1` | 225 | `OP_VOTEHID` | `face: u16` | Vote facet hidden in culling accumulator |
| **26** | `0x00EA` | 234 | `OP_POLY` | `count: u16, ...regs` | Unsorted flat polygon emission |
| **27** | `0x00F3` | 243 | `OP_POLYZ` | `count: u16, ...regs` | Depth-sorted flat polygon emission |
| **28** | `0x00FC` | 252 | `OP_SPHERE` | `center_reg: u16, radius: u16` | Procedural sphere primitive; `radius` is in register (vertex) units. Tree crowns use it: 19 per tree in `CTRY.ALL` `0x0504`/`0x0507` (1,399 and 933 placements), radius 600 to 1,100 at scale index 10 (crowns of about 1.2 to 2.1 m). `FreeFlight/src/siobj.cpp` leaves it unimplemented. `PLAYONE` draws it as a filled screen disc (`0x9DB5`, `0xCF39`), and so does the renderer, from one polygon of four corners the Rust VM emits per sphere ([`sod-vm-screen-shapes.md`](../playone-exe/sod-vm-screen-shapes.md#op_sphere-the-screen-disc)) |
| **29** | `0x0105` | 261 | `OP_DISC` | `center_reg: u16, radius: u16` | Flat circular disc primitive |
| **30** | `0x010E` | 270 | `OP_PERFDISK` | `center_reg: u16, radius: u16, axis_reg: u16` | Two-sided disc of `radius` about `center_reg`, normal `center − axis` (handler `0xA040`, [`sod-vm-perfdisk.md`](../playone-exe/sod-vm-perfdisk.md#op_perfdisk-and-the-disc)) |
| **31** | `0x0117` | 279 | `OP_SIDE` | `...` | Cylindrical side primitive |
| **32** | `0x0120` | 288 | `OP_INITDISC` | `...` | Disc rasterizer initialization |
| **33** | `0x0129` | 297 | `OP_FILLCOL` | `color: u16` | Set active polygon fill color index (`OP_COLOR`) |
| **34** | `0x0132` | 306 | `OP_NORMALS` | `start_reg: u16, count: u16, ...faces` | Compute surface normal vectors for faces |
| **35** | `0x013B` | 315 | `OP_MISTY` | `...` | Distance fog / atmospheric haze attenuation |
| **36** | `0x0144` | 324 | `OP_SHADE1` | `normal_reg: u16, ramp: u16` | Front-facing directional lighting ramp |
| **37** | `0x014D` | 333 | `OP_SHADE2` | `normal_reg: u16, ramp: u16` | Back-facing directional lighting ramp |
| **38** | `0x0156` | 342 | `OP_SHADES` | `count: u16, ...triplets` | Batch upload lighting normal vectors: each writes the shade word `s = -clamp((N . L) >> 16, +-0x3FFF)` (`PLAYONE` `0x9481`) that the `SHADE*` and `GVPOLY*` opcodes read. Applied with the world light `L = (99, 32766, -17)` in the raw model frame (`[Supported Inference]`, [`sod-vm.md`](../playone-exe/sod-vm.md#polygon-colour-at-shade-time)); `siobj.cpp` discards them |
| **39** | `0x015F` | 351 | `OP_GOURAUD` | `...` | Smooth Gouraud-shaded polygon |
| **40** | `0x0168` | 360 | `OP_SHADEPOLY`| `count: u16, regs..., (ramp << 8) \| count: u16, shades...` | Normal-lit shaded polygon (`OP_GVPOLY`) |
| **41** | `0x0171` | 369 | `OP_AIRBRUSH` | `...` | Dithered / airbrushed soft shadow polygon |
| **42** | `0x017A` | 378 | `OP_IFVIS` | `flag: u16, size: u16` | Run the next `size` bytes only if facing flag `flag` is set, i.e. the face points at the eye |
| **43** | `0x0183` | 387 | `OP_BVIS` | `flag: u16, size: u16` | Run the next `size` bytes only if facing flag `flag` is clear |
| **44** | `0x018C` | 396 | `OP_SORTON` | `first: u16, second: u16, flag: u16` | Run two branches in the order facing flag `flag` picks, then continue at `first` ([§ 2.5](#25-bsp-sorting--two-sided-visibility-logic--fmt-sod-ifvis)) |
| **45** | `0x0195` | 405 | `OP_RETURN` | *none* | Return from subroutine / end display list (`OP_END`) |
| **46** | `0x019E` | 414 | `OP_GOTO` | `rel_offset: i16` | Unconditional relative jump: $PC += \text{offset}/2 - 1$ |
| **47** | `0x01A7` | 423 | `OP_GOSUB` | `rel_offset: i16` | Call subroutine: push return PC, jump to target |
| **48** | `0x01B0` | 432 | `OP_REJVEC` | `first: u16, count: u16, count × (p, b, e)` | Facing flags from a normal given as two registers |
| **49** | `0x01B9` | 441 | `OP_REJ3D` | `first: u16, count: u16, count × (a, b, c)` | Facing flags from the cross product of three registers (`OP_REJ`) |
| **50** | `0x01C2` | 450 | `OP_REJ2D` | `first: u16, count: u16, count × (a, b, c)` | Facing flags from the screen winding of three projected registers |
| **51** | `0x01CB` | 459 | `OP_HUGEREJ3D`| `...` | Large-scale scenery bounding box culling |
| **52** | `0x01D4` | 468 | `OP_FRACTAL` | `...` | Procedural fractal terrain generator |
| **53** | `0x01DD` | 477 | `OP_ROTY` | `angle_bam: u16` | Rotate around Y axis by 16-bit BAM angle |
| **54** | `0x01E6` | 486 | `OP_PUSHRELMAT`| *none* | Push relative orientation matrix onto stack |
| **55** | `0x01EF` | 495 | `OP_POPRELMAT` | *none* | Pop relative orientation matrix from stack |
| **56** | `0x01F8` | 504 | `OP_ANIMATE` | `reg_off: u16, size: u16, selector: u16, resource_count: u16, resource_ids: u16[resource_count]` | Draws frame `(count × bank word) >> 16` of its image table as a square centred on the projected register (`# [FMT-SOD-ANIMATE]`); `selector` names the bank word, `0x16` the slot's `.FLM` animate word. |
| **57** | `0x0201` | 513 | `OP_HUGEVECS` | `...` | Large-coordinate vector ingest |
| **58** | `0x020A` | 522 | `OP_HUGEPERSPEC`| `...`| Large-coordinate perspective divide |
| **59** | `0x0213` | 531 | `OP_HUGEPOLY` | `...` | Large-scale scenery polygon |
| **60** | `0x021C` | 540 | `OP_REJHUGEPOLY`| `...`| Large-scale scenery rejection |
| **61** | `0x0225` | 549 | `OP_GNDHUGEPOLY`| `...`| Ground terrain mesh polygon |
| **62** | `0x022E` | 558 | `OP_TAP` | `reg_off: u16, count: u16, count × anchor_offset: u16` | Load anchor points into the vertex register bank (`# [FMT-SOD-TAP]`) |
| **63** | `0x0237` | 567 | `OP_HUGETAP` | *unimplemented* | Dispatches to `int3` in `PLAYONE.EXE`; no encoding established |
| **64** | `0x0240` | 576 | `OP_POLYSL` | `...` | Sliced polygon geometry |
| **65** | `0x0249` | 585 | `OP_POLYZSL` | `...` | Depth-sorted sliced polygon |
| **66** | `0x0252` | 594 | `OP_SPHERESL` | `...` | Sliced sphere primitive |
| **67** | `0x025B` | 603 | `OP_DISCSL` | `...` | Sliced disc primitive |
| **68** | `0x0264` | 612 | `OP_PERFDISCSL`| `...` | Sliced disc primitive; traced: the same builder `0xA08E` as `OP_PERFDISK`, storing the span table's start at `work:0x423E + n` instead of filling ([`sod-vm-perfdisk.md`](../playone-exe/sod-vm-perfdisk.md#op_perfdisk-and-the-disc)) |
| **69** | `0x026D` | 621 | `OP_SIDESL` | `...` | Sliced cylinder side primitive |
| **70** | `0x0276` | 630 | `OP_PUSHSL` | `...` | Push slicing plane onto stack |
| **71** | `0x027F` | 639 | `OP_POPSL` | `...` | Pop slicing plane from stack |
| **72** | `0x0288` | 648 | `OP_DISPSL` | `...` | Display sliced mesh geometry |
| **73** | `0x0291` | 657 | `OP_INTSL` | `...` | Slicing plane intersection |
| **74** | `0x029A` | 666 | `OP_SUBSL` | `...` | Slicing plane subtraction |
| **75** | `0x02A3` | 675 | `OP_ADDSL` | `...` | Slicing plane addition |
| **76** | `0x02AC` | 684 | `OP_DUPSL` | `...` | Duplicate slicing plane |
| **77** | `0x02B5` | 693 | `OP_SHADE16` | `norm: u16, ramp: u16` | 16-level directional lighting ramp sample: sets the polygon colour from the ramp `base` and the per-normal shade `OP_SHADES` wrote (`[Hypothesis]`, [`sod-vm.md`](../playone-exe/sod-vm.md#polygon-colour-at-shade-time)) |
| **78** | `0x02BE` | 702 | `OP_GVPOLY16` | `count: u16, regs..., (ramp << 8) \| count: u16, shades...` | 16-level shaded polygon emission |
| **79** | `0x02C7` | 711 | `OP_SHADE216` | `norm: u16, ramp: u16` | 16-level back-facing lighting ramp sample |
| **80** | `0x02D0` | 720 | `OP_DOT` | `reg_off: u16` | Draw single point / pixel dot at `regs[reg]` |
| **81** | `0x02D9` | 729 | `OP_BLOCK` | `reg_off: u16, size: u16` | Draw a filled screen square about `regs[reg]`, its half-side `size` projected as `OP_SPHERE`'s radius ([`sod-vm-screen-shapes.md`](../playone-exe/sod-vm-screen-shapes.md#op_block-the-screen-square)) |
| **82** | `0x02E2` | 738 | `OP_ROTX` | `angle_bam: u16` | Rotate around X axis by 16-bit BAM angle |
| **83** | `0x02EB` | 747 | `OP_ROTZ` | `angle_bam: u16` | Rotate around Z axis by 16-bit BAM angle |
| **84** | `0x02F4` | 756 | `OP_BVLT` | `reg: u16, val: i16, rel_off: i16` | Branch if vector coordinate is less than threshold |
| **85** | `0x02FD` | 765 | `OP_BVGT` | `reg: u16, val: i16, rel_off: i16` | Branch if vector coordinate is greater than threshold |
| **86** | `0x0306` | 774 | `OP_WIDELINE` | `p1: u16, p2: u16, width: u16` | Thick anti-aliased or multi-pixel wire line |
| **87** | `0x030F` | 783 | `OP_SPLITQUAD`| `...` | Split quadrilateral into two triangles |
| **88** | `0x0318` | 792 | `OP_BZLT` | `reg_off: u16, val: i16, size: u16` | Run the next `size` bytes, counted from the size word, only while `regs[reg]`'s view depth, halved and lens-shifted as the `SP_1NODE` gate's, exceeds `val` ([`sod-vm-facing.md`](../playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis)) |
| **89** | `0x0321` | 801 | `OP_SCALEIT` | `scale_idx: u16` | Dynamic runtime scale modification |
| **90** | `0x032A` | 810 | `OP_SPRITE` | `sprite_id: u16, reg: u16` | Billboarding decal sprite billboard |
| **91** | `0x0333` | 819 | `OP_TEXTURE` | 5 words when `work:0x806B` is clear (`0x97CC` skips ten bytes) | Texture-mapped quad polygon with fixed corner coordinates (handler `0x97AA`); the layout is not read ([§ 2.7](#27-the-shape-assemblers-macros)) |
| **92** | `0x033C` | 828 | `OP_VECELLIPSE`| `...` | Vector elliptical arc |
| **93** | `0x0345` | 837 | `OP_VECELLSL` | `...` | Sliced vector ellipse |
| **94** | `0x034E` | 846 | `OP_LETTER` | *unimplemented* | Dispatches to `int3` in both builds of `PLAYONE.EXE`; no encoding established |
| **95** | `0x0357` | 855 | `OP_VECTORS2D`| `count: u16, ...` | 2D UI screen vector ingest |
| **96** | `0x0360` | 864 | `OP_CLR2D` | *none* | Clear 2D vector accumulator |
| **97** | `0x0369` | 873 | `OP_GET2D` | `reg: u16` | Load 2D vector register |
| **98** | `0x0372` | 882 | `OP_PUT2D` | `reg: u16` | Store 2D vector register |
| **99** | `0x037B` | 891 | `OP_INT2D` | `reg: u16` | 2D vector interpolation |
| **100** | `0x0384` | 900 | `OP_ADD2D` | `reg: u16` | 2D vector addition |
| **101** | `0x038D` | 909 | `OP_SUB2D` | `reg: u16` | 2D vector subtraction |
| **102** | `0x0396` | 918 | `OP_SHL2D` | `shift: u16` | 2D vector left shift |
| **103** | `0x039F` | 927 | `OP_SHR2D` | `shift: u16` | 2D vector right shift |
| **104** | `0x03A8` | 936 | `OP_BLOKADD2D`| `...` | 2D block vector addition |
| **105** | `0x03B1` | 945 | `OP_CIRCLE` | `center: u16, r: u16` | 2D circle outline |
| **106** | `0x03BA` | 954 | `OP_CIRCLESL` | `...` | Sliced circle outline |

† Operand reading is disputed by si-tools; see [§ 3.1](#31-operand-order-disagreements).

---

## 2. Opcode Semantics

### 2.1 Procedural Primitive Generator (`OP_IPG`, 0x0063)

`[Established]` — handlers `0x965F` and the subtype table at `work:0x1954`, read statically; corner orders and signs in [`sod-vm-generators.md`](../playone-exe/sod-vm-generators.md#model-frame-the-other-generators).

Writes vertices centred on the local origin:
- **Type 0 (Cube / Cuboid):** Operands `dx: i16`, `dy: i16`, `dz: i16`, `start_reg: u16`.
  Emits 8 vertices spanning $[\pm dx, \pm dy, \pm dz]$ into `regs[start .. start + 7]`.
- **Type 2 (Ground Quad):** Operands `dx: i16`, `dz: i16`, `start_reg: u16`.
  Emits 4 horizontal vertices at $y = 0$ into `regs[start .. start + 3]`.
- **Type 4 (Object Bucket):** One operand, the offset of a pending-object list; writes no register.
- **Type 6 (Streamer):** No operand; writes registers 4..10 from the global tick.
- **Type 8 (Vertical Quad):** Operands `dx: i16`, `dy: i16`, `start_reg: u16`.
  Emits 4 vertical vertices at $z = 0$ into `regs[start .. start + 3]`.

### 2.2 Raw Vertex Array Upload (`OP_VECTORS`, 0x0075)

`[Supported Inference]` — as for `OP_IPG`.

Loads a batch of $N \times (x, y, z)$ 16-bit integer triplets from the bytecode stream into contiguous registers starting at `start_reg`.
Each triplet is multiplied by `scale_factor` and offset by `ground_y_offset`.

### 2.3 Terrain Anchor Load (`OP_TAP`, `0x022E`) (`# [FMT-SOD-TAP]`)

`[Established]` — handler at `CS:0x3E58`, dispatch entry at `CS:0x1544`.

`OP_TAP` resolves terrain points rather than emitting geometry directly:

```text
OP_TAP (0x022E)
  reg_off : u16        ; byte offset into the 12-byte vertex arena
  count   : u16        ; number of anchor records (1..=64 in practice 2 or 3)
  anchors : u16[count] ; byte offsets into the 28-byte anchor table
```

- The operand width is **variable**: `2 + count` words.
- Each `anchor_offset` is a multiple of 28 and points four bytes before the 28-byte record (`record = table + offset + 4`); the table has a four-byte header.
- Record layout: `x: i16` at `+0`, `y: i16` at `+2`, `z: i16` at `+4`, then runtime transform cache and projection fields through `+0x1B`.
- `PLAYONE.EXE` transforms the record through the current 3×3 matrix, caches the 32-bit result per frame, shifts by `[0x806E]`, subtracts the view origin, and writes `x/y/z` into `regs[reg_off/12 + i]`.
- The reconstruction applies the `[I1]` basis mapping `(-x, -y, z)` and treats sentinel elevations `|y| >= 32000` as zero; see [`research/playone-exe/sod-vm-tap.md`](../playone-exe/sod-vm-tap.md).
- The anchor table is **external** to `.ALL`: it is the same 28-byte record array indexed by `ANCHORPT.DAT` / `MAP.BIN` terrain patches.
  A model that uses TAP cannot decode without it.

Corpus: 2,413 stop sites across 14 unique model payloads; every operand is a multiple of 28.
CTRY chunks `0x0402`–`0x0408` reference anchors 141–193.

### 2.4 Animation Resource Draw (`OP_ANIMATE`, `0x01F8`) (`# [FMT-SOD-ANIMATE]`)

`[Established]` for the operands, the frame selection and the blit, static ([`playone-exe/sod-animate.md`](../playone-exe/sod-animate.md), which holds the evidence).

```text
OP_ANIMATE (0x01F8)
  vertex_reg_off : u16
  size           : u16
  selector       : u16
  resource_count : u16
  resource_ids   : u16[resource_count]
```

`vertex_reg_off` addresses the 12-byte vertex arena.
`selector` is a byte offset into the word bank at `work:0x810E` that `ROTX`, `ROTY` and `ROTZ` also read; the frame is `resource_ids[(resource_count × word) >> 16]`.
Selector `0x16` is the drawn slot's `.FLM` `animate` word, interpolated between keys; `0x10` is the film clock times 4,096.
The chosen image is stretched to a square `size` units across at the register's depth (the screen size `OP_SPHERE` gives a sphere of radius `size`), centred on the projected register, with index 0 transparent and no depth test.
In the shadow pass, or when the register's flag is set, the record is skipped whole.
It emits a raster draw, not a polygon or a joint rotation.

### 2.5 BSP Sorting & Two-Sided Visibility Logic (`# [FMT-SOD-IFVIS]`)

`[Established]` for the handlers, static ([`playone-exe/sod-vm-facing.md`](../playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis), Q-SOD-01 in [`sod.md`](sod.md#4-open-questions--analysis-backlog)); the macro-source reading below agrees with them.

Because 1992 DOS real-mode software lacked hardware depth buffers:
- `REJ` (`0x01B9`), `REJVEC` (`0x01B0`) and `REJ2D` (`0x01C2`) write one facing flag per face into `work:0x7C68`, starting at byte offset `first`: set when the face points at the eye.
- `SORTON` (0x018C, operands `first, second, flag`): runs two branches in the order facing flag `flag` picks, then continues at the first operand's address plus `first`.
  While the flag is set it runs the branch after the operands first, then the one at the second operand's address plus `second`; while clear it runs them in the other order ([`sod-vm-facing.md`](../playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis)).
- `OP_IFVIS <face>` (0x017A) / `OP_BVIS <face>` (0x0183): run the section when flag `<face>` is set (`OP_IFVIS`) or clear (`OP_BVIS`); otherwise skip `size` bytes counted from the size word ([`sod-vm-facing.md`](../playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis)).
  The operand is a flag offset, not a condition code: there is no distance form.
- `OP_BZLT <reg> <val>` (0x0318): the in-shape depth gate.
  It skips its section, `size` bytes from the size word, while the register's view depth is at most `val` scaled as the `SP_1NODE` gate scales depth, so the section is the far form.
- The shape assembler's `ifvis f` … `ifnot` … `ifend` ends the first branch with a forward `GOTO` over the second, inside the `IFVIS` section ([§ 2.7](#27-the-shape-assemblers-macros)).
  `PLAYONE` reaches the second branch only by skipping the section, so `vm.rs` decodes the bytes a forward `GOTO` ending a facing-gated section jumps over under the opposite gate (`[Supported Inference]`); a `BZLT` section and a flag no `REJ` set keep the jump, and no shape in `SUPERSET.ALL` has one; of the loose SITools BINs only `TESTTEXT.BIN` does, and its walk stops at `TEXTURE` first.
  _Source: [the else branch the decoder dropped](../../work/2026-12/1666_sod-macro-source/journal.md#2026-12-02-the-else-branch-the-decoder-dropped)._
- The reconstruction decodes every one of these into `VisibilityCondition::FacesEye` or `VisibilityCondition::BeyondDepth`, evaluated per frame.
  No census walk of a stock shape reaches `REJVEC`, `REJ2D`, `BVIS` or `BZLT` ([`sod-vm-facing.md`](../playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis)).

### 2.6 `OP_MOVETO` / `OP_ZLINETO` / `OP_LINECOL` / `OP_DOT` in the reconstruction

Each takes a single operand word (confirmed by `FreeFlight/src/siobj.cpp`, which only consumes one word and draws nothing, and by the VM walking whole chunks without desync).
`MOVETO`, `ZLINETO`, `LINECOL` and `DOT` are read in `PLAYONE` ([`sod-vm-lines.md`](../playone-exe/sod-vm-lines.md#lines-moveto-zlineto-and-linecol), `[Established]` static, unpatched image): `MOVETO reg_off` makes register `reg_off / 12` the pen, `ZLINETO reg_off` draws a one-pixel Bresenham line from the pen register to that register and makes it the pen, and `LINECOL color` sets the line colour.
The VM takes the pen's point at `MOVETO` time and draws each segment as a line the renderer makes one pixel wide on screen, in the line colour (the fill colour until `LINECOL` is seen).
`DOT reg_off` plots one pixel at register `reg_off / 12`'s screen point in the line colour ([`sod-vm-lines.md`](../playone-exe/sod-vm-lines.md#dots-dot), `[Established]` static); the VM draws it as a line of two coincident endpoints, which the renderer draws as that pixel.
Whether `LINECOL` is reset per chunk is `[Unknown]`.

### 2.7 The shape assembler's macros

`SITools/OBJECTS/Planes/` holds Stunt Island's own MASM shape sources (`.SOD`), 17 of them with a compiled `.BIN` beside them.
Ten are shipped bytes: `BULLET.BIN` is `GAME.RES` item 0, `EXP1`..`EXP8.BIN` items 4 to 11 and `SMOKE.BIN` item 12; they read, macro to bytes (`[Established]` for the shipped ten, static):

| Macro | Bytes | Note |
| :--- | :--- | :--- |
| `objdef name,a,b,s[,of_flat]` | header `0x000C, a, b, (flags << 8) \| s, 0` | `of_flat` is `header_flags` bit 0 ([`sod.md` § 2.1](sod.md#21-10-byte-header-binary-layout--fmt-sod-header)) |
| `cmd <op r, …>` | one opcode and operand word per item | registers as byte offsets, `r × 12` |
| `vectors r` / `vec x,y,z` … / `thatsall` | `VECTORS n, r × 12`, then the triples as written | the macro names the first register; `thatsall` supplies the count |
| `perspec s,n` | `PERS n, s` | the count is the first word, as `DECODE.C` reads it |
| `animate r,w,var,<ids>` | `ANIMATE r × 12, w / 2, var, n, ids` | `animatevar` is bank word `0x16`, `smokevar` `0x10`; the stored size is half the macro's |
| `linecol c`, `moveto r`, `zlineto r`, `return` | `LINECOL c`, `MOVETO r × 12`, `ZLINETO r × 12`, `RETURN` | |

The unshipped `TESTTEXT` and `TESS` pairs add, `[Bounded Observation]`: `ipg cuboid,dx,dy,dz,r` is `IPG 0, dx, dy, dz, r × 12`; `rej3d f` with `face a,b,c` lines is `REJ f, n, a × 12, b × 12, c × 12`; `vpolyz f,c,<pts>` is `IFVIS f, size`, `COLOR c`, `POLYZ n, pts`; and `ifvis f` … `ifnot` … `ifend` is `IFVIS f, size`, the first branch, then `GOTO` over the second, its target the operand's address plus the offset ([§ 2.5](#25-bsp-sorting--two-sided-visibility-logic--fmt-sod-ifvis)).
`SOD.H` names `0x017A` `bhid` and `0x0183` `bvis`, the branch taken when the face is hidden or visible.
Three sets of these files are not the shipped format, so they say nothing about the shipped opcodes:
- `CURTISS.BIN` and `HANGLIDE.BIN` are not assemblies of their sources: their registers, constants and shading differ.
- `TESTTEXT`'s `texture <regs>,<uv>,id` takes 3n + 3 operand words, where the shipped handler skips five.
- The `TESS` BINs open with `0x000E` ([`sod.md` § 2.1](sod.md#21-10-byte-header-binary-layout--fmt-sod-header)), and `TTESS`'s `texture3` assembles to `0x02BE`, the shipped `GVPOLY16` slot, with no shade words: they were built against another opcode table.

_Source: [the SITools macro sources against their compiled BINs](../../work/2026-12/1666_sod-macro-source/journal.md#2026-12-02-the-sitools-macro-sources-against-their-compiled-bins); [the TESS header word and the shipped TEXTURE handler](../../work/2026-12/1666_sod-macro-source/journal.md#2026-12-02-the-tess-header-word-and-the-shipped-texture-handler)._

---

## 3. Community Semantics from si-tools

`[Hypothesis]`

Alberto Marnetto's MIT-licensed [`si-tools/sod-decoder`](https://github.com/AlbertoMarnetto/si-tools/tree/master/sod-decoder) (2026, a C++ rewrite of FreeFlight's `siobj.cpp`) decodes the opcodes whose geometry it exports and skips the rest by a one-word default.
Its readings are leads only: confirm each one against the opcode's `PLAYONE.EXE` handler (reached through the dispatch slots in [`sod-vm.md`](../playone-exe/sod-vm.md#dispatch)) before `vm.rs` implements it.
Where it disagrees with the operand reading assumed for the census skips ([`sod-opcode-coverage.md` § 1](sod-opcode-coverage.md#1-summary)), the disagreement is marked.

Only **stream constraints** are recorded here — readings that must match the byte stream for any parse to succeed.
A decoder that omits shading, culling or projection says nothing about the engine, and none of those omissions are kept (section 3.3).

| Opcode | si-tools reading | Against coverage § 1 |
| :--- | :--- | :--- |
| `PUSHCENTRE` / `POPCENTRE` | Push and pop the relative origin `relpos`, which is added to every emitted vertex | agrees |
| `MOVECENTRE` | `relpos += register[reg_off / 12]` | agrees |
| `PUSHRELMAT` / `POPRELMAT` | Push and pop a 3×3 matrix that `VECTORS` applies to raw input points | agrees |
| `ROTX` / `ROTY` / `ROTZ` | The operand is a **variable byte offset** (`variable[w / 2]`), not an immediate; the variable is a 16-bit angle, 65,536 to a turn, looked up as `angle >> 4` in a 4,096-entry table, its rotation post-multiplied into the matrix ([`sod-vm-generators.md`](../playone-exe/sod-vm-generators.md#model-frame-cube-corners-and-op_vectors)) | **differs**: coverage § 1 assumes an immediate `angle_bam` |
| `BVLT` / `BVGT` | `reg` is a **variable byte offset**; branch when `variable <= val` (`BVLT`) or `variable >= val` (`BVGT`), unsigned | **differs**: coverage § 1 reads `reg` as a register. `BVGT` confirmed at its handler `0x9C23`: the variable is the angle-bank word `work:0x810E + reg` ([`angle-bank.md`](../playone-exe/angle-bank.md) § 4) |
| `BZLT` | Branch when the register's local Z `<= val - relpos.z`; the handler's `shift` scaling is not modelled | not in coverage § 1; the handler (`0x9BE5`) compares view depth, not local Z, with `val >> work:0x806F` ([`sod-vm-facing.md`](../playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis)) |
| `GOTO` / `GOSUB` | Target = address of the operand word + `rel_offset` bytes; `GOSUB` runs the target until `RETURN` | agrees; coverage § 1 leaves the base unstated |
| `SHADE1` | Two operand words, no geometry | agrees |
| `ANIMATE` | `point_reg`, `radius / 2`, `variable offset`, `count`, then `count` words | agrees with [`sod-animate.md`](../playone-exe/sod-animate.md) |
| `REJ` | `face_base`, `count`, then `count` register triples; backface test truncates the cross-product components to 16 bits before the dot product (`getnorm` / `reject3d`) | not in coverage § 1 |
| `GVPOLY` | Colour in the high byte of the trailing word, then one shade word per vertex | not in coverage § 1 |
| `IPG` types 0, 2, 8 | Cube, ground quad and XY quad; fill registers only, draw no faces | not in coverage § 1 |

### 3.1 Operand-Order Disagreements

`[Hypothesis]` — two readings that contradict § 1.
None of the opcodes is reached by any of the corpus models in [`sod-opcode-coverage.md` § 3](sod-opcode-coverage.md#3-census), so no render depends on them: this is a note for whoever implements a handler, not a work item.
`PERFDISK` and `SORTON`, which the corpus does reach, have left the table (below).

| Opcode | § 1 / § 2.5 says | si-tools reads | Source |
| :--- | :--- | :--- | :--- |
| `BLOKADD` (`0x0051`), `BLOKNEG` (`0x005A`) | `src, dst, count` | `count, dest/12, src/12` | `siobj_lib.cpp:900-939` |
| `SHADES` (`0x0156`) | `count, ...triplets` | Two leading words (the first discarded, the second is the count), then 3 words per entry | `siobj_lib.cpp:1235-1244` |

`PERFDISK` (`0x010E`) left this table: si-tools read one radius and an orientation register where § 1 had two radii, and the handler `0xA040` bears it out, with the radius second and the axis register third ([`sod-vm-perfdisk.md`](../playone-exe/sod-vm-perfdisk.md#op_perfdisk-and-the-disc)).

`SORTON` (`0x018C`) left it too: si-tools read a block size and two skipped words where § 1 had a plane and two offsets, and the handler `0x9183` reads `first, second, flag` and orders the two branches by the facing flag `flag` ([`sod-vm-facing.md`](../playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis)).

`SHADE2` (`0x014D`) and `SHADE216` (`0x02C7`) have no case at all and take the one-word default, so their silence is not evidence of a one-word operand.

### 3.2 Primitive Recipes

`[Hypothesis]` — geometry si-tools generates, not observed in `PLAYONE`:

* `SPHERE` is a 12-vertex, 20-triangle icosahedron at exactly `1.0 × radius`, radius used raw (not multiplied by the shape scale), vertices `centre + trunc(v · radius)`.
  `vm.rs` no longer builds one: `PLAYONE` draws the sphere as a screen disc, which the renderer reproduces ([`sod-vm-screen-shapes.md`](../playone-exe/sod-vm-screen-shapes.md#op_sphere-the-screen-disc)).
* si-tools' `DISC` is a 16-segment fan at parse-time `radius × scale`, and its `PERFDISK` reuses that builder.
  Orientation snaps to the dominant axis of the normal register (`|nz| > 0.9` → XY plane, else `|ny| > 0.9` → XZ, else YZ) with the sign ignored, so its winding is a stand-in rather than a decode.
  `vm.rs` draws `PERFDISK` as a two-sided 64-gon of `radius` in register units perpendicular to `regs[centre] - regs[axis]`; the handler's conic disc is in [`sod-vm-perfdisk.md`](../playone-exe/sod-vm-perfdisk.md#op_perfdisk-and-the-disc).
* The disc radius is multiplied by scale at parse and again at export, so exported radii come out `scale²`; that is an exporter bug, not a format fact.

### 3.3 What A Decoder's Silences Are Worth

si-tools is an OBJ exporter, not an emulator.
It never shades, never culls, never projects, never writes the animation variables, and skips a dozen opcodes of known width with a single word.
None of that is evidence about `PLAYONE.EXE`, and this note records none of it.
What survives is the byte layout: the five-word shape header (magic `0x000C`, size, `y_offset`, scale/flags, collision), `GVPOLY`'s high-byte colour, `SHADES`' leading word, `IPG`'s per-type operand counts, `ANIMATE`'s field order, and the `0x000C` first word that identifies a `.SOD` chunk inside a `.RES`, which [`res.md`](res.md) already derives from the archive structure.

## Ruled out

- **`OP_PERS` as `start_reg, count`.**
  The shipped `BULLET`, `EXP*` and `SMOKE` assemble `perspec s,n` as `PERS n, s`.
  _Source: [the SITools macro sources against their compiled BINs](../../work/2026-12/1666_sod-macro-source/journal.md#2026-12-02-the-sitools-macro-sources-against-their-compiled-bins)._
- **`TESTTEXT`'s `TEXTURE` layout as the shipped one.**
  It takes 36 bytes of operands; the shipped handler skips ten.
  _Source: [the TESS header word and the shipped TEXTURE handler](../../work/2026-12/1666_sod-macro-source/journal.md#2026-12-02-the-tess-header-word-and-the-shipped-texture-handler)._
- **`OP_LETTER` as `char_code, reg`.**
  Its slot jumps to an `int3` in both builds, so `PLAYONE` gives it no operands; the census no longer steps over it with two words.
  _Source: [no census walk reaches the shifted opcodes](../../work/2026-11/480_patch3-opcode-numbering/journal.md#2026-11-17-no-census-walk-reaches-the-shifted-opcodes-and-sodh-numbers-the-patched-build)._
- **The table numbering the unpatched build above `0x0333`.**
  The Patch #3 handlers match the names in order; the unpatched ones sit one slot later ([`patch3.md` § 4.1](../playone-exe/patch3.md#41-the-patched-build-has-one-dispatch-slot-fewer)).

## Open questions

1. The operands of the opcodes the table gives as `...`, each to be read from its handler before `vm.rs` implements it; the queue is [`sod-opcode-coverage.md`](sod-opcode-coverage.md).
2. What the unpatched build's extra opcode `0x033C` draws ([`patch3.md`](../playone-exe/patch3.md#open-questions) Open question 1).
