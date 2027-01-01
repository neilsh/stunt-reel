---
summary: "[I3] palette model: DAC scalings, palettes 0x8042 and 0x801E, colour groups and 32-level ramps, an unlit ground, `SHADES` lit by film variable 13's light, the sky drawer's bands 224-238, 256x32 LUT."
sidebar_label: "Palette, shading ramps & VGA"
---
# Stunt Island Technical Reference: Palette Architecture, Shading Ramps & VGA Color Management

**Document Identifier:** `research/formats/concepts/palette-and-shading.md`  
**Author:** Stunt Reel contributors  
**Governing Invariant:** `[I3]` (VGA Mode 13h 256-Color Palette Indexing, Flat Facet Shading, $256 \times 32$ LUT), `[I5]` (Coplanar Decals), `[I6]` (Visual Parity & 4:3 Aspect Ratio)  
**Status:** Asset-Isolated Technical Reference Specification  

---

## 1. Overview & Mathematical / Hardware Principles

*Stunt Island* (1992) targets the IBM Video Graphics Array (VGA) hardware running in standard Mode 13h ($320 \times 200$ pixels, 8 bits per pixel, 256 simultaneous colors chosen from an 18-bit hardware palette of $262{,}144$ colors).

In standard 1992 PC hardware, per-pixel floating-point lighting calculations (such as Phong or Blinn-Phong shading) and Gouraud interpolation were computationally prohibitive for complex 3D flight scenes at interactive framerates.
To achieve rich surface illumination, atmospheric depth, and material distinctions across aircraft fuselages, terrain, and cockpits, The Assembly Line designed an authentic table-driven lighting architecture:

```
+-------------------------------------------------------------------------------+
| Light Vector L & Surface Normal N                                             |
| 1. Compute dot product: intensity = clamp(dot(N, L), 0.0, 1.0)                 |
| 2. Quantize into discrete lighting level: level in [0..31]                     |
+-------------------------------------------------------------------------------+
                                      │
                                      ▼
+-------------------------------------------------------------------------------+
| Palette Grouping & Shading Ramps                                              |
| - 256 colors partitioned into 16 groups of 16 colors                          |
| - Primary materials paired into 32-level composite ramps (Gray, Sand, Olive)  |
| - Discrete index lookup: shaded_index = ShadingTable[base_color][level]       |
+-------------------------------------------------------------------------------+
                                      │
                                      ▼
+-------------------------------------------------------------------------------+
| Framebuffer Rasterization (VGA Mode 13h / Modern GPU LUT)                     |
| - DOS: Write 8-bit shaded_index to VGA VRAM at 0xA000:0000                    |
| - Modern GPU (stunt-render): Sample 256x32 RGBA LUT with @interpolate(flat)   |
| - Invariant [I3]: Zero bilinear color bleeding across hard facet boundaries   |
+-------------------------------------------------------------------------------+
```

### 1.1 VGA Hardware DAC Principles
The VGA Digital-to-Analog Converter (DAC, typically an Inmos INMOS G171 or compatible chip) features $256$ color registers.
Each register comprises three 6-bit digital intensity channels: Red, Green, and Blue ($R, G, B \in [0, 63]$):
- **Hardware Precision:** $6\text{ bits per channel} \implies 64\text{ discrete levels per primary} \implies 64^3 = 262{,}144\text{ total colors}$.
- **I/O Ports:**
  - `0x03C8` (PEL Address Write Mode Register): Sets starting palette index ($0..255$).
  - `0x03C9` (PEL Data Register): Three consecutive byte writes stream Red, Green, and Blue intensities (auto-incrementing to next palette index).
