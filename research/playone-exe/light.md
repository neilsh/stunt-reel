---
summary: "PLAYONE's light: the world light the var-13 handler writes, its callers, a rotated actor lit by R · L, the tilted light sampled live, and how high the vault films set the sun."
sidebar_label: "Light"
---
# `PLAYONE.EXE`: The Light

* **Binary**: `PLAYONE.EXE` (LZEXE 0.91), unpacked with [`unlzexe.py`](../../python/scripts/unlzexe.py) to the 200,524-byte load image (`build/re/playone.img`)
* **Method**: Capstone 16-bit disassembly of the unpacked image, DOSBox-X breakpoint plans and live probes
* **Scope**: the light vector `L` that `OP_SHADES` dots each normal with: where it is computed, who hands it to the display-list entry, and how a rotated object turns it; how the shade becomes a palette index is in [`terrain-shade.md`](terrain-shade.md)
* **Evidence tier**: `[Established]` for the instruction sequences and the light formula; `[Bounded Observation]` for the light's callers (§ 1.2), the actor light (§ 1.3) and the samples (§ 2)

## 1. The light vector and the sun

| Item | Address | Notes |
|---|---|---|
| Light vector `L` | `work:0x8072/0x8074/0x8076` | set by `0x9106` inside the per-object setup entry `0x9100` (which also sets the model shift `0x806E` and projection scale `0x8070`) from `AX/BX/DX`; rotated in place by the display-list rotation op at `0xA8BC` and restored by `0xA9B8` (§ 1.2) |
| Sun-billboard direction | `work:0x8078/0x807A/0x807C` | written by the film-variable-13 handler at `0x196C` (angle = var13 - 0x4000, trig at `0x824:0x05D2`, also stored at `DS:0x49EC`), read by the sun-disc drawer `0x908E` |

`L` is three words in the same layout as the negated sun vector six bytes later, and only the shading opcode reads it, so it is the scene light direction.
A static search finds no `lcall 0,0x9100` because the three callers address it as `lcall 0824:0EC0`, in the VM segment (§ 1.2).

### 1.1 The entry decodes, but it is handed its light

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

So the light is not computed here: it arrives in registers from the caller (§ 1.2).
What the routine does own is the block layout and the fact that `0x806E` is a **shift count, not a model origin**: its low byte is the exponent used at `0xADAC`, where a model coordinate pair `([si+0x0A],[si+0x0C])` becomes `((hi >> (0x10 - cl)) + (lo << cl)) - [0x8084]`.
The 0x17 words at `0x806E` are copied to the stack, passed through `0x1B75` and copied back at `0xB568`-`0xB585`, so that block is the walker's per-frame input.

### 1.2 Who hands it the light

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
`[Established]` for the instructions, from a static read; § 1.3 observes it live.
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

