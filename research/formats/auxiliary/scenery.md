---
summary: "`SCENERY.scn` ([FMT-MAP-SCENERY]) is `PLAYONE.EXE`'s scenery tree widened to 32-bit words: node types, the `SP_1NODE` level-of-detail rule, and how a prop's height is set."
---
# Specification: `SCENERY.scn` Scenery Tree

## 1. Overview & File Identification

`SCENERY.scn` is the island's scenery tree: a BSP of partition, level-of-detail, position and leaf nodes that places every permanent prop and carries the ground polygons.
It is one of the three tables in a `SIDATA\` directory, beside [`ANCHORPT.DAT`](anchorpt.md) and [`MAP.BIN`](map.md).
The renderer walks it in `world/scenery/mod.rs` for prop placements, in either form: this file, or the image's own 16-bit tree (`SceneryTree::Image`, which adds the 2 to each non-zero link as it reads it).

- **Origin.**
  The game does not ship this file.
  `SITools/SD.EXE`, the developers' scenery compiler, writes the tree as assembler source (`\stunt\landscape.asm`), the ground from `MAP.BIN` and `REGIONS.BIN` ([`map.md`](map.md) section 3.2) and the props from `SCENERY.BIN` (`[Supported Inference]`, [`scenery-bin.md`](scenery-bin.md)), and the game assembles it in.
- **Copy in `PLAYONE.EXE`** (`[Established]`, byte comparison of the unpacked load image, 2026-10-23).
  The tree is the start of the stack segment: MZ `SS = 0x2286`, image offset `0x22860`, running to the image's end (29,558 words).
  Patch #3 `PLAYONE.EXE` holds it too ([`world-scene.md`](../../playone-exe/world-scene.md) section 2), and both `STUNT.EXE` builds hold its ground polygons.
  The unpacked images are 200,524 bytes (unpatched) and 192,028 (Patch #3); the Patch #3 copy runs from image `0x20730` to its end, and the two copies are byte-identical, 59,116 bytes each (`[Established]`, byte comparison of the two images, 2026-12-06).
  Alberto Marnetto's `si-free-flight-2` reads the tree from this segment (see [`corpus/README.md`](../../../corpus/README.md#external-references-not-in-the-corpus)).
- **The file is that copy, widened** (`[Established]`, 2026-11-06).
  Start with the image from `0x22860` to its end, then:
  1. Zero-extend every 16-bit word to 32 bits.
  2. Add 2 to every non-zero link field that `scene_tree.walk` reads.
  3. Put a `0` word in front.

  The result is FreeFlight's 118,236-byte file exactly.
  Sign-extending instead leaves 3,654 words wrong.
  The links are 2 higher only because of that leading word.
- **Corpus copies.**
  `Developer/FreeFlight/SIDATA/` and `Developer/SIRes/SiData/` hold byte-identical files.

**Governing invariants:** [`[I1]`](../../../docs/SPEC.md#i1-metric-right-handed-coordinates-attribute-preserving-vertex-welding--anglefov-normalization), [`[I2]`](../../../docs/SPEC.md#i2-flat-arena-allocation-no-recursive-pointers), [`[I8]`](../../../docs/SPEC.md#i8-dos-83-uppercase-path-normalization).
**Contract and code:** [`contracts/shape/mod.rs`](../../../crates/stunt-core/src/contracts/shape/mod.rs), [`world/scenery/mod.rs`](../../../crates/stunt-core/src/world/scenery/mod.rs) and [`scene_tree.py`](../../../python/stunt_reel/scene_tree.py).
No synthetic terrain fixture exists yet.

---

## 2. Header & Memory Layout

### 2.1 File Summary

| Property | Value | Evidentiary Tier |
| :--- | :--- | :--- |
| Size | $118{,}236$ bytes | `[Established]` |
| Words | $29{,}559$ unsigned 32-bit words: a leading `0`, then the image's 29,558 | `[Established]` |
| Links | Byte offsets into the 16-bit tree, plus 2; word index `= link / 2` | `[Established]` |
| Root | Word 1, the image's offset 0 | `[Established]` |

Executable layout: [`scenery.scn.ksy`](scenery.scn.ksy).
The schema encodes the 32-bit word array only, because nodes are addressed by word index instead of stored sequentially.

---

## 3. Data Structures & Opcode Table

### 3.1 Node Opcode Table (`# [FMT-MAP-SCENERY]`)

