---
summary: "`GVPOLY`/`GVPOLY16` shade as a Gouraud ramp on the palette index (`idx = base + (s >> 9)`, `s >> 10` for `GVPOLY16`), lit by the world light the var-13 handler writes, turned as `R · L` for a rotated actor, filled by a two-pass edge walk of each vertex's 8.8 shade; the ground takes no light."
sidebar_label: "Terrain shading (Gouraud)"
---
# `PLAYONE.EXE`: Terrain Shading (Gouraud in Palette-Index Space)

* **Binary**: `PLAYONE.EXE` (LZEXE 0.91), unpacked with [`unlzexe.py`](../../python/scripts/unlzexe.py) to the 200,524-byte load image (`build/re/playone.img`)
* **Method**: Capstone 16-bit disassembly of the unpacked image, cross-checked against the notebook addresses in [`sod-vm.md`](sod-vm.md) (`image_offset = notebook_address + 0x6F30`)
* **Scope**: the Gouraud polygon path of the display-list VM (`GVPOLY`, `GVPOLY16`): where the base colour comes from, how a per-vertex shade is computed, how the filler writes the framebuffer, and the light it uses
* **Anchors**: none new; how the ground itself is drawn is in [`world-scene.md`](world-scene.md)
* **Evidence tier**: `[Established]` for the instruction sequences, addresses and formulas below; `[Bounded Observation]` for the light's callers (section 4.2) and the actor light (section 4.3)

**Correction, 2026-11-04.**
The ground is not drawn by this path.
`PLAYONE` draws each ground polygon flat at its `MAP.BIN` colour from a leaf of the scenery tree in its own image, and paints the airfield's scenery tiles (`SCENERY2.RES`, `SCENERY3.RES`) over it ([`world-scene.md`](world-scene.md) sections 2, 3).
Sections 3 to 6 stand as the rule for `GVPOLY` objects; in the airfield shot only the hero aircraft uses it.
The readings in sections 1, 2, 7 and 9 that a ground polygon is a Gouraud ramp, or that `MAP.BIN`'s colour is not the player's, are superseded.
The 193/194/196 on patch 4, and their straight screen-space boundaries, are the edges and colours of the tiles drawn over it.

---

## 1. A `GVPOLY` polygon is a ramp on the palette index

PLAYONE draws each `GVPOLY` polygon as a **Gouraud ramp on the palette index itself**: 8.8 fixed point, 1/256-index resolution, high byte written per pixel.
There is no per-pixel depth term and no depth buffer.

## 2. No `MAP.BIN` in the image (superseded reading of the colour)

* No file-name literal `MAP.BIN` exists in the image (the only file literals are `game.cfg`, `game.var`, `pfont.bin`, `pilots`, `res\*.res`, `res\*.xmp|.xma|.xmm|.ess|.smp|.zcr`, `driver1..3.bin`, `vdata.bin`, `VAULT\*.FLM`, `VAULT\*.TKE`, `VAULT\*.*`, `VAULT\SPOOL.$$$`).
* The immediate `0x1E` (30, the `MAP_AREA` stride) occurs **zero** times in the code region `0x0000..0xD510`, so this binary never walks 30-byte patch records.
  The demo build streams/embeds its ground geometry instead (see [`sod-vm.md`](sod-vm.md)).
* Superseded: `0x9988: mov ch, byte ptr es:[si+1]` reads a `GVPOLY` base, not the ground's colour.
  The ground's `195` is the colour word of a leaf in the image's scenery tree, equal to `MAP.BIN`'s byte ([`world-scene.md`](world-scene.md) section 2).

## 3. Per-vertex shade: `SHADES` (opcode `0x0156`)

Dispatch `0x839C` -> handler `0x9481`.
Operand stream: `di_off, count, (nx, ny, nz)*count`.

```asm
9481  bf 68 74        mov  di, 0x7468      ; shade array in the work segment
9484  26 ad           lodsw es:[si]        ; offset into the shade array
9486  03 f8           add  di, ax
9488  26 ad           lodsw                ; count
948a  8b c8           mov  cx, ax
948c  26 ad           lodsw                ; nx
948e  f7 2e 72 80     imul word [0x8072]   ; Lx
9498  ...             ; ny * [0x8074], nz * [0x8076], accumulate into BP:BX
94ac  81 fd 00 40     cmp  bp, 0x4000
94b0  7c 03 bd ff 3f  jl / mov bp, 0x3fff ; clamp |dot| <= 0x3FFF
94b5  f7 dd           neg  bp
94b7  89 2f           mov  [di], bp        ; s = -clamp((N.L) >> 16)
```

`s = -clamp((N . L) >> 16, +/-0x3FFF)` per vertex normal, one word per emitted normal at `work:0x7468 + off`.

## 4. The light vector and the sun