The renderer follows variable 13 for actors: each frame computes their light from that tick's value (`FilmScene::frame_with`), while scenery, view-facing props and load-time meshes keep the first slice's (`RelitShapes::light`).
`LOCATION.FLM` takes variable 13 from 45 to 13835, and there the change brings our pages closer to the captures, the helicopter's side window at tick 7712 among them: `[Supported Inference]` that `PLAYONE`'s actor light follows a changing variable 13, not a live read.
_Source: [actors follow variable 13 per tick](../../work/2026-12/3706_per-tick-actor-light/journal.md#2026-12-27-actors-follow-variable-13-per-tick)._

So every object set up through `0x9100` without a rotation is lit by the world light, a function of variable 13 alone, and a rotated object by that light in its own frame.
The ground takes no light: its leaves are drawn flat and never pass through `0x9100` ([`world-scene.md`](world-scene.md) section 2).
The per-shot tilts of § 2 are the light of rotated objects and sub-models, sampled at `work:0x8072` after the last object of the frame was set up.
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
Within `CTRY.FLM` the only per-frame differences in `work:0x8072` (§ 2) would then be the rotated copies of rotated objects.

_Found 2026-11-04; the whole-film series added 2026-11-05; see the [parity log](../../work/2026-10/parity-log/log.md)._

### 1.3 A rotated actor is lit by `R · L`

`[Bounded Observation]`, `CTRY.FLM`, unpatched build, DOSBox-X 2026.10.01, two runs of plan `actor-light` (`tools/dosbox-x/plans/`): breaks at `0x1D20` (the angle words in `BX`, `BP`, `SI`), `0x1D49` (the `0824:071D` result in `DX`, `BP`, `DI`, with `work:0x80D2`, `0x80C0` and `0x808A`), `0x1D8D` (the object segment) and the `OP_SHADES` loop head `0x948C` (`work:0x8072` and the normal at `ES:SI`).
The one object on the `0x1CFB` path is the biplane, actor 0, shape `0x7F37`, pitched about 37 degrees nose down and turned about 167 degrees (angle words `0xE5CB`, `0x000E`, `0x88D2` at film tick 166).

* **The handed-on light is `R · L`.**
  On 12 hits between film ticks 166 and 195 the doubled result equals `work:0x80D2 · DS:0x49EC` to within 2 per component.
  `Rᵀ · L` differs by up to about 6,600 in `z` on the same hits: at tick 166, `R · L` is `(-19299, 26136, -4223)`, the handed-on light `(-19300, 26134, -4224)`, and `Rᵀ · L` `(-19752, 26140, 38)`.
* **`R` is the builder's matrix.**
  `work:0x80D2` equals `Ry(-w2) Rx(w1) Rz(w0)` from the angle words to within 0.0017 per entry (Q15 and the 12-bit angle tables), and `work:0x808A` equals `V · R` as `0824:060A` computes it (Q15 products, shifted right by 15), with no difference on any hit, `V` being `work:0x80C0`: the composition of [`coordinates-and-units.md` § 3.4](../formats/concepts/coordinates-and-units.md#34-rotation-conventions--unit-quaternions-seam-2), observed live.
* **`OP_SHADES` uses it unchanged.**
  In a second run, 200 hits from film tick 176 to 186, all in the biplane's object segment, its first `SHADES` list in each of five frames dots its normals with a `work:0x8072` equal word for word to the light handed on at `0x1D49` in that frame (the two breaks read the film clock up to one tick apart).
  A second list in the same object runs with the light turned about `Z` (the `z` component kept, for example `(12354, -29942, -4912)` at tick 176 against `(-19260, 26044, -4912)`): a sub-model's `ROTZ`, which turns `L` with the matrix (§ 1.2).

So `PLAYONE` shades a rotated actor as if it were turned the opposite way, and a faithful renderer lights an actor's shape with `R · L`, `R` its slot rotation in DOS axes.
_Source: [the actor light observed live](../../work/2026-11/474_actor-light/journal.md#2026-11-16-the-actor-light-is-r--l-live)._

`[Established]` for the arithmetic, from a static read of `0x8725` and `0x1D20..0x1D53`: each component of the handed-on light is `2 * ((R · L) >> 16)`, and `R`'s nine words are floored Q15 products, so an angle of zero gives a diagonal of 32766 and an actor at rest under `(99, 32766, -17)` is lit by `(98, 32764, -18)`.
[`ShadeLight::for_actor`](../../crates/stunt-core/src/sod/light.rs) computes the same integers, reading the angle words back from the actor's quaternion, and gives `(-19300, 26134, -4224)` at tick 166, the handed-on light.
With the pitch at or past 90 degrees the recovered words are another set for the same rotation, so the floored result can differ by a few units.
_Source: [the actor's light in integers](../../work/2026-12/3399_clipped-gouraud-and-actor-light/journal.md#2026-12-24-the-actors-light-in-integers)._

### 1.4 How high the films set the sun

The light's `y` is `-sin(var 13 - 0x4000)`, so the sun stands `asin(cos(var 13 · 2π / 65536))` above the horizon, whatever the fixed tilt `b`.
`[Bounded Observation]` over the 13 `.FLM` files of the demo's and the full game's vaults (11 distinct films), keys interpolated tick by tick:

| Films | Sun elevation |
|---|---|
| `CTRY`, `INTRO`, `BOMB`, `HIGHWAY`, `HIGHWAYD`, `LAND`, `PLANES`, `TRAINTNL` | 89.8 degrees throughout (`var 13 = 0x002D`) |
| `BALLOON` | 67.7 degrees throughout (`0xF02D`) |
| `LOCATION` | 90 down to 14.0 degrees; 31% of its 8266 ticks below 30 |
| `TOD` | below the horizon for 46% of its 1417 ticks; 0.1 to 89.8 degrees in daylight |

Over the community films the night-term count of [`palette-fade.md` § 5](palette-fade.md#5-corpus-cross-check) applies: 224 of 561 drive `|var 13|` past `0x2000`, a sun below 45 degrees or under the horizon, at some tick; their elevations over time are not tabulated.

_Source: [How high the vault films set the sun](../../work/2026-12/1478_modern-sun-shadows/journal.md#2026-12-02-how-high-the-vault-films-set-the-sun)._

## 2. Measured light at `work:0x8072`

`[Bounded Observation]` for the samples.
These samples read `work:0x8072` once per frame, so they show the light of the last object set up in that frame: the world light after scenery, a rotated copy after a rotated object (§ 1.2).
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

## Ruled out

* **`Rᵀ · L` (the object-frame light) for a rotated actor**, and a `SHADES` or `0xA8BC` step that turns `R · L` back into it for the actor's body: the light handed on and the light `SHADES` dots the body's normals with are both `R · L` (§ 1.3).
  _Source: [the actor light observed live](../../work/2026-11/474_actor-light/journal.md#2026-11-16-the-actor-light-is-r--l-live)._
* **A world light tabulated at `(99, 32766, -17)` for every value of variable 13**, which the renderer drew until 2026-11-20: `BALLOON.FLM`'s `0xF02D` stores `(-12259, 30310, 2147)` (§ 1.2).
  _Source: [the sky drawer, the sun disc and the var-13 light read live on BALLOON](../../work/2026-11/617_zenith-bands-sun-disc/journal.md#2026-11-20-the-sky-drawer-the-sun-disc-and-the-var-13-light-read-live-on-balloon)._

## Open questions

1. The light the `0x1CFB` path hands on when the stored-matrix flag `[si+0x0F] & 1` skips `071D`, since it then leaves `AX`, `BX`, `DX` as it found them.
   Read statically (`[Established]`): that branch (`0x1D02..0x1D12`) copies `work:0x809C` into the draw matrix `0x808A` in place of `V · R`, and `0x12C2..0x12D2` builds `0x809C` with the builder `0824:04E5` with its yaw argument zeroed (`xor si, si`; `SI` is the yaw, as at `0x1D1A`) and the other two from the words pushed at `0x12A5..0x12A6`, so such an object is drawn without its own rotation; that those two are the view's roll and pitch is `[Supported Inference]` from the view build at `0x12A7` they also feed.
   The walk that reaches it (`0x1BE6..0x1C0A`, through `0x1C00`) leaves `AX` 0 or what its walk of the slot's subtree left, and does not write `BX` or `DX`, so the light is what earlier code left in them, not a computed light.
   `[Supported Inference]`: no hero aircraft takes this branch, since their drawn shapes turn with their slot angles; which slots set the flag is not known.
   _Source: [the stored-matrix branch read](../../work/2026-12/1498_vertex-level-offsets/journal.md#2026-12-01-the-stored-matrix-branch-does-not-light-the-hero-aircraft)._
   (Which way a sub-model's `ROT*` turns `L` is answered: `ROTZ` turns it by `Rz(a)ᵀ`, the inverse of the vertices' turn, and `ROTX` and `ROTY` leave it, [`sod-vm-generators.md`](sod-vm-generators.md#model-frame-cube-corners-and-op_vectors).)