In the node structures, child pointers and continuation indices (`ptr`, `next`) are half-word offsets; divide by 2 to index the 32-bit word array (`ni = next / 2`).
FreeFlight starts the walk at word 1 (`simap_render_node(1, &center_pt, &eye_pt)`).

| Opcode Constant | Value | Struct Name | Payload Fields | Execution Semantics | Evidentiary Tier |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `SP_POS` | `0` | `POS_TYPE` | `x, y, z: i16`, `next: u32` | Relative 3D spatial translation. Accumulates into camera-relative origin: $\mathbf{cp} \gets \mathbf{cp} + (x, y, z)$. Continues to `next/2`. | `[Established]` |
| `SP_1NODE` | `2` | `NODE1_TYPE` | `obj: i32`, `ext: i32`, `splitdist: i32`, `next: u32` | Level-of-detail switch. `PLAYONE.EXE` (image `0x2121`) compares half the node's view-space depth, shifted right by the lens exponent `DS:0x229E`, with `half + (splitdist - half) × DS:0x22A4 / 0x10000` (`half = ext / 2`; `splitdist` alone when `splitdist < half`). Near: continue to `next/2` without drawing `obj`. Far: draw `obj` (if non-zero) at $\mathbf{cp}$ as a stand-in and end the branch; `next` is not walked ([`lod.md`](../../playone-exe/lod.md) sections 1.1 and 2.2). FreeFlight's `simap.cpp` instead returns when `approx_dist >= splitdist × 48` and `obj != 0`, and never draws `obj`; `si-free-flight-2` draws `obj` and also walks `next`. | `[Established]` |
| `SP_2NODE` | `4` | `NODE2_TYPE` | `ptr: u32`, `next: u32` | Binary partition branch. Recursively evaluates subtree at `ptr/2`, then continues to sibling branch at `next/2`. | `[Established]` |
| `SP_XPLANE` | `6` | `XPLANE_TYPE` | `ptr: u32`, `next: u32`, `sortvalue: i32` | Spatial partition plane perpendicular to the X axis. Traverses front or back subtrees based on camera position. | `[Established]` |
| `SP_ZPLANE` | `8` | `ZPLANE_TYPE` | `ptr: u32`, `next: u32`, `sortvalue: i32` | Spatial partition plane perpendicular to the Z axis. Traverses front or back subtrees based on camera position. | `[Established]` |
| `SP_LEAF` | `10` | `LEAF_TYPE` | `obj: i32` | Object instance leaf. Instantiates `.SOD` geometry `obj` at accumulated position $\mathbf{cp}$. Terminates the current branch (`ni = 0`). | `[Established]` |
| `SP_GROUND` | `12` | `GROUND_TYPE` | `splitdist, ext, x, y, z: i32`, `ptr, next: u32` | Coarse ground patch with bounding sphere and level-of-detail distance. Recurses down `ptr/2` (its finer patches), then continues to `next/2`. Compiled from a `MAP.BIN` record with children; `splitdist` is that record's `c >> 1` ([`map.md`](map.md) section 3.2). | `[Established]` |
| `SP_GLEAF` | `14` | `GLEAF_TYPE` | `next: u32` | Ground leaf. Advances to `next/2`. In `PLAYONE`'s own 16-bit tree the leaf also carries a plane and its polygon inline (colour, count, anchor pointers `28 × index`); see [`world-scene.md`](../../playone-exe/world-scene.md) section 2. | `[Established]` |
| `SP_HSLOPE` | `16` | `HSLOPE_TYPE` | `ptr: u32`, `next: u32`, `slope: i32`, `coord: i32` | Sloped cutting plane (horizontal slope gradient). The 33 in the tree are the type-16 nodes of `REGIONS.BIN` ([`map.md`](map.md) section 2.4). | `[Established]` |
| `SP_VSLOPE` | `18` | `VSLOPE_TYPE` | `ptr: u32`, `next: u32`, `slope: i32`, `coord: i32` | Sloped cutting plane (vertical slope gradient). The 20 in the tree are the type-18 nodes of `REGIONS.BIN`. | `[Established]` |
| `SP_LIST` | `20` | `LIST_TYPE` | `child_nodes[]: u32` | Array of child node indices terminated by `0`. Iteratively evaluates each child `node_idx / 2` with accumulated $\mathbf{cp}$, then ends the branch at the terminator (no `next`; section 3.1). | `[Established]` |
| `SP_POSXZ` | `22` | `POSXZ_TYPE` | `x, z: i16`, `next: u32` | 2D horizontal relative translation ($Y$ unchanged). Accumulates $x, z$ into $\mathbf{cp}$ and advances to `next/2`. Nothing samples the terrain (section 3.3). | `[Established]` |