| Item | Address | Notes |
|---|---|---|
| Light vector `L` | `work:0x8072/0x8074/0x8076` | set by `0x9106` inside the per-object setup entry `0x9100` (which also sets the model shift `0x806E` and projection scale `0x8070`) from `AX/BX/DX`; rotated in place by the display-list rotation op at `0xA8BC` and restored by `0xA9B8` (section 4.2) |
| Sun-billboard direction | `work:0x8078/0x807A/0x807C` | written by the film-variable-13 handler at `0x196C` (angle = var13 - 0x4000, trig at `0x824:0x05D2`, also stored at `DS:0x49EC`), read by the sun-disc drawer `0x908E` |

`L` is three words in the same layout as the negated sun vector six bytes later, and only the shading opcode reads it, so it is the scene light direction.
A static search finds no `lcall 0,0x9100` because the three callers address it as `lcall 0824:0EC0`, in the VM segment (section 4.2).

### 4.1 The entry decodes, but it is handed its light

`[Established]` for the instruction sequence.
Disassembled at image `0x9100`, the routine is a per-object setup that fills a 0x2E-byte state block at `work:0x806E` and then runs the display list:

```asm
9100  push ds / mov di,0x15d4 / mov ds,di   ; work segment: 0x15D4 here, 0x1DF8 at runtime (+0x824)
9106  mov [0x8072],ax ; mov [0x8074],bx ; mov [0x8076],dx   ; L, straight from the caller's AX/BX/DX
9111  sub ch,cl
9113  mov [0x806e],cx                     ; shift word: low byte is the exponent
911d  shr [0x8108],cl ; mov [0x8070],ax    ; projection scale
9124  cmp bp,0x200 / test against [0x8084] → one of two clip sets
914f  [0x807e]=0x3994 [0x8080]=0x4794 [0x8082]=0x1ab1
9167  [0x807e]=0x3943 [0x8080]=0x42ce [0x8082]=0x1afa
9161  lodsw ax,es:[si] / call ax           ; the first word of the stream is a code offset
```

So the light is not computed here: it arrives in registers from the caller (section 4.2).
What the routine does own is the block layout and the fact that `0x806E` is a **shift count, not a model origin**: its low byte is the exponent used at `0xADAC`, where a model coordinate pair `([si+0x0A],[si+0x0C])` becomes `((hi >> (0x10 - cl)) + (lo << cl)) - [0x8084]`.
The 0x17 words at `0x806E` are copied to the stack, passed through `0x1B75` and copied back at `0xB568`-`0xB585`, so that block is the walker's per-frame input.

### 4.2 Who hands it the light

`[Bounded Observation]` for the calls (DOSBox-X breakpoint plans `light-caller`, `light-callers-tilt`, `light-source`, `light-work` and `light-writers` in `tools/dosbox-x/plans/`, [`debugger-plans.md`](debugger-plans.md); `CTRY.FLM` and `INTRO.FLM`, both builds, 2026-11-04); `[Established]` for the instruction sequences.
`0x9100` is called once per drawn object, each with its own object segment in `ES` (the stream at `ES:0x000C`, `es:[2]` to `SI`, `es:[4]` to `BP`, `es:[8]` to `CH`, `[0x22EC]` pushed), from three sites:

| Call site (return) | Patch #3 return | Passes | Share of 40 calls, ticks 169-173 |
|---|---|---|---|
| `0x21F9` (`0x21FE`) in function `0x1DD5` | `0x2311` | `DS:0x49EC..0x49F0` unchanged | 24 |
| `0x234B` (`0x2350`) in function `0x1DD5` | `0x2463` | `DS:0x49EC..0x49F0` unchanged | 14 |
| `0x1D8D` (`0x1D92`) in function `0x1D5F` | `0x1EA5` | on the non-stored-matrix path, `R · L` doubled | 2 (one object, `ES = 0x608A`) |

