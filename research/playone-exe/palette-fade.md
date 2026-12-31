---
summary: "Film variables 13-15, keyed by `var_set` and interpolated per frame, drive the palette build at `0x0FD2` (night, brightness, saturation), so the end-of-film fade is authored in the film."
sidebar_label: "Brightness & end-of-film fade"
---
# `PLAYONE.EXE`: Film Brightness and the End-of-Film Fade

* **Binary**: `PLAYONE.EXE` (LZEXE 0.91), statically unpacked
* **Method**: The packed file was decompressed with a local LZEXE 0.91 unpacker into a 200,524-byte load image (no MZ header).
  Disassembly is Capstone 16-bit.
  Corpus cross-check: `CTRY.FLM` `var_set` stream against the fade levels measured from the parity captures (`build/parity/captures/ctry/<id>`).
* **Scope**: What drives the palette fade at the end of `CTRY.FLM` (Q-FLM-09 in [`../formats/flm.md`](../formats/flm.md)).
* **Anchor**: `# [MEM-FLM-VARS]`, `# [MEM-PALETTE]`

Offsets below are load-image offsets.
Code is in image segment `0x0000`, which runs at `CS = 0x0824` in the captured session (`DS = 0x1575`, and `DGROUP` is image paragraph `0x0D51`, so the image loads at `0x1575 - 0x0D51 = 0x0824`).
`DS:` offsets are `DGROUP`-relative.
The unpacked image and the unpacker are local evidence and are not committed.

---

## 1. Finding

`[Established]` The fade is authored in the film.
`CTRY.FLM` ramps film variable 14 from 32768 to 0 with `var_set` opcodes between ticks 993 and 1333.
`PLAYONE` interpolates the variable every frame and uses its high byte as palette brightness.
It is not a fixed end-of-film routine.

```mermaid
flowchart LR
    A["FLM var_set 14<br/>(0x8E, value u16)"] --> B["next buffer<br/>DS:0x474A+0xDE+2n"]
    B --> C["per-frame lerp 0x136F<br/>live = prev + (next-prev)*frac"]
    C --> D["live vars<br/>DS:0x474A+0x7E+2n"]
    D --> E["0x0EE6: DX=var13,<br/>CX=var14, AX=var15"]
    E --> F["0x0FD2 palette build<br/>entries 0..239"]
    F --> G["driver set_palette<br/>[DS:0x2252] = 0x7B70"]
    G --> H["VGA DAC 0x3C8/0x3C9"]
```

## 2. Film Variables

The film player keeps its state in a structure at `DS:0x474A`.
Its sibling at `DS:0x4888` holds the film clock at `+0x0E` (`# [MEM-FLM-TICK]`).
Both are initialised by the routine at `0x3723`, which also zeroes the 16 live variables at `+0x7E`.

| Field | Content |
|---|---|
| `+0x20`, `+0x22` | 16-bit masks: which variables a `before` record touched, one per playback direction |
| `+0x24` | Mask of variables interpolated in the current slice |
| `+0x7E + 2n` | Live value of variable `n` (`u16[16]`) |
| `+0x9E + 2n` | `before` value of variable `n` |
| `+0xBE + 2n`, `+0xDE + 2n` | Slice start and end values of variable `n` |

* **`var_set` (`0x80`–`0x8F`), handler `0x3D54`:** stores the operand at `+0xDE + 2n`, or at `+0xBE + 2n` when the direction flag `DS:0x2274` is negative.
* **`before` (`0xA0`–`0xAF`), handler `0x3D2A`:** stores the operand at `+0x9E + 2n` and sets bit `n` in `+0x20` or `+0x22`.
  Opcodes `0xB0`–`0xBF` hit `int3` in this build.
* **Interpolation, `0x136F`:** for every variable whose bit is set in `+0x24`, `live = start + ((end - start) * frac) >> 15`, with `frac` taken from `DS:0x22E0 >> 1`.
  Variables therefore move linearly between `var_set` keys rather than stepping.

### 2.1 Authoring: the FX Options

The game manual (`corpus/siarchive/Docs/Manual/SIManual.txt`, "Incorporating Visual Effects") lists four visual FX on the editor's Destination deck for a marked segment of film: Credit, Color, Fade and Speed.
Color and Fade each take two bars, the value at the start of the segment and the value at the end.
Each option maps onto the film as follows, with the tier per row:

| FX option | What the manual says it sets | Film encoding | Tier |
|---|---|---|---|
| Fade | Brightness, from full to black, start and end of the segment | Var 14: a `var_set 14` key at each end of the segment, interpolated by `0x136F`; 32768 is full, 0 black | `[Supported Inference]` |
| Color | Saturation, from full colour to black and white, start and end | Var 15, same shape; 32768 is full colour | `[Supported Inference]` |
| Credit | Lines of credits text | `0x99` with two C strings, cleared by `0x98` ([`pfont.md` § 3.2](../formats/auxiliary/pfont.md#32-drawing-the-credits)) | `[Established]` |
| Speed | Playback rate of the segment, as a percentage | Not identified | `[Unknown]` |

Because `PLAYONE` zeroes every variable at film start (section 6), a film shows black until its first Fade key.
`INTRO.FLM` keys var 14 to full at tick 760, back to 0 at 1519 and full at 2055, then ramps it from about 32700 at 3472 down to 0 by 3633 (`mise run flm-events`).
Its title cards before 760, between 1519 and 2055, and after 3641 are therefore its credits on black, as the `vault-intro` capture shows.
Whether the black first card is a deliberate choice or the default of a segment the author never faded in is not recorded.

## 3. Palette Build

`0x0EE6` loads the variables from the `0x474A` structure and calls `0x0FD2`:

| Register | Source | Use in `0x0FD2` |
|---|---|---|
| `DX` | var 13 (`+0x98`) | Night term: `|DX| - 0x2000`, clamped to `0..0x4000`; its high byte `N` (`0..64`) darkens the scene entries, moves the sky gradient toward its night colours, and from `N >= 0x20` switches entries 213–214 to their night colours (section 3.1) |
| `CH` | high byte of var 14 (`+0x9A`) | Brightness `BL = ceil(CH / 2)` (round half up: `shr ch, 1; adc ch, 0` at `0x1018`), `0..64` |
| `AH` | high byte of var 15 (`+0x9C`) | Saturation `BH = ceil(AH / 2)` (`shr ah, 1; adc ah, 0` at `0x1013`), `0..64` |

The routine caches the three inputs at `DS:0x227B..0x227D` and returns early when they are unchanged.
Otherwise it rebuilds the working palette `DS:0x2768` from the base palette `DS:0x2468`.
The per-entry transform at `0x10C4` works in 6-bit DAC units:

$$g = \left\lfloor \frac{\lfloor (3R + B) / 4 \rfloor + G}{2} \right\rfloor,\qquad c' = \left\lfloor \frac{\left(g + \lfloor (c - g)\,BH / 64 \rfloor\right) BL}{64} \right\rfloor$$

This applies to each channel `c` of entries 0–239, in two blocks.
The first block (entries 0–214, or 0–208 when `N >= 0x20`) uses the darkened brightness `BL' = ((0x80 - (N + N/2)) * BL * 2) >> 8`; the second (to entry 239) uses `BL`.
Both divisions by 64 are `imul; shl ax, 2; mov al, ah`, so they floor toward negative infinity.
Entries 240–255 are never touched: at screen init `0x498C`'s `0x4998..0x499D` passes the embedded segment `0x1DE7` (image `0x1DE70`: header `00 00 30 00`, then 48 RGB bytes at `0x1DE74`) to `0x7DB2` (`[0x225E]`), which loads entries 240–255 into the working palette `DS:0x2A38..0x2A67` as 6-bit (`shr 2`).
On archive load `0x48BF` loads chunk `0x8042` into base palette `DS:0x2468` and `0x48E0..0x48EF` writes `0x3F` to `DS:0x2A65..0x2A67`, overriding working entry 255 (its embedded bytes end `(207, 191, 181)`).
That is why entries 240–255 do not fade and entry 255 is white.
_Source: [embedded upper palette and modern ramp shade](../../work/2026-12/3810_upper-palette/journal.md#2026-12-30-embedded-upper-palette-and-modern-ramp-shade)._
The new palette reaches the DAC through the driver's `set_palette` vector, unless the screen-faded flag `DS:0x227A` is set.

At full values (`var14 = var15 = 32768`, so `CH = AH = 0x80` and `BL = BH = 64`) and `N = 0` the transform is the identity.

### 3.1 Night Term (Var 13)

Before the transform, `0x0FD2` rewrites parts of the base palette from constants in `DGROUP`, in 6-bit DAC units:

| Source | Content | Written to |
|---|---|---|
| `DS:0x09DE` | Six `(day, night)` byte pairs: zenith `R, G, B` = `(0, 0)`, `(40, 0)`, `(63, 0)`; horizon `R, G, B` = `(52, 26)`, `(52, 0)`, `(52, 26)` | Each channel becomes `day + floor((night - day) * N / 64)`, stored at `DS:0x09EA` |
| `DS:0x09EA` | Zenith and horizon colours for this `N` | Entries 224–238: step `k = 1..15` is `zenith + trunc((horizon - zenith) * k / 15)` (`idiv`) |
| `DS:0x09F0` | Day lights `(40, 38, 38)`, `(29, 26, 26)` | Entries 213–214 when `N < 0x20` |
| `DS:0x09F6` | Night lights `(63, 46, 0)`, `(56, 55, 55)` | Entries 213–214 when `N >= 0x20` |

The sky gradient is therefore never the static `pal.h` table: at `N = 0` entries 224–238 run from `(3, 40, 63)` to `(52, 52, 52)`.
The `CTRY` captures, where var 13 is 45 (so `N = 0`), match this exactly at entries 224, 233 and 238 (`(12, 162, 255)`, `(138, 194, 227)`, `(210, 210, 210)` after the DAC's 6-to-8-bit expansion).
The night path is checked against a capture (section 5.1).

### 3.2 Other Readers of the Live Variables

A search of the unpacked image for operands at `DS:0x47C8 + 2n` and `[ptr + 0x7E + 2n]` finds these readers.
All of it is static analysis, not a capture; offsets are linear into the unpacked load image.

| Var | Reader | What it does | Tier |
|---|---|---|---|
| 11 | `0x0F33` | `DX = var 11`, `AX = 1`, far call `0x1DEA:0x05B1`, which stores `DX` in `cs:[0x49]` when `AX = 1` and in `cs:[0xD7]` otherwise. Segment `0x1DEA` is a resident two-channel PCM mixer inside `PLAYONE.EXE`, not one of the `DRIVER*.BIN` files (those are Miles Design drivers and share no code with it): it has two 1 KB sample buffers filled with the unsigned-8-bit silence value `0x80` (`cs:0x2487`, `cs:0x2887`), PC-speaker and PIT writes (ports `0x61`, `0x42`, `0x43`), DMA and PIC setup (`0x0A`, `0x0B`, `0x0C`, `0x83`, `0x21`) and Sound Blaster-style port reads and writes. Its channel blocks are 0x8E bytes apart (`cs:[bp + n]`, `bp` = 0 or `0x8E`), so `0x49` and `0xD7` are the same field of channel 0 and channel 1. No instruction in the module reads that field back, by direct address or through `bp`. Var 11 is therefore stored in a mixer channel field with no reader found, and no effect on sound or picture is established. | `[Supported Inference]` for the module and the store, `[Bounded Observation]` for the missing reader |
| 13 | `0x0F4C` → `0x196C` | `a = var 13 - 0x4000` and a fixed `b = 0x71C` (about 10 degrees), through the trig `0x8812` (`0824:05D2`), give the world light `L = (cos a cos b, -sin a, -cos a sin b)` in Q15, stored at `DS:0x49EC..0x49F0` and, negated, at `[0x542]:0x8078..0x807C` ([`light.md` § 1.2](light.md#12-who-hands-it-the-light)). `0x908E` draws the sun disc at `-L`, so var 13 is the sun's angle from the zenith, in the same units that drive the night term of section 3.1. | `[Established]` for the formula (static, and matched live on two films) |
| 12 | `0x1D9B` | `0x1D96` stores `var 12` and `-var 12` at `0x15D4:0x8126` and `0x15D4:0x8128`, the angle-bank words `ROT*` operands `0x18` and `0x1A` read ([`angle-bank.md`](angle-bank.md)). | `[Established]` |
| 10 | `0x1DA9` | Compared with its previous frame's value in `DS:0x22BC`; the change, saturated at 255 and shifted left 8, goes to `0x15D4:0x8120` and the previous value's `(var 10 & 0xFF) << 8` to `0x15D4:0x8122`, beside the film clock `<< 12` at `0x811E`: angle-bank operands `0x12`, `0x14` and `0x10` ([`angle-bank.md`](angle-bank.md)). | `[Established]` |
| 0-7 | `0x1200` | No instruction addresses these variables by fixed offset. `0x11FC` reads `[0x4888 + 0x7E + 2 × view_obj]`, the variable of the current view camera, and scales it into the projection and level-of-detail words `0x229C` and `0x22A4` ([`lod.md`](lod.md) section 2.1). The rest of the code that touches them is generic over all 16: the checkpoint copy at `0x39D0`, the film recorder's change loop at `0x42F9`, the interpolation at `0x136F` and the start-of-film reset. | `[Established]` for the read, `[Supported Inference]` that each is a camera's zoom |

**The sun disc** is drawn by `0x908E..0x90FF` (`0824:0E4E`), read instruction by instruction (`mise run re-tool -- disasm 0x908E 0x9100`):

- It loads `-L` from `work:0x8078..0x807C` and calls `0x88FB` with `SI = 0x80C0`, which multiplies it by the view matrix's rows with no translation term: row 0 gives `DX`, row 1 `BP`, row 2 the depth `DI`, each the high word of a Q15 product, so the disc sits at a fixed direction, infinitely far, like the sky bands.
- It culls the disc when `DI + 0x600` is negative or either of `DX`, `BP` lies outside `±(DI + 0x600)`.
  For a unit light that passes a sun at or behind the eye's plane (`DI <= 0`) only at a zoom above 8, almost straight behind, or below about 0.14, in the eye's plane, and the divides by `DI` follow; the renderer culls every such sun instead (a search over zooms 0.05 to 32 with the light's components split evenly across the screen, the case nearest passing).
- Centre: `x = (DX << 8) / DI + work:0x41C8`, `y = (BP << 8) / DI + work:0x41CA`.
  Radius: `((0x600 · work:0x8108) >> 8) / DI`, which is `12 · zoom / cos θ` pixels, `θ` the angle off the view axis: 3/64 of the focal length.
- Colour: it stores `0xEF` (index 239) in `work:0x41E8` and fills a circle through `0xCF39` and the flat-polygon gateway `0:8010`.
  `0xCF39` fills rows `cy - r` to `cy + r - 1`, row `i` from the centre spanning `round(sqrt(r² - i²))` pixels either side of `cx` (its span generator, matched for every radius below 400).
  The disc is one flat index, unshaded.
- It is called from the sky drawer `0x8C45` only (`0x8DC7`, `0x8DFD`, `0x8E7C`, `mise run re-tool -- callers 0x908E`): after the bands, or before the last band's `0xD0` fill, which then covers it ([`palette-and-shading.md`](../formats/concepts/palette-and-shading.md#sky-bands), Sky Bands).

`[Established]` for the arithmetic, read statically.
`[Bounded Observation]` for the live match: on `BALLOON.FLM` (Patch #3, DOSBox-X 2026.10.01) `0x90EF` held centre `(220, 158)`, radius 23 and depth word 8054 at ticks 53 to 167 (lens mantissa `0x8108` = 31127, shift `0x810C` = 1), and the circle those give is the `vault-balloon` capture's 1,746-pixel disc with no pixel different on all 18 frames from tick 12 to 200.
The renderer draws it (`crates/stunt-render/src/sky.rs`, `sky_index` in `mode13h.wgsl`).
_Source: [the sky drawer, the sun disc and the var-13 light read live on BALLOON](../../work/2026-11/617_zenith-bands-sun-disc/journal.md#2026-11-20-the-sky-drawer-the-sun-disc-and-the-var-13-light-read-live-on-balloon)._

The palette and sun readers above run on the snapshot struct at `DS:0x4888`, not on `0x474A` directly.
The caller at `0x4A35` enters the frame routine at `0x0EE9` with `BX = 0x4888`, and `0x39B0` has copied the 16 live variables from `0x47C8` to `0x4906` (`0x4888 + 0x7E`) beforehand.
No static caller of the `0x0EE6` entry (`BX = 0x474A`) was found, so the offsets in the table are the same either way but the live path reads the snapshot.

`0x39D0` and `0x42F9` are bookkeeping: the first snapshots the 16 live variables to `DS:0x4906` with the rest of the film state, the second emits `var_set` bytes (`0x80 + n`, from `0x90 - CL` with `CL` counting 16 to 1) into the film being recorded when a variable changes.

## 4. Driver Vector Table

The 17-entry vector table at `DS:0x10A4` is copied to `DS:0x2240` at `0x47E9`.
Then `[DS:0x2240]` is jumped to.
The palette slots are:

| Slot | Target | Routine |
|---|---|---|
| `DS:0x224E` | `0x7AE1` | Blocking fade-in: ramps `DS:0x14CC` up to `DS:0x2768` over `BX/2` steps, two retraces per step |
| `DS:0x2250` | `0x7B0D` | Blocking fade-out, the same in reverse |
| `DS:0x2252` | `0x7B70` | `set_palette`: index 0, then 384 bytes on each of two retraces (all 256 entries) |
| `DS:0x225E` | `0x7DB2` | Load a palette resource into the working palette: count `[es:2]`, bytes `[es:4..]` shifted 8-bit to 6-bit (`shr 2`); a count of `0x30` lands at `DS:0x2A38` (entries 240–255), otherwise `DS:0x2768`. `0x4998` passes the embedded segment `0x1DE7` (image `0x1DE74`) |

The blocking fades are used only by the screen transitions at `0x4916` and `0x494A` (`BX = 0x20`, about 0.45 s).
They are not the film fade.

## 5. Corpus Cross-Check

`CTRY.FLM` sets variables 0–3 to 8192, var 11 to 300, var 13 to 45, and vars 14 and 15 to 32768 at tick 0.
Var 10 then climbs through the film, and var 11 drifts and drops to 128 at tick 834.
Var 14 is ramped down in 34 `var_set` keys from tick 993 (32700) to tick 1333 (0).

Keys are quoted by the tick at which their slice starts.
A slice's tick duration is the time since the previous slice, so the evaluator (and `PLAYONE`) places a slice's record at its end, and the variables ramp toward each key across the span before it ([`GLOSSARY.md`](../../GLOSSARY.md), *Tick duration*).

`[Established]` With that convention the modelled brightness needs no lag.
`PaletteControls::film_palette` fed by `FilmTimeline::sample(film_tick)` reproduces all 240 live DAC entries, comparing 6-bit levels, in 128 of the 140 `CTRY.FLM` captures; the other 12 differ by one level (`worst = 1`) at some entries.
An earlier version of this note read the keys at their slice starts, which made the ramp look 6–11 ticks late (a "6-tick lag" fitted at `film_tick - 6`); that was the timestamp convention, not a delay in `PLAYONE`.

`[Bounded Observation]` The residual is jitter and rounding, not a lag.
Scanning the sampling offset `s` in `film_tick - s` from -4 to 16 ticks in 0.1 steps, the offsets that reproduce a frame exactly form a window of about 5 to 7 ticks per frame (the brightness byte steps every 512 raw units, about 5 ticks on this ramp).
No single offset fits all frames: frame 997 needs `s >= 2` while frames 1216 and 1238 need `s <= -0.6`, so the capture trap's clock read is off the palette build by at least a couple of ticks either way.
Six frames (clock 1041, 1095, 1172, 1194, 1249, 1260) are not reproduced at any offset and miss by one level throughout, which points at the evaluator's floating-point interpolation differing from `PLAYONE`'s integer `0x136F` by a unit at a rounding boundary (`BL = ceil(CH / 2)`); that is not isolated.

The variables are common across the corpus.
Of 561 films that decode, 407 lower var 14 below 32768 at some point (fade-ins as well as fade-outs), 108 lower var 15, and 224 drive var 13 past `0x2000`.
No film sets var 14 or 15 above 32768.
Three films never set var 14 (`EXIT.FLM` and `EXIT2.FLM` in `MultiFLM/Collage4`, `CPU_CRED.FLM`).

### 5.1 Night Capture (`COL3-2.FLM`)

`[Established]` for the modelled palette at the captured ticks.
`corpus/siarchive/Films/MultiFLM/Collage3/COL3-2.FLM` sets var 13 to 32813 (`N = 64`, full night) at tick 0, to 0 at tick 100, back to 32813 at tick 198 and 713, and to 45 at tick 698.
It was captured with the harness of [`dosbox-x-legacy.md`](dosbox-x-legacy.md), mounting a directory that holds only that film's `.FLM` and `.ALL` beside the demo's engine files, so the dialog's `c`, `Down`, `Enter` keys select it.
The 30 captured frames cover ticks 168–201 (var 14 is 0) and 458–726 (var 14 is 32768).

`PaletteControls::film_palette` fed the variables sampled at the capture's `film_tick` reproduces all 240 live DAC entries of every frame, comparing 6-bit levels, so the night path in section 3.1 is exact: the night sky gradient, the night lights at entries 213–214, the darkened scene entries, and the all-black palette while var 14 is 0.
The ticks quoted for `COL3-2.FLM` are slice starts, as above.

### 5.2 The DAC Lags the Working Palette

The working palette `DS:0x2768` reaches the DAC in two retrace-gated halves, so the DAC shown with the page of emulated frame *f* is the working palette of *f* - 1 in entries 0–127 and of *f* - 2 in entries 128–255 (`[Bounded Observation]`, one `CTRY.FLM` fade under dosbox-automation, [`capture-dosbox-automation.md` § 4.5](capture-dosbox-automation.md#45-torn-pages-and-the-dac-lag)).
Each palette step therefore leaves two frames whose DAC is not their working palette; the capture harness skips them rather than rebuilding the DAC.

## 6. Open Points

* Variables 0–3 have no reader; vars 10 and 12 feed the angle bank ([`angle-bank.md`](angle-bank.md)); var 11 is stored in an audio-mixer channel field that nothing reads (section 3.2).
  Var 10's steady climb in `CTRY.FLM` fits a propeller phase ([`angle-bank.md`](angle-bank.md) § 2).
  `COL3-2.FLM` moves vars 2–7, 10 and 11 at tick 198 (`COL3-2` studio, see [`film-segments.md`](../parity/film-scenes/col3-2-studio.md#1-col3-2flm-the-studio-interior)); that is the only film lead, and no reader ties any of them to the studio.
* `[Supported Inference]` A film that never sets var 14 plays with its scene colours black in `PLAYONE`.
  Every film start (`0x3F24` → `0x3A11` → `0x37AA`) zeroes the 64 words at `+0x7E` of the `0x474A` structure: the live values and the `before`, start and end buffers of all 16 variables.
  `0x3723` zeroes the live values only once, at program start (`0x0E27`).
  With `+0x24` set to `0xFFFF` (`0x37F3`), `0x136F` interpolates every variable from start 0 to end 0, so var 14 stays 0, `CH = 0` and `BL = 0` in the transform of section 3, and entries 0–239 become `(0, 0, 0)`.
  Only the cursor and button-bar entries 240–255 stay lit.
  The three films that never set var 14 (`EXIT.FLM`, `EXIT2.FLM`, `CPU_CRED.FLM`) all set var 15 to 32768, so they look like authoring omissions, but `PLAYONE` plays them black.
  A film that keys var 14 late is black until the key: `INTRO.FLM` sets var 15 at tick 0 and var 14 first at 760, and every scene entry 0–239 of the `vault-intro` capture's palette is `(0, 0, 0)` at ticks 103 to 752, back to full at 763 (`[Bounded Observation]`, 2026-11-01, which bears out the static reading).
  The renderer starts all 16 variables at 0, as `PLAYONE` does (`initial_variables` in [`player/mod.rs`](../../crates/stunt-core/src/flm/player/mod.rs)); until 2026-11-01 it started vars 14 and 15 at 32768 to keep the three films visible, which drew INTRO's first title card over sky.
* The one-level residual in 12 of the 140 `CTRY.FLM` captures (section 5) is unexplained.
  Matching `0x136F`'s integer interpolation (`live = start + ((end - start) * frac) >> 15`) instead of the evaluator's `f32` blend is the candidate; the effect is below one DAC level and has no visible parity cost.
* The renderer applies vars 13–15 through `PaletteControls::film_palette` in `stunt-core` ([`contracts/palette/mod.rs`](../../crates/stunt-core/src/contracts/palette/mod.rs)).
  It clamps brightness and saturation above 32768 to full, which no corpus film reaches.