`SP_LIST` has no `next` field, so the branch ends at its `0` terminator in the Rust walker (`world/scenery/mod.rs`) and in the three `SP_LIST` handlers of `scene_tree.py`, which walk PLAYONE's 16-bit image tree.
Both corpus copies of `simap.cpp` walk on from the word after the terminator (`ni++` past the `0`, then `break` back into the dispatch loop: `corpus/siarchive/Developer/FreeFlight/src/simap.cpp:262-271`, `corpus/siarchive/Developer/SIRes/Src/simap.cpp:169-178`).
In the retail `SCENERY.scn`, the word after the terminator is one of that list's own children for all 102 reachable lists, so walking on re-walks a child: the 46,511 extra occurrences it makes repeat placement keys the terminating walk already makes, and add no distinct placement (`[Bounded Observation]`, one file).
As a claim about PLAYONE, which walker matches the game is open: its `SP_LIST` handler (image `0x1FD0`, [`lod.md`](../../playone-exe/lod.md) section 1.1) has not been read.
_Source: [2026-12-01: continuation after an SP_LIST terminator re-walks a child](../../../work/2026-11/1318_sp-list-terminator/journal.md#2026-12-01-continuation-after-an-sp_list-terminator-re-walks-a-child)._

The tree in the kit's `PLAYONE.EXE` names 856 stand-in shapes: 584 replace one finer shape, 40 copies of one shape, 211 several shapes, 16 different things at different nodes and 5 nothing (`[Bounded Observation]`, one executable).
[`data/open/far-shapes.csv`](../../../data/open/far-shapes.csv) lists them.
_Source: [2026-12-22: which shape each far stand-in replaces](../../../work/2026-12/2918_far-twins/journal.md#2026-12-22-which-shape-each-far-stand-in-replaces)._

### 3.2 Fast Approximate Distance Algorithm

FreeFlight culls `SP_1NODE` and `SP_GROUND` with an integer distance that avoids square roots and overestimates by at most $\frac{9}{8}$ plus one bit:

$$\Delta x = |x_2 - x_1|, \quad \Delta y = |y_2 - y_1|$$

$$\text{approx\_dist}(x_1, y_1, x_2, y_2) = \Delta x + \Delta y - \frac{\min(\Delta x, \Delta y)}{2}$$

$$\text{approx\_dist}(\mathbf{cp}_x, -\mathbf{cp}_z, \mathbf{eye}_x, \mathbf{eye}_z) \ge \text{splitdist} \times 48$$

This is FreeFlight's reading, not the original's: `PLAYONE.EXE` uses view-space depth and a threshold built from `ext` and `splitdist`, and draws the node's `obj` beyond it (section 3.1, [`lod.md`](../../playone-exe/lod.md) section 1.1).

### 3.3 Prop Height

`[Established]` from the disassembly of the unpacked image.
A placed shape's height is its ancestors' `SP_POS` `y` terms plus the shape header's `ground_y_offset` shifted by its `scale_index` ([`sod.md`](../sod.md) section 2.1).
`PLAYONE` samples no terrain:

- The walk starts (`0x1E43`) with the accumulated position `DS:0x49F2..0x49FC` (16.16 per axis) set to the negated view eye `DS:0x2A68`.
  `SP_POSXZ` (`0x1EA8`) adds to `x` (`0x49F4`) and `z` (`0x49FC`) only.
  Among the handlers that descend the tree, only `SP_POS` (`0x1E93`) changes `y` (`0x49F8`); the others save and restore it around subtrees.
- `SP_LEAF` (`0x2219..0x2235`) and the far `SP_1NODE` stand-in (`0x2160`) add the shape's lift, `−ground_y_offset >> scale_index`, to `y` for the draw, before projecting.
  The shape segment from `0x4C41` holds the header at `ES:2`, so these reads are `[es:6]` and `[es:8]`.
  Elevation is negated in `PLAYONE`'s axes, so a positive offset raises the shape.
  The collision walker (`0x2434`, jump table `DS:0x0584`) uses the same rule (`0x24A0`, `0x25A1`).
  Neither walker reads the terrain or the anchor table.
- `[Supported Inference]`, from one scan of the disassembly for `[es:6]` (journal): the actor draw (`0x1D5F`) reads `[es:2]`, `[es:4]` and `[es:8]` but not `[es:6]`, so film actors get no lift, and no instruction in the VM range `0x8240..0xB85C` reads `[es:6]`.
  _Source: [2026-11-11: how PLAYONE gives an SP_POSXZ prop its height](../../../work/2026-11/253_posxz-prop-height/journal.md#2026-11-11-how-playone-gives-an-sp_posxz-prop-its-height)._
- `[Bounded Observation]`: the film actor `0x3F10`, a cloud with a 562.25 m lift, is drawn without it at slot clocks 102 and 115 of `BALANC.FLM` (`patch3` `PLAYONE.EXE`).
  Our bundle render, which takes the lift out, overlaps the game's cloud with IoU 0.989 and 0.985; with the lift kept, IoU is 0.018 and 0.
  _Source: [2026-12-24: the game draws the actor 0x3F10 without its lift](../../../work/2026-12/3493_balanc-cloud-lift/journal.md#2026-12-24-the-game-draws-the-actor-0x3f10-without-its-lift)._

`[Bounded Observation]` for what this does to the two reference films' props.
In the image's tree, 140,174 of 140,922 distinct placements have no `SP_POS` `y` on their path, and nearly all of them stand at `y = 0` over sea-level Ground.
For the shapes in `CTRY.ALL` and `INTRO.ALL`, with the lift applied, each such non-`OP_TAP` prop over a Ground polygon has its lowest vertex between 1.5 m below and 6.2 m above the polygon under it that is nearest in height.
The exceptions are the `OP_TAP` hills (`0x0202`–`0x0208`, `0x0402`–`0x0408`), whose corners are anchor points and which sit lower at their origin, and shape `0x0401`: its 41.0 m lift stands a vertical face 300 m wide from sea level to 82 m at `(1685, 0, 2301)`, over polygons at both sea level and 41.0 m, and why is not explained.
Each of the 14 hills is a vertical sheet of one to four triangles, whose faces are palette indices 192 to 198; twelve draw it from both faces, `0x0404` and `0x0408` from one (`[Bounded Observation]`, kit `CTRY.ALL` for `0x0402`–`0x0408` and the retail `RES` tree for `0x0202`–`0x0208`, each decoded at its one placement in the unpatched image).
Its `OP_TAP` loads two anchors, one at sea level and one raised 58 to 293 m, and the stream adds a foot at sea level; `0x0204` loads three, at 115, 0 and 148 m, and its fourth corner is its origin at sea level.
For `0x0402`–`0x0408` the foot stands under the raised anchor.
For `0x0202`–`0x0208` the walk builds it from the first tapped anchor `A`, the point `F` under the second (its `VECTORS` drop is the anchor's height, at 1/64 m), and the placement origin `O` by `INTV` midpoints, `SHRV` and `CLRV`, so it is `O + a(A − O) + b(F − O)` (`[Bounded Observation]`, `stuntreel sod-trace` of the retail `RES` tree, #2022):

| Shape | `a` | `b` |
|---|---|---|
| `0x0202` | 1/4 | 3/4 |
| `0x0203`, `0x0205` | 3/8 | 5/8 |
| `0x0207` | 5/16 | 11/16 |
| `0x0206` | −1/4 | 0 |
| `0x0204`, `0x0208` | 0 | 0 (the origin) |

The no-`.ALL` open model (`world::OpenHill`, `data/open/hills.toml`) keeps the anchors, puts each foot at the table's plan position (`foot = [a, b]`) but at the sheet's lower anchor's height, and under the raised anchor for the rest, and draws both faces; for `0x0204` it also draws a sheet from the 115 m anchor up to the 148 m one, whose foot stands 115 m above the origin, which the game does not draw.
Outside those exceptions, none of the props measured here (non-`OP_TAP`, no `SP_POS` `y`, over a Ground polygon) is buried by this rule; props outside that set were not measured.

In our code the two halves live apart.
`world/scenery/mod.rs` walks the 29,559 words from word 1 and places 6,345 static props, keeping those whose shapes the film's `.ALL` bundle carries; each instance is the tree's position `(−x, −y, z)`, with no lift.
The lift is applied by the shape decoder ([`sod/vm.rs`](../../../crates/stunt-core/src/sod/vm.rs) `metric_point`), which adds `ground_y_offset` to each vertex's model `y` before scaling.
`scene/projection.rs` `lifted` takes it back out along an actor's own `+Y`.

_Source: [2026-11-11: how PLAYONE gives an SP_POSXZ prop its height](../../../work/2026-11/253_posxz-prop-height/journal.md#2026-11-11-how-playone-gives-an-sp_posxz-prop-its-height)._

---

## 4. Open Questions & Analysis Backlog

| Item ID | Topic | Description | Evidentiary Tier |
| :--- | :--- | :--- | :--- |
| `[BK-MAP-02]` | `SP_HSLOPE` / `SP_VSLOPE` planes | Complete verification of plane equation parameters $(A, B, C, D)$ extracted from `slope` and `coord` words in slope nodes. `REGIONS.BIN` stores the same two words per node ([`map.md`](map.md) section 2.4). | `[Supported Inference]` |
| `[BK-MAP-04]` | High-detail scenery patching (`si-8x`) | Alberto Marnetto's 8x patch replaces the `mul` by the detail word in the level-of-detail check with `mov dx, ax; shl dx, 3` ([*Tweaking Stunt Island*](https://marnetto.net/2024/11/20/tweaking-stunt-island)). In `PLAYONE.EXE` that check is at image `0x212D` in the `SP_1NODE` handler (type 2 of the jump tables `DS:0x0554` / `DS:0x056C`), scaled by `DS:0x22A4 = (0x229C × GAME.VAR detail × 2) >> 16` ([`lod.md`](../../playone-exe/lod.md)). The renderer tests the gate per frame with the drawn camera's lens ([`lod.md` section 4.1](../../playone-exe/lod.md)). | `[Established]` |
| `[BK-MAP-07]` | Prop base altitude | Closed 2026-11-11. A prop reached only through `SP_POSXZ` nodes keeps its ancestors' `y`, and its shape's `ground_y_offset` supplies the rest; `PLAYONE` samples no terrain (section 3.3). Alberto Marnetto's free-flight remake sinks bridge roads into the water and buries the islet castle ([*Vibe-exploring Stunt Island*](https://marnetto.net/2026/04/26/vibe-exploring-si), 2026-04-26). That fits a viewer that drops the lift, but his code was not read. | `[Established]` |

### 4.1 Ruled out

- **`SCENERY.scn` made from `SITools/SCENERY.BIN` or `SQUISHED.BIN`** (2026-11-06): none of 200 probes of 32 bytes each, taken from the tree in 16-bit or 32-bit form, occurs in either file.
  They hold `SD.EXE`'s prop graph, the source of the tree's prop half (`[Supported Inference]`, [`scenery-bin.md`](scenery-bin.md)).
- **Signed words** (section 1): sign-extending the image's words leaves 3,654 of them different from the file.
- **`PLAYONE` grounds `SP_POSXZ` props on the terrain at their `(x, z)`** (`[BK-MAP-07]`, 2026-11-11): neither scene walker reads the terrain or the anchors, and `SP_LEAF` adds only the header lift ([journal](../../../work/2026-11/253_posxz-prop-height/journal.md#2026-11-11-how-playone-gives-an-sp_posxz-prop-its-height)).
- **`PLAYONE` raises the film actor `0x3F10` of `BALANC.FLM` by its shape's lift** (2026-12-24): with the lift kept, our render's cloud leaves the game's ([journal](../../../work/2026-12/3493_balanc-cloud-lift/journal.md#2026-12-24-the-game-draws-the-actor-0x3f10-without-its-lift)).

### 4.2 Open questions

1. **The per-shot detail scale `0x229C`** (`[BK-MAP-04]`).

---

## 5. Attribution & Provenance

- **Chris Phillips (2000–2003):** FreeFlight and SIRes, whose `simap.cpp` first walked the tree and whose `SIDATA` directories carry the file (`corpus/siarchive/Developer/FreeFlight/`, `corpus/siarchive/Developer/SIRes/`).
- **Alberto Marnetto (2024–2026):** the `si-8x` level-of-detail patch ([*Tweaking Stunt Island*](https://marnetto.net/2024/11/20/tweaking-stunt-island); corpus copy `corpus/siarchive/Developer/SI-8x/`) and `si-free-flight-2`, which reads the tree from `PLAYONE`'s stack segment.
- **Ángel Eduardo (2004–2005):** prop placement and ground clamping (`SETGND`) notes (`corpus/siarchive/Developer/Notes_SIExtractor/Angel_Eduardo_SI_Extractor.txt`).
- **Stunt Reel contributors (2026):** the byte-exact rebuild from `PLAYONE.EXE`, and the node handlers in the image.