The third caller is reached through `0x1CFB`.
Unless the object's flag `[si+0x0F] & 1` selects a stored matrix, it builds the object's rotation matrix from its three angles `[bx+0x10]`, `[bx+0x12]`, `[bx+0x14]` (`0824:04E5`, into `work:0x80D2`), multiplies it with the view matrix `0x80C0` into `0x808A` (`0824:060A`), transforms `DS:0x49EC` by the rotation `0x80D2` alone (`0824:071D`, `SI = 0x80D2` at `0x1D36`) and doubles the result into `AX/BX/DX`.
`071D` takes each output from one row, so the light it hands on is `R · L`; vertices go to the world as `R · p` ([`coordinates-and-units.md` § 3.4](../formats/concepts/coordinates-and-units.md#34-rotation-conventions--unit-quaternions-seam-2)), so the object-frame light would be `Rᵀ · L`.
`[Established]` for the instructions, from a static read; section 4.3 observes it live.
_Source: [the actor matrix builder 0x04E5 read statically](../../work/2026-11/274_actor-matrix-axes/journal.md#2026-11-09-the-actor-matrix-builder-0x04e5-read-statically)._ Inside the display list, the rotation op at `0xA8BC..0xA8EB` rotates `L` (and the vector at `0x8096`) by the op's cosine and sine for a sub-model, and the ops at `0xA99A` and `0xA9B8` save and restore the matrix and `L` around it.

`DS:0x49EC..0x49F0` is the world light.
The variable-13 handler `0x196C` is the one writer found (`[Bounded Observation]`: four direct references per word, [`memory-map-patch3.md`](memory-map-patch3.md), which a static count cannot extend to indirect stores, and the memory watch `light-writers`, described next).
The handler (Patch #3 `0x1A7F`) takes `a = var 13 - 0x4000` and a fixed second angle `b = 0x71C` (about 10 degrees) to the trig `0824:05D2` (image `0x8812`), which looks both up at `angle >> 4` in the 4096-step table at `work:0x19AA` and returns three Q15 products floored by `imul; shl ax, 1; rcl dx, 1`; the handler stores them as
`L = (cos a cos b, -sin a, -cos a sin b)` at `DS:0x49EC` and negated at `work:0x8078` for the sun disc ([`palette-fade.md` § 3.2](palette-fade.md#32-other-readers-of-the-live-variables)).
Variable 13 is so the sun's angle from the zenith, turned `b` out of the DOS `x`-`y` plane.
`[Established]` for the formula, static; it reproduces both lights observed live, `(99, 32766, -17)` at variable 13 = `0x002D` (below) and `(-12259, 30310, 2147)` at `0xF02D`, which a break on `0x196C` and its `ret` logged on `BALLOON.FLM` (Patch #3, ticks 53 on, every entry); the table is `round(32767 sin)` over its first half and one more than that half's negation over its second, checked word for word against the image.
The renderer computes `L` this way (`ShadeLight::world` in `crates/stunt-core/src/sod/light.rs`).
_Source: [the sky drawer, the sun disc and the var-13 light read live on BALLOON](../../work/2026-11/617_zenith-bands-sun-disc/journal.md#2026-11-20-the-sky-drawer-the-sun-disc-and-the-var-13-light-read-live-on-balloon)._
Its caller `0x0F50`, in the frame step `0x0EE9`, passes `[0x4888 + 0x98]`, variable 13's copy in the film-state snapshot.
It is entered with `var 13 = 0x002D` on `CTRY.FLM` on both builds (first at tick 74 unpatched in the earlier plans, which armed late; 51 in the series below, and 53 patched) and on `INTRO.FLM` unpatched (ticks 48, 159 and 204; no patched `INTRO` run), and the world light it stores is `(99, 32766, -17)`.
`DS:0x49EC` held that value at every sample: ticks 59, 160-587 (`light-work`), 204 and 462.
The memory watch `light-writers` saw no changing write, but both of its runs ended on the 120 s timeout soon after tick 75, so it does not cover the film; `light-world-series` below does.

So every object set up through `0x9100` without a rotation is lit by the world light, a function of variable 13 alone, and a rotated object by that light in its own frame.
The ground takes no light: its leaves are drawn flat and never pass through `0x9100` ([`world-scene.md`](world-scene.md) section 2).
The per-shot tilts of section 8 are the light of rotated objects and sub-models, sampled at `work:0x8072` after the last object of the frame was set up.
At every sampled tick of both films the world light was `(99, 32766, -17) / 32767` with variable 13 at `0x002D`, the handler's formula above at that value.

`[Bounded Observation]` for the series over the whole of `CTRY.FLM` (plan `light-world-series`: a break on `0x196C`, Patch #3 `0x1A7F`, to `stop_tick = 1342`, logging the registers (`AX` is variable 13) and `DS:0x49EC..0x49F0` on every entry; one film, DOSBox-X 2026.10.01, 2026-11-05, both runs on the committed plan).
The handler was entered 161 times unpatched (film clock 51 to 1340) and 156 times on Patch #3 (53 to 1340), and every entry carried the same values:

| Build | Entries | Clock range | `AX` (variable 13) | `DS:0x49EC..0x49F0` on entry | Caller |
|---|---|---|---|---|---|
| unpatched | 161 | 51-1340 | `0x002D` on all | `6300 fe7f efff` = `(99, 32766, -17)` on all | return `0x0F53` |
| Patch #3 | 156 | 53-1340 | `0x002D` on all | `(99, 32766, -17)` on all | return `0x1066` |

Variable 13 never leaves `0x002D` at any entry, and the light on entry (what the previous entry stored) never leaves `(99, 32766, -17)`.
The entries are not evenly spaced (usually 3 to 6 ticks apart; the largest gaps are 224 ticks unpatched (51 to 275) and 243 patched (53 to 296)).
The data does not distinguish whether the handler was not entered during a gap or the breakpoint missed an entry.
That does not matter if `0x196C` is the only writer: it stores a function of `AX` unconditionally, so the light is `f(0x2D)` from the first entry to the end of the film.
That conclusion holds only under the premise that `0x196C` is the only writer, which has the tier of the premise (`[Bounded Observation]`, above); the residual risk is another writer whose change is undone before the next entry.
Within `CTRY.FLM` the only per-frame differences in `work:0x8072` (section 8) would then be the rotated copies of rotated objects.

_Found 2026-11-04; the whole-film series added 2026-11-05; see the [parity log](../../work/2026-10/parity-log/log.md)._

### 4.3 A rotated actor is lit by `R · L`

`[Bounded Observation]`, `CTRY.FLM`, unpatched build, DOSBox-X 2026.10.01, two runs of plan `actor-light` (`tools/dosbox-x/plans/`): breaks at `0x1D20` (the angle words in `BX`, `BP`, `SI`), `0x1D49` (the `0824:071D` result in `DX`, `BP`, `DI`, with `work:0x80D2`, `0x80C0` and `0x808A`), `0x1D8D` (the object segment) and the `OP_SHADES` loop head `0x948C` (`work:0x8072` and the normal at `ES:SI`).
The one object on the `0x1CFB` path is the biplane, actor 0, shape `0x7F37`, pitched about 37 degrees nose down and turned about 167 degrees (angle words `0xE5CB`, `0x000E`, `0x88D2` at film tick 166).

* **The handed-on light is `R · L`.**
  On 12 hits between film ticks 166 and 195 the doubled result equals `work:0x80D2 · DS:0x49EC` to within 2 per component.
  `Rᵀ · L` differs by up to about 6,600 in `z` on the same hits: at tick 166, `R · L` is `(-19299, 26136, -4223)`, the handed-on light `(-19300, 26134, -4224)`, and `Rᵀ · L` `(-19752, 26140, 38)`.
* **`R` is the builder's matrix.**
  `work:0x80D2` equals `Ry(-w2) Rx(w1) Rz(w0)` from the angle words to within 0.0017 per entry (Q15 and the 12-bit angle tables), and `work:0x808A` equals `V · R` as `0824:060A` computes it (Q15 products, shifted right by 15), with no difference on any hit, `V` being `work:0x80C0`: the composition of [`coordinates-and-units.md` § 3.4](../formats/concepts/coordinates-and-units.md#34-rotation-conventions--unit-quaternions-seam-2), observed live.
* **`OP_SHADES` uses it unchanged.**
  In a second run, 200 hits from film tick 176 to 186, all in the biplane's object segment, its first `SHADES` list in each of five frames dots its normals with a `work:0x8072` equal word for word to the light handed on at `0x1D49` in that frame (the two breaks read the film clock up to one tick apart).
  A second list in the same object runs with the light turned about `Z` (the `z` component kept, for example `(12354, -29942, -4912)` at tick 176 against `(-19260, 26044, -4912)`): a sub-model's `ROTZ`, which turns `L` with the matrix (section 4.2).

So `PLAYONE` shades a rotated actor as if it were turned the opposite way, and a faithful renderer lights an actor's shape with `R · L`, `R` its slot rotation in DOS axes.
Our evaluator's slot rotation reproduces the handed-on light to within about 120 per component at film ticks 166, 175 and 186.
_Source: [the actor light observed live](../../work/2026-11/474_actor-light/journal.md#2026-11-16-the-actor-light-is-r--l-live)._

## 5. Index composition

Opcode `0x0168` (`GVPOLY`, handler `0x995C`), Gouraud route (`work:[0x806B]` set), after the edge builder `0xC9D4` has read the count and registers:

```asm
99c9  26 ad           lodsw es:[si]        ; (ramp base << 8) | count
99cb  8b c8           mov  cx, ax          ; CH = base palette index, CL = count
99e5  8b 87 68 74     mov  ax, [bx+0x7468] ; s
99e9  d1 f8           sar  ax, 1           ; s / 2, fraction kept in AL
99eb  02 26 2e 81     add  ah, [0x812E]    ; + global one-step offset G
99f1  33 c0           xor  ax, ax          ; clamp index part >= 0
99f3  02 e5           add  ah, ch          ; INDEX = base + light
99f5  89 45 02        mov  [di+2], ax      ; store (index << 8) | fraction
```

```
s      = -clamp((N . L) >> 16, +/-0x3FFF)
idx    = max(0, highbyte(s >> 1) + G) + base
vertex = (idx << 8) | lowbyte(s >> 1)
```

Opcode `0x02BE` (`GVPOLY16`, handler `0x9A24`; Patch #3 `0x8C2F`) runs the same per-vertex loop with `sar ax, 2` (`c1 f8 02` at `0x9AB8`, Patch #3 `0x8CC3`) in place of `sar ax, 1`, so `idx = max(0, highbyte(s >> 2) + G) + base`, one ramp step per 1,024 units of `s`.
Its flat variant at `0x9A58` (used when `work:[0x806B] == 0`) does `sar ax, 2` (`0x9A5C`, Patch #3 `0x8C67`), clamps at 0, then `shr ax, 1`, so `idx = base + (s >> 11)` for `s >= 0`. `[Established]`, static, both builds.
_Source: [GVPOLY16 shifts its shade by two](../../work/2026-11/472_research-contradictions/journal.md#2026-11-14-gvpoly16-shifts-its-shade-by-two-and-reads-its-ramp-after-the-registers)._

**The global offset `G` is 0 in the shipped build.**
At `0x0E1C` startup computes `G` from `DGROUP:0x713`, which is `0xFF` in the image (`neg al; mov es:[0x812E], ah`).
So there is no constant global darkening anywhere: every visible offset has to come from the light term.

## 6. The filler writes an index ramp

`[Established]`, static, in the unpatched image (`mise run re-tool -- disasm 0x995C 0x9A24`, `0xC9C0 0xCA5D`, `0xCA5D 0xCC53`, `0xCDAE 0xCF39` and `0x75DB 0x77E0`; the Patch #3 image not read, nothing traced live).
The Gouraud route of `GVPOLY` builds two span tables with the one builder `0xCA5D` and fills from both:

1. **Columns.**
   With `work:[0x812D] = 0xFF` (`0x99AA`), `0xC9D4` copies each vertex's `(row, column)` into `work:0x4250` (twice, so a walk can wrap) and runs into `0xCA5D`, which writes each row's left and right columns at `[work:0x1952] + 0x0A`, stride 4.
   The walks start at the **first** vertex in stream order on the top row (`0xC9D4` updates its start only on a strictly lesser row).
2. **Shades.**
   `0x99C1` moves the table pointer past the first table, overwrites each copied column with the vertex's 8.8 shade (section 5; `0x99F5`, `0x99F8`) and calls `0xCA5D` again, so the same walks fill a second table with each row's left and right shades.
   These walks start at the **last** vertex on the top row (`0x99D9..0x99DF` takes every equal row).
3. **Fill.**
   `0x9A15` calls the filler `0x75DB` with `SI` on the column table and `BX` on the shade table.

**The left walk** (`0xCAE7`, backward through the vertices, `sub si, 4`) is the Gouraud stepper `0xCB18` in both passes, columns included.
From its start it skips vertices above it with the start fixed, restarts at a vertex on its own row (a horizontal edge), and takes the first vertex below as the edge's end (`0xCB21..0xCB2E`).
Over `rows = y1 - y0` it divides `|v0 - v1|` (a signed word) by `rows` with two `div`s into a 16.16 step, negated for a falling edge (`neg ax; sbb bx, 0` at `0xCB65`), and starts a 16.16 accumulator at `v0` plus the **second `div`'s remainder** in its low word (`DX`, left from `0xCB43`/`0xCB4A`).
Row `y0 + r` takes the accumulator's high word after `r` steps (`0xCB7C..0xCB83`), for `r` from 0 to `rows - 1`; the edge's end vertex starts the next edge, and on the polygon's bottom row (`[0x41D2]`) or the clip's (`[0x41C6]`) `movsw` writes the end vertex's own value (`0xCB94`).

**The right walk** (forward, `add si, 4`) is the `POLYZ` walk `0xCDE6`, reached by `jmp 0xCDE6` at `0xCBA6` unless the polygon's top row is above the clip's (`[0x41D0] < [0x41C4]`), when `0xCBA9` cuts the edge at the clip row by `imul`/`idiv`, as the left walk does at `0xCAF0`, and steps it like the left walk.
It finds its edge as the left walk does, then with `d = v0 - v1` (a signed word):

* **Steep** (`|d| <= rows`, `0xCE4E` rising, `0xCEE4` falling): a midpoint error term starts at `rows`, loses `2|d|` a row and gains `2 * rows` with a one-unit step on each borrow, so row `y0 + r` is `v0 ± floor((2|d|r + rows - 1) / (2 rows))`.
* **Rising shallow** (`|d| > rows`, `0xCE09`): the same 16.16 step, the accumulator starting half a step ahead (`sar bx, 1; rcr dx, 1; add ax, bx` at `0xCE17..0xCE1B`), so row `y0 + r` is `high(v0 + (r + 1/2) step)` from `r = 0`.
* **Falling shallow** (`d > rows`, `0xCE91`): row `y0` is `v0` itself (`0xCE9C`), then row `y0 + r` is `high(v0 - (r - 1/2) step)`.
  On the polygon's bottom row it writes the end value plus half the step's whole part (`sar bx, 1; add ax, bx` at `0xCED8`), not the end value.
* Every other edge ending on the bottom row writes its end vertex's value there (`movsw`).

A polygon on one screen row (`[0x41D0] == [0x41D2]`) takes `0xCAB4` in both passes, which writes the bounds `[0x41CC]`, `[0x41CE]` as the row's two ends.
The shade pass reuses them as **shades**: its span runs from the least to the greatest column and is shaded `least column` throughout (the step, `(greatest - least) / (greatest - least + 1)`, truncates to 0), so its index is 0 or 1.

**The filler** `0x75DB`, per row (the route at `0x760C`; the one at `0x76D6`, which also accumulates `SI` into `DX` per pixel, runs only when `DGROUP:0x713` is not negative, and it is `0xFF` in the image, `js` at `0x7607`):

```asm
760c  ad              lodsw                ; span x1
760f  ad              lodsw                ; span x2
7610  2b c1           sub  ax, cx
7612  40              inc  ax              ; width = x2 - x1 + 1; skip the row unless > 0
761a  8b 47 02        mov  ax, [bx+2]      ; right end value (8.8)
761d  2b 07           sub  ax, [bx]        ; - left end value
761f  99              cwd
7620  f7 f9           idiv cx              ; per-pixel delta = (right - left) / width
7671  aa              stosb es:[di], al    ; write palette index (high byte)
7672  02 e2           add  ah, dl
7674  12 c6           adc  al, dh          ; accumulate the full 16-bit index:fraction
76c7  81 c5 40 01     add  bp, 0x140       ; next scanline
```

The step divides by the span's width, not its width less one, so the right end's shade is never reached; the 16-bit accumulate wraps, and the written index is its high byte, the floor.
A span starting left of the clip (`[0x2294]`) advances its start shade by `step * (clip - x1)` (`0x762D..0x763B`).
The interpolation is **linear in screen space** and happens in index space, but along the two walked edges and then across each row, not as one plane: a polygon of four or more corners whose shades are not coplanar on screen can fill differently from the triangle fan we draw, and the walk moves some of a triangle's pixels too (the sweep in [`aircraft-shading.md` § 2](../parity/aircraft-shading.md#2-the-edge-walk-and-the-vertex-fraction)).
`stunt_core::sod::gouraud::walk_value` is this rule in integers.
_Source: [the walk read out of `0xCA5D` and `0x75DB`](../../work/2026-12/1465_gouraud-edge-walk/journal.md#2026-12-01-the-walk-read-out-of-0xca5d-and-0x75db)._

## 7. Consequences for parity

* Inside one polygon the written index is `base + floor(k)` for a continuously varying `k`, so pixels fall into two to four adjacent ramp entries with **hard boundaries along straight lines** on a triangle: the level sets of a linear function of screen position (section 6's walk bends them on a polygon of four or more corners).
  For ground seen by a pitched camera a constant-screen-`y` iso-line is approximately a constant-world-`z` line (the 18-20 m boundary measured from the captures), but it is not a plane in world `(x, z)`, which is why a world-space plane fit and a per-patch lookup both fail (section 9, [Ruled out](#ruled-out)).
* Per-shot movement can only come from `L` or from a different ground polygon with different vertex normals.
  The scale is `idx = base + (s >> 9)` for `GVPOLY` (`s >> 10` for `GVPOLY16`), so **one ramp step is 512 units of `s`** (1,024 for `GVPOLY16`): a small change of `N . L`.
  A faithful reconstruction needs `L` exactly, not merely "a sun".
* A flat polygon whose vertex normals are all equal produces no ramp.
  The three shades inside `MAP.BIN` patch 4 are scenery tiles drawn over it, not a ramp (see the correction above).
* An exact implementation needs per-vertex `s`, the 8.8 shade of section 5, and section 6's walk: edge by edge, then across each span, floored.
  Screen-linear interpolation of a triangle fan (`@interpolate(linear)`) only approximates it; the renderer walks the per-frame shapes' polygons and fans the world's ([ADR 0062](../../docs/adr/0062-per-frame-gouraud-polygons-are-filled-by-playones-edge-walk.md)).

## 8. Measured inputs: the light and the additive-only rule

`[Bounded Observation]` for the samples, `[Supported Inference]` for the consequence.
These samples read `work:0x8072` once per frame, so they show the light of the last object set up in that frame: the world light after scenery, a rotated copy after a rotated object (section 4.2).
The light vector was measured live with [`probe_playone_light.py`](../../python/scripts/probe_playone_light.py) (DOSBox-X TAC harness, film `CTRY.FLM`).
At the post-retrace trap the display-list work segment is `0x1DF8` (far pointer at `DS:0x0542`); `work:0x8072` holds the light of the last object set up (the world light for an unrotated one, a rotated copy otherwise), `DS:0x49EC` holds the world light in its first three words, and `work:0x8078` holds the world light negated.
`L` is a unit vector at 1.0 = 32767 (magnitudes 32761-32766):

| Film clock | `L` at `work:0x8072` |
|---|---|
| 14, 65, 448, 702, 900, 1100, 1251 | `(99, 32766, -17)` (straight up) |
| 155 | `(-19344, 26134, -4016)` |
| 276 | `(-15780, 25000, -14120)` |
| 345 | `(-9156, 28402, -13524)` |
| 564 | `(-570, 31498, -8998)` |

`N` is scaled the same way, so `(N . L) >> 16` peaks at `0x4000`, exactly the clamp constant.
The shade array (`work:0x7468`) changes with the tilt (negative entries at clock 564), so the harness observes a real per-frame lighting state.

The index composition adds a non-negative offset (`G = 0`) to a per-polygon base byte, so **a polygon can never be drawn darker than its own base colour**.
The captures draw the airfield at 193, 194, 195 and 196, values on both sides of `MAP.BIN`'s 195, which one base cannot produce.
The answer is not a base per ground polygon: the airfield is patch 4 at 195 with tiles of 193, 194 and 196 on top ([`world-scene.md`](world-scene.md) section 3).
This is why no per-frame light fit ever worked.

_Found 2026-10-23 at `b44c6bc`; see the [parity log](../../work/2026-10/parity-log/log.md)._

## 9. What the captures show on the flat airfield

`[Bounded Observation]`, `CTRY.FLM`, 114 scored frames.
Our render's index and layer planes were joined to the capture at the same `film_tick`; view depth `w` and screen position were reconstructed for the colour-195 flat patches by intersecting each pixel ray (authored camera from `palette_controls.json`, 45 degree FOV, 4:3, the 200/185 vertical squeeze, roll about the view axis) with the plane `y = 0`.
That is exact because all 12 colour-195 patches carry raw y 0.

* **The data colour is almost never drawn.**
  The capture draws 195 on under 1% of those pixels.
  The whole patch sits at one neighbouring ramp entry for long stretches and switches between them:

  | `film_tick` | eye height (m) | pitch (deg) | capture index on our flat terrain | share |
  |---|---|---|---|---|
  | 10 | 14.00 | -13.8 | 194 | 90% |
  | 97 | 13.40 | -13.7 | 195 | 45% |
  | 185 | 10.29 | -13.6 | 193 | 41% |
  | 273 | 7.02 | -13.2 | 196 | 50% |
  | 360 | 4.32 | -13.2 | 194 | 44% |
  | 404 | 3.59 | -13.2 | 196 | 92% |
  | 448 | 3.26 | -13.1 | 196 | 92% |
  | 667 | 3.14 | -12.2 | 196 | 93% |
  | 1063 | 2.89 | -0.7 | 193 | 79% |
  | 1194 | 2.89 | -0.5 | 193 | 92% |

* **Not the palette, the map or the fade.**
  Palette entries 192-199 are byte-identical at ticks 10, 273, 448 and 667 (`[36,69,20]` to `[101,162,69]`), so 194 and 196 are genuinely different framebuffer values.
  Only the fade (from about tick 990) dims them, and the shifts happen before it.
* **One polygon, up to three shades.** 61,205 flat-terrain samples (every second frame, every fourth pixel; pixel ray to `y = 0`, first `MAP.BIN` patch in loader order containing the point) land on record 4, the airfield, where the capture draws 196 on 50%, 194 on 27% and 193 on 13% (rest edge and prop pixels).
  A pixel-ID render over all 114 frames (`DBG_TERRAIN_ID`, every patch at its own index) agrees: record 4 holds 2,438,973 of 3.35 million terrain pixels and is drawn 196 on 58.3%, 194 on 24.3%, 193 on 15.4%, 195 on 0.3%.
  All five of its anchors carry `f[10] = 31`, so no per-patch or per-anchor field is the driver.
* **The split follows screen position.**
  At tick 273 the capture splits 194 (far) from 196 (near) inside the patch, with no data-colour edge within 3 px of the boundary (328 boundary nodes).
  The boundary slope is about 0.23 rows per pixel against 0.30 for a constant-`w` line and 0 for a scanline, at reconstructed `w` of 18-20 m with camera roll 340 degrees.
  That matches the straight screen-space iso-index line of section 1, not a world plane.
* **The level changes per shot, not with the camera.**
  Ticks 273 (eye 7.0 m) and 448 (eye 3.3 m) share pitch -13.2 degrees and view direction yet differ (far ground 194 against a uniform 196).
  The sky moves on the same timescale (top-of-sky mode 234 at tick 10 to 228 at tick 1194) but not monotonically with the ground.
* **Pooled by depth** (all frames): below 10 m the capture draws 196 on 89% of flat pixels, 20-30 m 194 on 81%, 30-40 m 194 on 77%, 60-400 m mostly 196 (61-73%).
  No fixed depth law reconciles near and far bins across frames.
* **Size of the lever.**
  One ramp step shifts about 40% of terrain pixels by one palette index, and terrain carries about 45% of the loss on both films.

_Found 2026-10-23 at `42cb36f`; see the [parity log](../../work/2026-10/parity-log/log.md)._

## Ruled out

The data-side and renderer-side explanations for the ground shade, all negative (scores are `mean_ssim_scored`, CTRY / INTRO; baseline 0.7708 / 0.6762 at the time):

* **Per-patch or per-anchor shade from `MAP.BIN`.**
  `f[10]` is 31 on patches 1, 4, 7, 25, 28 and the airfield; it is 0 on 826 of 1,024 anchors and 27-29 or 2-13 on far and coastal patches (10, 17, 18, 22, 29, 33, 39).
  An interpolated `f[10]` would be uniform on patch 4.
  The `num`/`bounds` words and `f[8]` (the only field that varies on patch 4: 1, 8, 102, 115, 116; meaning `[Unknown]`) do not explain it either.
  The community reimplementation (`FreeFlight/src/sisland.cpp`) draws each `MAP_AREA` as one flat colour and reads no `f[]` scalar.
* **Uniform terrain offset** (`DBG_TERRAIN_SHADE`): -1 gives 0.7643 / 0.6725, +1 gives 0.7683 / 0.6675, +2 gives 0.7548 / 0.6506.
  Worse than 0 on both films.
* **Fixed-distance depth cue** (`DBG_TERRAIN_CUE`, +1 inside / -1 outside a threshold): 15 m 0.7574 / 0.6667, 25 m 0.7572 / 0.6677, 40 m 0.7586 / 0.6689, 80 m 0.7625 / 0.6689; restricted to ramp 192-199 at 15 m 0.7601 / 0.6727.
  The single-frame fit (tick 273: +1 at 10-19 m, -1 beyond 40 m) averaged +0.36 in the 0-19 m bin over 114 frames.
  There is no per-pixel depth term in the player.
* **Coplanar draw order** (`DBG_DEPTH_LE`, `LessEqual` instead of `Less`, standard depth): both films identical to four decimals.
  The tiles do tie the terrain, but not exactly: their quads and the terrain's fan triangles are different triangulations of one plane and round to different depths ([`world-scene-residuals.md`](world-scene-residuals.md) section 6.1).
* **Geometry:** all 12 colour-195 patches are flat and convex; fan triangulation area equals polygon area for all 166 active patches.
* **A per-shot terrain light.**
  The ground is drawn flat and takes no light ([`world-scene.md`](world-scene.md) section 2); the world light `DS:0x49EC` held one value at every sample (section 4.2), and the tilted values in section 8 belong to rotated objects.
* **`Rᵀ · L` (the object-frame light) for a rotated actor**, and a `SHADES` or `0xA8BC` step that turns `R · L` back into it for the actor's body: the light handed on and the light `SHADES` dots the body's normals with are both `R · L` (section 4.3).
  _Source: [the actor light observed live](../../work/2026-11/474_actor-light/journal.md#2026-11-16-the-actor-light-is-r--l-live)._
* **A world light tabulated at `(99, 32766, -17)` for every value of variable 13**, which the renderer drew until 2026-11-20: `BALLOON.FLM`'s `0xF02D` stores `(-12259, 30310, 2147)` (section 4.2).
  _Source: [the sky drawer, the sun disc and the var-13 light read live on BALLOON](../../work/2026-11/617_zenith-bands-sun-disc/journal.md#2026-11-20-the-sky-drawer-the-sun-disc-and-the-var-13-light-read-live-on-balloon)._
* **"The ground shade is world-fixed, not Gouraud."**
  An earlier reading was wrong: the player interpolates the index per vertex in screen space (sections 3-6).

## Open questions

1. The renderer round for the ground is the terrain-under-props change of [`world-scene-residuals.md`](world-scene-residuals.md) section 6. ([#69](https://github.com/neilsh/stunt-reel/issues/69))
2. The light the `0x1CFB` path hands on when the stored-matrix flag `[si+0x0F] & 1` skips `071D`, since it then leaves `AX`, `BX`, `DX` as it found them.
   Read statically (`[Established]`): that branch (`0x1D02..0x1D12`) copies `work:0x809C` into the draw matrix `0x808A` in place of `V · R`, and `0x12C2..0x12D2` builds `0x809C` with the builder `0824:04E5` with its yaw argument zeroed (`xor si, si`; `SI` is the yaw, as at `0x1D1A`) and the other two from the words pushed at `0x12A5..0x12A6`, so such an object is drawn without its own rotation; that those two are the view's roll and pitch is `[Supported Inference]` from the view build at `0x12A7` they also feed.
   The walk that reaches it (`0x1BE6..0x1C0A`, through `0x1C00`) leaves `AX` 0 or what its walk of the slot's subtree left, and does not write `BX` or `DX`, so the light is what earlier code left in them, not a computed light.
   `[Supported Inference]`: no hero aircraft takes this branch, since their drawn shapes turn with their slot angles; which slots set the flag is not known.
   _Source: [the stored-matrix branch read](../../work/2026-12/1498_vertex-level-offsets/journal.md#2026-12-01-the-stored-matrix-branch-does-not-light-the-hero-aircraft)._
   (Which way a sub-model's `ROT*` turns `L` is answered: `ROTZ` turns it by `Rz(a)ᵀ`, the inverse of the vertices' turn, and `ROTX` and `ROTY` leave it, [`sod-vm-execution.md`](sod-vm-execution.md) § 8.7.)