- **Modern 8-Bit Normalization (the single definition; other documents link here):** three 6-bit to 8-bit scalings appear in this project.
  They agree at `0` and `63` only by construction, so the code that uses each is named:

  | Name | Formula ($c \in [0, 63]$) | White ($c = 63$) | Used by |
  | :--- | :--- | :--- | :--- |
  | **Capture scaling** (canonical for DAC reads) | $\lfloor (255c + 31) / 63 \rfloor$ | `255` | `parse_dac_palette` in the retired `transport.py` (formerly `_scale_6bit` in `framebuffer.py`; the same rule now lives in the generated Lua and `plan.py`), applied to every `VGA DACPAL` read of the reference capture ([`dosbox-x-legacy.md`](../../playone-exe/dosbox-x-legacy.md)) |
  | Bit replication | $(c \ll 2) \mid (c \gg 4)$ | `255` | none; an approximation of the capture scaling that differs by 1 at $c \in \{11..15, 48..52\}$ |
  | **Authored table** | $c \ll 2$ | `252` | `MODE_13H_PALETTE` in `crates/stunt-core/src/contracts/palette/mod.rs` (every stored channel is a multiple of 4; the test pins index 255 to `(252, 252, 252)`) and, through it, the `stunt-render` LUT |

  Normalized division $c / 63.0$ is the same quantity as the capture scaling before rounding.
  Consequence: the native renderer's palette tops out at `252` while the captured reference reaches `255`, a $\le 3/255$ channel offset.
  Its effect on the `[I6]` SSIM scores has not been measured; treat it as a known discrepancy, not an equivalence.
  Whether the authored table should store capture-scaled values is an open decision `[Hypothesis]`; its 240 scene entries (`0..239`) are transcribed from the community SODParse `pal.h` in the Stunt Island Central archive, its entries `240..254` are `PLAYONE`'s embedded `0x801E` palette quantized `>> 2 << 2`, and its entry `255` is the `0x3F` (`252`) override.
  They are game-derived, not the IBM VGA default and not a synthetic construction, and were not re-derived from a DAC read.
  _Source: [embedded upper palette and modern ramp shade](../../../work/2026-12/3810_upper-palette/journal.md#2026-12-30-embedded-upper-palette-and-modern-ramp-shade)._

**Governing invariants:** [`[I3]`](../../../docs/SPEC.md#i3-authentic-vga-mode-13h-palette-indexing--flat-shading), [`[I5]`](../../../docs/SPEC.md#i5-coplanar-decal-resolution), [`[I6]`](../../../docs/SPEC.md#i6-visual-parity-acceptance-thresholds--vga-112-aspect-ratio-correction).
**Contract and code:** [`contracts/`](../../../crates/stunt-core/src/contracts/mod.rs).
Fixtures: [`tests/fixtures/README.md`](../../../tests/fixtures/README.md).

---

## 2. Memory Layout & Bitfield Representations

### 2.1 The Master Palette Chunks (`.ALL` Archive Container)

In *Stunt Island* scene packages (`.ALL`), color tables are packaged as raw binary chunks indexed by permanent 16-bit resource identifiers:

```
+-------------------------------------------------------------------------------+
| Master Palette (Chunk ID 0x8042, 722-byte chunk): 240 Colors, 720-Byte Payload|
| Prefix: LE u16 length 0x02D0 (720) at +0..+1; RGB at +2..+721 (240 triplets)  |
| Matches the first 240 entries of community reference si.pal bit-for-bit.      |
+-------------------------------------------------------------------------------+
| UI & Highlight Sub-Palette (Chunk ID 0x801E, 50-byte chunk): 48-Byte Payload  |
| Prefix: LE u16 length 0x0030 (48) at +0..+1; RGB at +2..+49 (16 triplets)     |
+-------------------------------------------------------------------------------+
```

Both palette chunks begin with their payload length as a little-endian `u16`, which `PLAYONE`'s palette loaders read at `[es:2]` before the colours at `[es:4]` ([`linking.md`](../../makeone-exe/linking.md)).

#### Chunk Memory Layout

| Chunk ID | Resource Name | Chunk Bytes (Payload) | Length Prefix | RGB Offsets | Color Indices | Payload Description |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `0x8042` | Master Palette | 722 (720) | `0x02D0` at `+0x0000`–`0x0001` | `+0x0002`–`0x02D1` | `0`–`239` | 240 RGB triplets forming the base 15 material groups; matches the first 240 entries of `si.pal`. |
| `0x801E` | UI / Highlight | 50 (48) | `0x0030` at `+0x0000`–`0x0001` | `+0x0002`–`0x0031` | `240`–`255` | 16 RGB triplets: `240` black, `241`–`246` greys and brown-greys, `247` red, `248`–`254` dark browns to warm greys; `PLAYONE` loads the same 48 bytes from its embedded segment `0x1DE7` (image `0x1DE74`) and `0x48E0..0x48EF` forces entry `255` white. |

Two loose files in `corpus/siarchive/SITools/` give a second source for the scene palette, not the `SODParse` transcription.
`[Bounded Observation]` on those two files only: `PALETTE.LBM`'s `CMAP` (256 8-bit entries; 729 channel values have the low two bits set), quantized `>> 2 << 2` as `tests/fixtures/mode13h_palette.json` stores it, equals the committed table in entries `0..239` and `255`, while `240..254` hold the community `pal.h` colours rather than `PLAYONE`'s `0x801E` ones (15 entries differ); `NIGHT.LBM` is byte-identical to `PALETTE.LBM` (SHA-256 `46bd3b8d…`), so it carries no night palette of its own.
`[Established]` for `PLAYONE`'s loaded entries `240`–`255` from the disassembly above; the file comparison does not meet that tier.
_Source: [Retail shapes match SITools developer files byte for byte](../../../work/2026-12/1667_retail-shape-names/journal.md#2026-12-02-retail-shapes-match-sitools-developer-files-byte-for-byte); [embedded upper palette and modern ramp shade](../../../work/2026-12/3810_upper-palette/journal.md#2026-12-30-embedded-upper-palette-and-modern-ramp-shade)._

### 2.2 Vertex Palette Index & Decal Flags (`SodVertex`)

In `crates/stunt-core/src/contracts/shape/mod.rs`, vertices emitted by `.SOD` display lists store their authentic Mode 13h palette correspondence in an aligned 28-byte GPU vertex layout:

```rust
#[repr(C)]
pub struct SodVertex {
    pub position: [f32; 3],  // Offset +0x00 (12 bytes)
    pub normal: [f32; 3],    // Offset +0x0C (12 bytes)
    pub palette_index: u8,   // Offset +0x18 (1 byte: 0..=255)
    pub flags: u8,           // Offset +0x19 (1 byte: bitflags)
    pub scenery_class: u8,   // Offset +0x1A (1 byte: 1 ocean, 2 terrain, 3 prop; 0 elsewhere)
    pub decal_tie: u8,       // Offset +0x1B (1 byte: 1 in a decal tie, else 0)
}
```

#### Vertex Flag Bitfield (`flags: u8`)
- **Bit 0 (`0x01`) — Coplanar Decal (`is_decal`):** Identifies coplanar surface markings (runway stripes, aircraft insignias, wing stars).
  Drawn in `wgpu`'s ordered decal pass (depth bias, no depth write), and moved $\epsilon = 0.001\text{ m}$ toward its front only by the glTF exporter (`[I5]`).
- **Bit 1 (`0x02`) — Two-Sided Facet:** Disables back-face culling for this polygon.
- **Bit 2 (`0x04`) — Emissive / Unshaded:** Bypasses directional lighting table; renders at full unshaded diffuse brightness (used for landing lights and muzzle flares).
  The parity look draws every polygon at the full-brightness row whatever this bit says; the modern look lights a bit-2 face by its normal like any other (the world's ground and ocean carry it), exempting only bit 7.
- **Bits 3..5 (`0x08`, `0x10`, `0x20`) — Screen-space line corner:** a one-pixel line's corner, its side and its end; the vertex's `normal` is then the vector to the segment's other endpoint (`VERTEX_FLAG_LINE`, `VERTEX_FLAG_LINE_SIDE`, `VERTEX_FLAG_LINE_END`).
- **Bit 6 (`0x40`) — Disc rim vertex:** a vertex of an `OP_PERFDISK` disc's outline; its `normal` is then the vector to the disc's centre, about which the renderer squeezes the disc along the view's depth by the lens zoom and moves it onto the pixels `0xD11D` fills (`VERTEX_FLAG_DISC`, [`sod-vm-perfdisk.md`](../../playone-exe/sod-vm-perfdisk.md#op_perfdisk-and-the-disc)).
- **Combinations `0x50` and `0x70` — Sphere and block corners:** bit 6 with bit 4 marks a corner of an `OP_SPHERE`'s tetrahedron (`VERTEX_FLAG_SPHERE`), and with bits 4 and 5 one of an `OP_BLOCK`'s (`VERTEX_FLAG_BLOCK`); neither has bit 3, so no line test reads them, and the `normal` is the vector to the centre.
  The renderer draws the four corners as `0xCF39`'s screen disc or `0xBECE`'s screen square ([`sod-vm-screen-shapes.md`](../../playone-exe/sod-vm-screen-shapes.md)).
- **Bit 7 (`0x80`) — Pre-shaded:** the vertex's palette index already carries its light, because the decoder coloured it from a `SHADE*` ramp or shaded it per vertex with `GVPOLY`/`GVPOLY16`, or because it belongs to an `OP_ANIMATE` sprite's drawn art (`VERTEX_FLAG_PRESHADED`, [`terrain-shade.md` § 3](../../playone-exe/terrain-shade.md#3-per-vertex-shade-shades-opcode-0x0156)).
  The decoder also sets it, for the modern look, on a filled `OP_COLOR` polygon that shares an edge with a pre-shaded polygon in a ramp its colour is a shade of, in the palette run the ramp starts in, and gives it that ramp, unless a corner has the same position, normal, colour and flags as one of a polygon shaded otherwise (`join_neighbours_ramps` in `sod/ramp.rs`, [#3936](https://github.com/neilsh/stunt-reel/issues/3936)).
  The parity look ignores it and the decoder's weld key leaves it out.
  The viewer-only modern look draws such a vertex unlit, so its light is not applied twice, unless it carries its palette ramp (`SodVertex::ramp`).
  Under the film's own sun the look then takes the game's shade as how far the face turns to the sun, and starts most ramps' colour halfway to the paint entry ([#3844](https://github.com/neilsh/stunt-reel/issues/3844)); a chosen sun lights the paint entry instead ([#3151](https://github.com/neilsh/stunt-reel/issues/3151), [#3805](https://github.com/neilsh/stunt-reel/issues/3805)).

`decal_tie` is 1 on a filled decal's vertices, and on those of each earlier coplanar polygon it overlaps within their plane, so a world prop's decal keeps its tie on a steep facet ([`truncated-vertices.md` § 3](../../parity/drawing/truncated-vertices.md#3-decal-ties-on-world-props)).

A world prop vertex carries no record of its shape: the world lists its prop vertices as runs with each run's shape (`World::prop_runs`), and the renderer writes each vertex's run's shape word into its second vertex stream for the parity plane's shape word ([`attribution.md`](../../parity/surveys/attribution.md) § 1).

### 2.3 Transparency Keys

1. **Color Index `0x00` (`#000000`):** Transparent key for `.SPR` sprite bitmaps, 2D UI decals, font characters, and billboard smoke particles.
   During rasterization, pixels with index `0` write neither color nor depth.
2. **Color Index `0xF0` / `240`:** In the palette `PLAYONE` loads, entry `240` is black `(0, 0, 0)` from `0x801E`; the community `pal.h` carries `#00FC00` there and `PALETTE.LBM`'s `CMAP` carries `#00FF00` (both 6-bit `(0, 63, 0)`).
3. **Color Index `0xFF` / `255` (`#FFFFFF`, Pure White):** Forced to 6-bit `0x3F` by `0x48E0..0x48EF` (stored as `(252, 252, 252)` in the authored table); the override sets it white and a 224–255 geometry ramp can use it.
_Source: [embedded upper palette and modern ramp shade](../../../work/2026-12/3810_upper-palette/journal.md#2026-12-30-embedded-upper-palette-and-modern-ramp-shade)._

---

## 3. Data Structures, Tables & Conversion Algorithms

### 3.1 The 16 Functional Color Groups

The 256 palette entries are partitioned into 16 logical groups of 16 contiguous colors each ($16 \times 16 = 256$):

```
Group:  0    1    2    3    4    5    6    7    8    9    10   11   12   13   14   15
Index: [000..015][016..031][032..063][064..095][096..127][128..159][160..191][192..207][208..239][240..255]
       | Ambient | Crimson | Neutral | Desert  | Olive   | Metal / | Grass / | Earth / | Sky /   | UI /   |
       | Shadow  | Insignia| Gray    | Sand    | Camo    | Twilight| Meadow  | Dirt    | Water   | System |
```

#### Full Palette Group Structure & Material Classification

| Group | Index Range | Color Domain / Material Theme | Darkest Index | Brightest Index | Shading Dynamics |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Group 0** | `0`–`15` | Monochrome Shadow / Ambient Floor | `0` (`#000000`) | `15` (`#837373`) | 16-level ambient occlusion & shadow ramp |
| **Group 1** | `16`–`31` | Crimson Red / Insignias / Fire | `16` (`#3F0F1B`) | `31` (`#FF9FDF`) | 16-level aircraft insignia and explosion ramp |
| **Group 2+3**| `32`–`63` | Neutral Gray & Pure White | `32` (`#534343`) | `63` (`#F7F7F7`) | **32-level composite ramp**: Fuselages, concrete, clouds |
| **Group 4+5**| `64`–`95` | Desert Tan & Sandstone | `64` (`#3F3723`) | `95` (`#FFDB8B`) | **32-level composite ramp**: Sand dunes, rocks, canyons |
| **Group 6+7**| `96`–`127`| Dark Olive & Camouflage Drab | `96` (`#2B271B`) | `127` (`#A79F63`) | **32-level composite ramp**: Military armor, olive drab |
| **Group 8** | `128`–`143`| Night Sky / Deep Twilight Violet | `128` (`#000000`)| `143` (`#7387DB`)| 16-level atmospheric dusk/night sky dome |
| **Group 9** | `144`–`159`| Slate Gray / Cold Steel | `144` (`#73574F`)| `159` (`#BBBFCB`)| 16-level gunmetal and prop blades |
| **Group 10+11**|`160`–`191`| Island Grassland & Forest Green | `160` (`#536353`)| `191` (`#BBBB67`)| **32-level composite ramp**: Island vegetation, trees |
| **Group 12**| `192`–`207`| Earth Brown & Terracotta Brick | `192` (`#274717`)| `207` (`#97006F`)| 16-level building roofs and plowed soil |
| **Group 13+14**|`208`–`239`| Sky Blue & Ocean Water | `208` (`#134B7B`)| `239` (`#FFFB97`)| **32-level composite ramp**: Sea surface, horizon haze |
| **Group 15**| `240`–`255`| UI / Highlight | `240` (`#000000`)| `255` (`#FFFFFF`)| `PLAYONE`'s `0x801E` entries `240`–`254` (black, greys, red `247`, browns) and forced-white `255`; never faded |

_Source: [embedded upper palette and modern ramp shade](../../../work/2026-12/3810_upper-palette/journal.md#2026-12-30-embedded-upper-palette-and-modern-ramp-shade)._

### 3.2 32-Level Composite Shading Ramps

For prominent materials (aircraft fuselages, desert terrain, military olive camouflage, island grass, ocean water), the engine combines two adjacent 16-color groups into a seamless **32-level continuous luminance ramp**:
- **Lower Half (Indices $0..15$ of the 32-level ramp):** Corresponds to deep shade and cast shadow.
- **Midpoint (Index $16$):** Nominal unshaded diffuse surface color.
- **Upper Half (Indices $17..31$):** Sunlit specular highlight and atmospheric glare.

```
Composite Ramp (32 Levels):
Level: 0 ........... 8 ........... 16 ........... 24 ........... 31
Color: [  Deep Shadow  ] -------- [ Diffuse Base ] -------- [ High Glare ]
       <-- Low 16 Group ->        <-- High 16 Group ->
```

#### What the Capture Shows About Lighting
`[Bounded Observation]` Unlit palette colours match the original.
In `CTRY.FLM` capture ordinal 41 (tick 448) the airfield ground is index 196, $(69, 121, 45)$, over 43k of the 59k viewport pixels.
A sun-vector shader (`ambient + (1 - ambient) * max(n . sun, 0)`, ambient 0.25) drew it at 41% brightness.
`mean_ssim_scored` on `CTRY` (114 frames): lit 0.689, two-sided lit 0.764, constant lighting row 31 (palette colour as is) **0.766**, row 26 0.760, row 22 0.745, row 16 0.700; across four capture sets row 31 scores 0.766, 0.767, 0.767, 0.766.
Full brightness is best and dimming is worse, so the ground takes no sun-derived level: 162 and 163 beside 196 are themselves ground-leaf colours ([`world-scene.md` § 2](../../playone-exe/world-scene.md#2-the-ground-leaves-and-their-colour)), and `OP_SHADES` lights the shapes that use it (`[BK-PAL-03]`, § 4).
`mode13h.wgsl` draws every fragment at row 31; its camera uniform carries no sun-direction or ambient-intensity term.
_Found 2026-10-22; see the [parity log](../../../work/2026-10/parity-log/log.md)._

#### Sky Bands
`[Established]` for the law, read from the sky drawer `0x8C45` (`0824:0A05`) and its helpers, and matched live on `BALLOON.FLM` (below).
Before the scene, `PLAYONE` paints the view with up to 16 flat polygons: sky bands of indices 224 to 238 and, below the last, `0xD0` (208).
Their edges are 15 points it projects straight ahead in heading: edge `j` (0 to 14) passes through `j · 1024` along the unit horizontal of the view's depth row and `2048 - 128 j` up (`0x8E02`, accumulators `work:0x41B0..0x41B4` stepped by `0x41B6`, `0x80`, `0x41BA`), so its elevation is `atan((16 - j) / 8j)`:

| Edge `j` | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Elevation (degrees) | 90 | 61.9 | 41.2 | 28.4 | 20.6 | 15.4 | 11.8 | 9.1 | 7.1 | 5.6 | 4.3 | 3.3 | 2.4 | 1.7 | 1.0 |

* **Each edge is a straight screen line parallel to the horizon**, through the edge point's projection, perpendicular to the screen direction of world vertical (the two screen rows' vertical components `work:0x80C2`, `0x80C8`, halved until the larger is at most `0x200`, give the segment's half-length).
  It is not the curve of constant elevation, so off the heading a band edge sits at a lower elevation than its table value, and the curvature our old per-pixel elevation rule drew never appears.
* **Each edge point projects in integers** on the zoomed view matrix at `work:0x80C0` (`0x8E02..0x8E69`): `0x88FB` gives each row's product with the point as the high word of its 32-bit sum, and the screen word is `256` times the row's word divided by the depth word with `idiv`, truncated, plus the centre `work:0x41C8`, `0x41CA`.
  The point steps by `0x8CA7..0x8D0A`'s integer step: the depth row's `x` and `z`, each shifted right 2, over their length as a 16.16 quotient, shifted right 4; the length comes from `0xB937`, a table-seeded square root whose rounding is not read, and the renderer takes the integer root.
  The matrix is the view slot's words through the builder `0x8725` (the forward view, `work:0x2285 = 0`; the other modes turn the words first, `0x126F..0x12A3`), transposed, its screen rows times the lens mantissa and its depth row shifted by the lens shift ([`lod.md` § 2.2](../../playone-exe/lod.md#22-how-the-lens-scales-the-projection)).
  The floors and truncations move an edge by a row: at `TRAINTNL.FLM` tick 584 edge 14 projects to row 6, where the capture's `0xD0` strip starts, while the same point projected in floating point lands on row 7.
  `[Established]` for the instructions, read statically; `[Bounded Observation]` that it places the capture's edge rows, from the sweep that adopted it, which lifted six of the seven reference films' mean SSIM (CTRY fell by 0.00004) and TRAINTNL 584 by +0.0445, and from the edge rows at TRAINTNL render ticks 352, 397 and 584 checked against their captures.
  _Source: [the last band edge projects in integers](../../../work/2026-12/1579_sky-edge-integer-projection/journal.md#2026-12-02-the-row-is-the-skys-0xd0-strip-and-the-last-band-edge-projects-in-integers)._
* **The walk** goes from the zenith down.
  It skips edges until one is on screen: an edge is off when its depth word is under `0x100` (the depth row is shifted right by the lens shift `work:0x810C`) or its segment misses the view (`0xBBF3`).
  The screen beyond the first edge on screen takes colour `224 + j` of that edge; each later edge starts colour `224 + j + 1`; the first edge off screen after that ends the walk, its own colour `224 + j` filling the rest; a walk that draws edge 14 fills below it with `0xD0` (`0x8E6C`, colour `0xEF - k` with `k = 15 - j`, and `0xD0` at `k = 0`).
  So 224 is the sky beyond the zenith, 225 to 227 the bands from 90 down to 28.4 degrees, 228 to 238 the rest, and `0xD0` the strip below 1.0 degree.
* **With no edge on screen** the view is one fill: 224 when the view looks up (the depth row's vertical component points up, `0x8DF2`), `0xD0` when it looks down; a view whose screen rows have no vertical component at all takes the same fill (`0x8DCC`).
* **Rows**: on a view the right way up, a one-row edge's row belongs to the band past it, below it, since each fill spans the rows from the previous edge's upper end to one above this edge's lower end (`0x8EB2`); upside down (`work:0x80C8` negative) each fill spans the rows from this edge's upper end to one above the previous edge's lower end, so either way the row goes to the band below it on screen: the band past the edge on a view the right way up, the band before it upside down.
  A sloped edge splits its rows as the next bullet says.
* **A sloped edge splits its rows where a walk along its clipped segment reaches**, not where the line through its point crosses them.
  The band drawer `0x8E6C..0x908D` writes the span table at `[work:0x1952]` itself, by one of four branches on the signs of `work:0x80C2` and `0x80C8`, from the previous edge's segment (`work:0x7450..0x7458`) and the current one's (`0x745C..0x7464`) as `0xBBF3` clips them: to the view's left and right columns, then its top and bottom rows, each cut point's other coordinate moved by an `idiv`-truncated quotient.
  On the rows a segment spans, each row's span ends at the upper end's column plus or minus `k` times the step `work:0x41E2:0x41E0`, accumulated in 16.16, so `floor(column ± k · step)` on the row `k` below the upper end; elsewhere spans run to the view's edge.
  The step is `|uy| / |ux|` of the halved screen normal in 16.16 (`0x8C88..0x8CA4`), not the clipped segment's own slope, and is not rewritten when `ux` is 0.
  The band past an edge is drawn after the one before it, so the column the walk reached goes to the band past the edge: the band past an edge lies left of the walk's column when `work:0x80C2` is negative, right of it otherwise, below the edge, or above it when `work:0x80C8` is negative and the bands climb the screen.
  On a level view `ux` is 0 and each edge is one row, so the split only shows on a banked view.
  `[Established]` for the instructions, read statically (`mise run re-tool -- disasm 0x8E6C 0x9090`, `0xBBF3 0xBCDD`, `0x8C45 0x8D36`); `[Bounded Observation]` that it places the capture's band rows: at `CTRY.FLM` tick 485 a model of these routines fed the view's matrix gives the capture's first row of each band colour on every scored column of all eight edges on screen, where the line through the edge point missed it by a row on 14 to 159 columns of each edge, and the sweep that adopted it lifted five of the seven reference films' mean SSIM and lowered no scored frame by more than 0.0005.
  _Source: [the bands fill from span tables walked along the clipped edge](../../../work/2026-12/1593_sky-edge-span-walk/journal.md#2026-12-02-the-bands-fill-from-span-tables-walked-along-the-clipped-edge)._
* **The last band runs to the view's edge**: when the walk ends, its closing edge is the view's bottom row `work:0x41C6` (its top row `0x41C4` when `work:0x80C8` is negative), so the band after the last edge drawn, the `0xD0` fill after edge 14, reaches the last row of the view (`0x8D94..0x8DB9`; read in all four of `0x8E6C..0x908D`'s branches: with `work:0x80C8` non-negative the fill ends one row above the closing edge, the raised bottom row, and with it negative the fill starts on the closing edge's row, the top row).
  The drawer computes no horizon row: the strip a capture shows ends where the scene, drawn after the sky, covers it, and where that scene is the 208 ocean, strip and ocean meet with no other index between them.
  `[Established]`, static, unpatched image, not traced live.
  _Source: [where the sky drawer stops the `0xD0` fill](../../../work/2026-11/893_sky-fill-strip/journal.md#2026-11-22-where-the-sky-drawer-stops-the-0xd0-fill-read-statically); [the four branches' rows](../../../work/2026-12/1593_sky-edge-span-walk/journal.md#2026-12-02-the-bands-fill-from-span-tables-walked-along-the-clipped-edge)._
* **The sun** is drawn after the bands, or before the `0xD0` fill when the walk reached edge 14, which covers it; never in a view looking down with no edge on screen ([`palette-fade.md` § 3.2](../../playone-exe/palette-fade.md#32-other-readers-of-the-live-variables)).

`[Bounded Observation]` for the live match: on `BALLOON.FLM`, Patch #3, DOSBox-X 2026.10.01, a model of this walk fed the view matrix logged at the loop start `0x8D36` reproduced the edge rows (`0x8D64`) and fill colours (`0x8E86`) of all 17 frames logged in full, ticks 223 to 267, to the pixel.
It also accounts for the `vault-balloon` capture: the sky of ticks 12 to 200 is all 224 because the view (76.6 degrees up, zoom 1.9) has the zenith edge above the screen and edge 1 below it, and that of ticks 276 to 298 is all 208 because the view looks down with no edge on screen.
The edge medians measured earlier on `CTRY.FLM` captures through our camera (2.14 to 20.23 degrees, 238 at the horizon to 228) are edges 13 to 4.
Captures show 224 to 226 as shape paint too, so parity counts them as sky only by position ([`method.md`](../../parity/measurement/method.md) section 2.0).
_Source: [the sky drawer, the sun disc and the var-13 light read live on BALLOON](../../../work/2026-11/617_zenith-bands-sun-disc/journal.md#2026-11-20-the-sky-drawer-the-sun-disc-and-the-var-13-light-read-live-on-balloon)._

The renderer lays the walk out per view on the CPU (`crates/stunt-render/src/sky.rs`), projecting the edges through `PLAYONE`'s matrix rebuilt from the view slot's words and lens (`stunt_core::sod::view_matrix`), or through its own camera's axes rounded to Q15 when no slot drives the view, and clipping each edge's segment as `0xBBF3` does; the sky pass picks each pixel's band by the span walk's split and tests the disc (`sky_index` in `mode13h.wgsl`), at the same pixel rules.

### 3.3 The Modern GPU Palette Lookup Texture (LUT)

Modern GPU pipelines (`crates/stunt-render/`) cannot emulate VGA DAC registers directly.
Under invariant **`[I3]`**, authentic visual reproduction is achieved via an uncompressed **$256 \times 32$ 2D Palette Lookup Texture (LUT)**:

```
                  256 Base Palette Indices (X axis: 0..255)
      0 ---------------------------------------------------- 255
    0 +------------------------------------------------------+ (Full Shadow)
      |                                                      |
L   8 |                                                      |
i     |                                                      |
g  16 |=================== NOMINAL DIFFUSE ==================|
h     |                                                      |
t  24 |                                                      |
    31 +------------------------------------------------------+ (Sun Glare)
```

- **Texture Dimensions:** Width = $256$ texels, Height = $32$ texels.
- **Texture Format:** `wgpu::TextureFormat::Rgba8Unorm` ($256 \times 32 \times 4 = 32{,}768\text{ bytes}$).
- **Row Index ($Y \in [0, 31]$):** Quantized directional lighting level, evaluated from $\mathbf{n} \cdot \mathbf{l}$.
- **Column Index ($X \in [0, 255]$):** Base palette index stored in `SodVertex::palette_index`.

#### WGSL Flat Shading & LUT Sampling Implementation
To prevent bilinear color bleeding across hard polygonal facet edges, the vertex shader outputs the palette index using the `@interpolate(flat)` attribute:

```wgsl
struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(flat) palette_index: u32,
    @location(1) @interpolate(flat) light_level: u32,
};

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Exact texel coordinate lookup: no bilinear filtering between adjacent indices!
    let tex_coord = vec2<i32>(i32(in.palette_index), i32(in.light_level));
    return textureLoad(t_palette_lut, tex_coord, 0);
}
```

---

## 4. Open Questions & Analysis Backlog

1. **`[BK-PAL-01]` Dynamic Palette Rotation in Night Scenes** (`[Bounded Observation]`): Disassembly of `PLAYONE.EXE` indicates timer-driven palette cycling for runway approach lights and lightning flashes.
   Precise register cycling ranges remain to be verified.
2. **`[BK-PAL-02]` CRT Phosphor Gamma vs sRGB Transfer** (`[Supported Inference]`): Vintage 1990s cathode-ray tube (CRT) monitors exhibited a native gamma curve of $\gamma \approx 2.4$.
   The current $256 \times 32$ LUT outputs linear sRGB values; an optional post-processing toggle is reserved for future milestones.
3. **`[BK-PAL-03]` Opcode `0x0156` `OP_SHADES` Bytecode Behavior**: `[Established]`, static: it stores `-clamp((N . L) >> 16, ±0x3FFF)` per normal for the shade opcodes ([`terrain-shade.md` § 3](../../playone-exe/terrain-shade.md#3-per-vertex-shade-shades-opcode-0x0156)).
   `L` is the world light at `DS:0x49EC`, written by the film-variable-13 handler `0x196C` (`[Bounded Observation]`: the one writer found; indirect stores unchecked), turned for a rotated object ([`light.md` § 1.2](../../playone-exe/light.md#12-who-hands-it-the-light)); no reading so far ties it to the `.SET` `time_of_day`.
   _Source: [SHADES lights from film variable 13](../../../work/2026-11/472_research-contradictions/journal.md#2026-11-13-shades-lights-from-film-variable-13-not-from-the-set-time-of-day)._
4. **`[BK-PAL-04]` Undocumented DAC Shimmer in 70 Hz Vertical Blank** (`[Hypothesis]`): Hypothesis that high-frequency palette register modification during active scan lines produced intentional horizontal gradient banding on authentic CRT monitors.

---

## 5. Attribution & Provenance

- **Dave Palmowski & Dean Newbury:** Comprehensive documentation of Stunt Island color groups, 16/32-level lighting ramps, and preservation of `si.pal`, `si.act`, and `shading.doc` in `corpus/siarchive/SITools/SpriteMaker/` and `corpus/siarchive/SITools/Docs/`.
- **Adrian Stephens (1997):** Analysis of subobject palette index mapping, conditional color substitution, and translucent propeller disc rendering (`corpus/siarchive/SITools/Docs/Adrian_Subobjects.txt`).
- **Doug Armknecht (2002):** Analysis of `.FLM` timeline horizon and sky palette indices (`horizon_sky_palette`) and color state tracking in `corpus/siarchive/Developer/SI_FLM_Format/` (`FLM_NOTES.md`, `FLM_FORMAT_DOUG_NOTES.txt`).
- **Neil Halelamien (2004):** Analysis of `.SET` time-of-day simulation scalars modulating palette lighting levels in `corpus/siarchive/Developer/Notes_SETFile/Stunt_Island_SET_fileformat_notes.txt`.
- **FreeFlight Development Team:** Analysis of `.ALL` palette container chunks (`0x8042` and `0x801E`) in `corpus/siarchive/Developer/FreeFlight/src/sires.cpp` and `SIPAL.H`.
- **Stunt Reel contributors (2026):** Milestone 1 & 2 $256 \times 32$ GPU LUT architecture, `@interpolate(flat)` pipeline design, and visual parity specification (`crates/stunt-render/`).

---
