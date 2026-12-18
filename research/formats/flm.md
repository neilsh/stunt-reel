---
summary: "`.FLM` film stream ([FMT-FLM-OPCODES]): FILM magic, 3-byte slice header with the 50 Hz `tick_duration`, the end-of-film epilogue, padded and truncated corpus films, and the opcodes."
sidebar_label: ".FLM choreography & trajectory"
---
# Technical Reference Specification: Stunt Island `.FLM` Choreography & Trajectory Format

## 1. Overview & File Identification

The `.FLM` file format is *Stunt Island*'s native cinematic film recording and flight choreography stream.
It records deterministic, sample-accurate choreography timelines that drive 3D actor positions, orientations, articulated subobjects, camera tracking channels, Director event variables, on-screen credit banners, and synchronized digital audio triggers.

In the retail game, `.FLM` files reside in the `vault\` directory (e.g., `ACT1.FLM`, `INTRO.FLM`, `DESERT.FLM`) and are paired 1:1 with companion `<NAME>.ALL` scene packages selected through the modal film dialog (`0x0787` in `PLAYONE.EXE`).

### Key File Attributes

| Attribute | Specification | Evidentiary Tier | Authoritative Citation |
| :--- | :--- | :---: | :--- |
| **File Extension** | `.FLM` (typically uppercase DOS 8.3, e.g., `INTRO.FLM`, `ACT1.FLM`, `FOKKER.FLM`) | `[Established]` | `research/playone-exe/startup.md` |
| **Magic Signature** | 4-byte ASCII: `b"FILM"` (`0x46, 0x49, 0x4C, 0x4D`) at byte offset `0x0000` | `[Established]` | `sifilm.cpp:72`, `flm_extract.py:76`, `synthetic_minimal.flm` |
| **Extension Variants** | 132 corpus files under `corpus/siarchive/Misc/` use the `.TKE` extension but are byte-identical `FILM` streams: all 132 parse as films (17,585 slices) | `[Established]` | corpus census, `verify-corpus` |
| **Byte Endianness** | Mixed: 16-bit integers and 32-bit fixed-point scalars are Little-Endian; composite time-slice headers feature a 16-bit back-pointer | `[Established]` | `sifilm.cpp:43-58`, cross-corpus verification |
| **Container Pairing** | Paired 1:1 with `<NAME>.ALL` full-scene container in `VAULT\` directory | `[Established]` | `PLAYONE.EXE:0x0787`, `research/playone-exe/navigation.md` |
| **Engine Role** | Deterministic playback stream driving camera channels, 6-DOF actor trajectories, subobject joints, and sound triggers | `[Established]` | `docs/SPEC.md § 1.1`, `crates/stunt-core/src/contracts/trajectory.rs` |
| **Paired Contract** | `Seam 2: TrajectoryRecord` (`crates/stunt-core/src/contracts/trajectory.rs`) | `[Established]` | `# [FMT-FLM-OPCODES]`, `# [MEM-FLM-TICK]`, `docs/ARCHITECTURE.md` |

**Governing invariants:** [`[I1]`](../../docs/SPEC.md#i1-metric-right-handed-coordinates-attribute-preserving-vertex-welding--anglefov-normalization), [`[I4]`](../../docs/SPEC.md#i4-discrete-simulation-ticks--cut-aware-sub-tick-interpolation).
**Contract and code:** [`contracts/trajectory.rs`](../../crates/stunt-core/src/contracts/trajectory.rs), evaluator in [`flm/`](../../crates/stunt-core/src/flm/) (`FilmTimeline` is the single sampling interface, see `[I4]`).
**Fixtures:** `synthetic_minimal.flm` (17 bytes) and the 600-tick `oracle_intro_trajectory.json`, described in [`tests/fixtures/README.md`](../../tests/fixtures/README.md); both fixture slices parse under [`flm_slice.ksy`](flm_slice.ksy) with the masks from [`flm_walk.py`](../../python/stunt_reel/flm_walk.py), which `verify_formats_docs.py` executes on every run.
Memory-side structures: [`MEMORY_MAP.md`](../playone-exe/memory-map.md).

---

## 2. Header & Memory Layout

A `.FLM` file consists of a 4-byte ASCII signature followed by a contiguous sequence of variable-length time slices and a 3-byte end-of-film epilogue:

```
+---------------------------------------------------------------------------------+
|                        .FLM FILE ON-DISK STREAM LAYOUT                          |
+---------------------------------------------------------------------------------+
| Bytes 0x0000 - 0x0003: ASCII Magic Signature "FILM" (0x46, 0x49, 0x4C, 0x4D)     |
+---------------------------------------------------------------------------------+
| TIME SLICE 0 (Initial Scene Setup & Keyframe)                                   |
| - Header (3 bytes): prev_slice_len (u16 = 0x0000), tick_duration (u8 = 0)       |
| - Bytecode Stream: create / var_set / view_obj / credits_set                    |
| - Terminator (1 byte): 0xFF                                                     |
+---------------------------------------------------------------------------------+
| TIME SLICE 1 .. N (Chronological Simulation Ticks)                              |
| - Header (3 bytes): prev_slice_len (u16), tick_duration (u8)                    |
| - Bytecode Stream: interp kinematic updates / event triggers / sound cues       |
| - Terminator (1 byte): 0xFF                                                     |
+---------------------------------------------------------------------------------+
```

A Kaitai schema covers one slice, not the stream: [`flm_slice.ksy`](flm_slice.ksy) parses a single slice given the three slot masks, threading `create`-driven flag changes through a recursive opcode chain.
Slice-to-slice state cannot cross a Kaitai `repeat`, so [`python/stunt_reel/flm_walk.py`](../../python/stunt_reel/flm_walk.py) walks the slice chain and supplies those masks.
Corpus measurements, taken before the walker stopped at the epilogue (§ 2.3 has the films that added): 627,696 slices across 561 of 568 films, 2,278,626 `interp` opcodes that depend on a `create` earlier in the same slice, and 109,185 `create` opcodes that flip a slot's `SIF_MOVES`/`SIF_ROTATES`/`SIF_ANIMATES` bit.

The lossless codec, `FlmDocument` ([`flm/document.rs`](../../crates/stunt-core/src/flm/document.rs)), keeps opcodes, payloads, stored back-pointers and the epilogue's marker and filler, so an unedited film writes back byte for byte; it recomputes a back-pointer when the slice before it no longer has the length read, and refuses to write a payload that no longer matches the slot masks.

### 2.1 The Solved 3-Byte Slice Header (Format Breakthrough)

Historically, community source code (`sifilm.cpp`, `flm_extract.py`) parsed slice headers as `inctime: u8` followed by `declared_len: u16`, observing with confusion that `declared_len` was mysteriously an exact multiple of 256 in ~99% of all slices.

Rigorous byte-level disassembly and cross-corpus mathematical analysis across **15,544 authentic slices** (verified with 100.000% bit-exact fidelity across 50 corpus films) established the true physical layout:

| Byte Offset | Field Name | Type | Description | Evidentiary Tier |
| :---: | :--- | :---: | :--- | :---: |
| `+0x00` | `prev_slice_len_lo` | `u8` | Low 8 bits of previous slice byte length | `[Established]` |
| `+0x01` | `prev_slice_len_hi` | `u8` | High 8 bits of previous slice byte length | `[Established]` |
| `+0x02` | `tick_duration` | `u8` | Ticks elapsed since the previous slice, in 50 Hz ticks ($20.0\text{ ms}$ each); cumulative sum gives this slice's timestamp; $0$ = same tick as previous slice | `[Established]` |

Together:
$$\text{prev\_slice\_len} = \text{prev\_slice\_len\_lo} \mid (\text{prev\_slice\_len\_hi} \ll 8)$$

#### Why the Back-Pointer Exists:
- **Slice 0:** no preceding slice exists, and $\text{prev\_slice\_len}$ is usually $0\text{x}0000$, but not always (`[Bounded Observation]`): 565 of 568 corpus films have `0x0000`, while `ROD.FLM`, `TUTORIAL.FLM` and `UFO.FLM` (all in `Films/FLMOnly/`) have `0x8000` (bytes 4–6 `00 80 00`).
  Whether `0x8000` is a sentinel or authoring residue is `[Unknown]`; a reader must ignore slice 0's back-pointer rather than validate it.
- **Slice $i \ge 1$:** $\text{prev\_slice\_len}$ equals the exact byte distance from the start of slice $i-1$ to the start of slice $i$.
- **VCR Reverse Scrubbing:** This field is the **reverse-scrubbing back-pointer** used by the Stunt Island Editing Room VCR engine to execute frame-by-frame rewinding (`REVERSE STEP`) without requiring random-access disk index tables!
- **Resolution of Historical Anomaly:** Because $98.5\%$ of slices are $< 256$ bytes in length, `prev_slice_len_hi` is $0$.
  When previous tools read Byte 0 (`prev_slice_len_lo`) and then read a 16-bit word at Bytes 1..2 (`prev_slice_len_hi | (tick_duration << 8)`), the word naturally evaluated to `tick_duration * 256`!

### 2.1.1 `tick_duration` Semantics & Corpus Distribution

`tick_duration` is the wall-clock interval elapsed since the previous slice, not a count of keyframes or a per-slice constant.
`PLAYONE.EXE` advances its 50 Hz PIT tick counter (see [`concepts/timeline-and-ticks.md` § 1.1](concepts/timeline-and-ticks.md#11-hardware-timer-principles-in-ms-dos)); while loading a slice, it reads this byte and adds it to the running start tick (`0x3B8D` → `0x3B19`) before the slice pose is applied.
The timestamp of slice $i$ is therefore $\sum_{k \le i}\text{tick\_duration}_k$, and the renderer interpolates from the previous pose to the current one across that interval.
Slice 0 carries duration 0 and establishes the initial pose at tick 0.

Measured over all 561 retail films that walked before the walker's epilogue rule (§ 2.2, #1303) (627,696 slices, 4,843,398 ticks):

| Property | Value |
| :--- | :--- |
| Tick clock | $50\text{ Hz}$ ($20.0\text{ ms}$/tick) |
| Distinct authored durations | $0$–$127$ (all 128 values occur) |
| Zero-duration slices | 142,171 ($22.65\%$); applied at the same tick as the next slice |
| Most common durations | $10$ (194,761), $0$ (142,171), $11$ (64,302), $1$ (35,144), $12$ (34,697) |
| Total corpus duration | $4{,}843{,}398 / 50 = 96{,}868\text{ s} \approx 26.9\text{ h}$ |
| `CTRY.FLM` | 140 slices, 1,342 ticks, $26.84\text{ s}$ |
| `INTRO.FLM` | 538 slices, 3,822 ticks, $76.44\text{ s}$ |

The dominant 10–11 tick modes are 200–220 ms keyframe intervals.
Zero-duration slices carry event bursts (credits, sound cues, camera switches) that must be processed in file order without advancing time.
A consumer that emits one record per slice (rather than expanding by `tick_duration`) compresses `CTRY.FLM` to 140 ticks ($2.8\text{ s}$ at 50 Hz) and loses all sub-tick motion.
`FilmTimeline` avoids this by placing each slice at its cumulative tick; `TrajectoryRecord.tick` is therefore always a cumulative 50 Hz tick, never a slice ordinal.

### 2.2 End-of-Film Epilogue (`[Established]`)

The final slice is followed by a 3-byte epilogue: the last slice's `prev_slice_len` plus an end-of-stream marker.
In 554 of 561 walkable corpus films the marker is `0xFF`; `MAMMOTH.FLM` and `MAMMOTH2.FLM` use `0x00`, and five films append filler after the marker; with the walker's rule (2), 11 `FLMOnly` films walk to a `0xFF` epilogue with filler after it (§ 2.3).
The `prev_slice_len` field equals the preceding slice's length in all 556 epilogue-bearing films.

The epilogue is not a slice: it has no opcode payload and no terminator of its own.
Detection rule:

1. A slice header immediately followed by end-of-file is a header-only trailer and terminates the stream.
2. A header whose `tick_duration` byte is `0xFF` terminates the stream; any trailing bytes are filler.
   No authored slice in the 627,696-slice corpus exceeds `tick_duration = 0x7F`, so the marker is unambiguous.
3. The back-pointer chain should be validated, but a mismatch is a warning rather than a fatal error.

`python/stunt_reel/flm_walk.py` and the Rust player's slice walk (`FlmPlayer::decode_slice` in `crates/stunt-core/src/flm/player/mod.rs`) both implement (1) and (2); the Rust rule was added after it misread `CTRY.FLM`'s epilogue as a 141st slice.
The adversarial suite (`python/scripts/adversarial_formats_challenge.py`) applies both before each call to the community `FilmParser`, which has neither rule and reads the bytes after an epilogue as a slice.

`PLAYONE.EXE`'s film step reads each next duration byte with `lodsb; cbw` (`0x3B03`, `0x3B8D`) and ends the film on a negative one, so in the original any byte from `0x80` to `0xFF` is the marker (`[Established]`, static): both branch to `0x3BCA`, which stores `0xFF` to `DS:0x2280` and sets the film struct's `+0x0E` to the running tick `+0x16` plus the last duration `+0x18`.
`DS:0x2280` is then the film's end flag (`[Supported Inference]`: the step loop tests it at `0x3FA6`; [`memory-map.md`](../playone-exe/memory-map.md#1-dgroup-memory-reference-table)).
The measurements above found no authored duration above `0x7F` and only `0xFF` and `0x00` markers, so the two rules agree on the `0xFF`-marked films; how `PLAYONE` treats the `0x00` marker of `MAMMOTH.FLM` and `MAMMOTH2.FLM` was not read.
_Source: [five films are padded after their epilogue and SR71FLM is truncated](../../work/2026-11/1276_adversarial-unparseable/journal.md#2026-11-29-five-films-are-padded-after-their-epilogue-and-sr71flm-is-truncated)._

The counts above predate the walker's rule (2) (#1303); the films they leave out are in § 2.3.

### 2.3 Padded and Truncated Corpus Films

`[Bounded Observation]`: of the 579 files named `*.FLM` under the corpus, `flm_walk` rejects only `Films/FLMOnly/SR71FLM.FLM`, which is truncated on disk.
Eleven `FLMOnly` films walk to a `0xFF` epilogue whose back-pointer matches the last slice and carry bytes after it; with `SR71FLM` they are exactly the 12 of the 143 `FLMOnly` films whose size is a multiple of 128 bytes.
The six films the adversarial suite once reported as unparseable:

| Film | Size (bytes) | Slices | Epilogue at | After the epilogue |
|---|---|---|---|---|
| `JASON.FLM` | 91,776 | 1,065 | `0x1661C` | 97 bytes, none `0x1A` |
| `MOVIE.FLM` | 15,744 | 59 | `0x3D18` | 101 bytes, all `0x1A` |
| `PITTS.FLM` | 37,632 | 768 | `0x9289` | 116 bytes, none `0x1A` |
| `ROD.FLM` | 12,288 | 62 | `0x2FF2` | 11 bytes, all `0x1A` |
| `TUTORIAL.FLM` | 24,064 | 136 | `0x5DEC` | 17 bytes, all `0x1A` |
| `SR71FLM.FLM` | 79,104 | 1,264 complete | none | none: cut 3 bytes into an 18-byte `interp` payload at `0x134FC` |

`SR71FLM` lacks at least 19 bytes: the rest of that payload, the slice's terminator and an epilogue.
`FLMOnly/SR71.FLM` is a different film, not a complete copy.
That the 128-byte sizes come from a transfer or archiver that pads a file to 128-byte records (XMODEM and CP/M pad with `0x1A`) is `[Hypothesis]`: it does not explain `SR71FLM`'s cut or the non-`0x1A` filler of `JASON`, `PITTS` and `CORSAIR`.
The suite's `EXPECTED_TRUNCATIONS` names `SR71FLM.FLM`, and `verify_schemas_corpus.py` pins its walk failure.
_Source: [five films are padded after their epilogue and SR71FLM is truncated](../../work/2026-11/1276_adversarial-unparseable/journal.md#2026-11-29-five-films-are-padded-after-their-epilogue-and-sr71flm-is-truncated)._

### 2.4 Retained-State Ceiling

`[Bounded Observation]`: over 407 distinct corpus films walked (deduplicated by content across the `corpus-community-films`, `corpus-stuntisl` and `corpus-stisldem` shards), the largest accounted retained total is 15,405,087 bytes, for `siarchive/Films/MultiFLM/PittJet/PITTJET1.FLM`.
It was measured by the corpus-gated `flm_budget_corpus_test` walking each parseable film with an unbounded ceiling and reading `retained_bytes()`.
The next largest are `UNKNOWN.FLM` at 15,398,834 bytes and `ID5.FLM` at 14,229,857 bytes.
`FILM_RETAINED_BYTES_LIMIT` is 128 MiB, the smallest power of two leaving the largest corpus film at least an 8x margin (8.7x at that figure).
_Source: [retained-state calibration output on #2654](https://github.com/neilsh/stunt-reel/issues/2654#issuecomment-7833584007); no journal._

---

## 3. Data Structures & Opcode Table

### 3.1 The Film Timeline State Machine

Each time slice contains a variable sequence of byte-tagged opcodes terminated by `0xFF`.
The upper two bits (`opcode >> 6`) divide opcodes into four major functional classes:

```
 7   6   5   4   3   2   1   0
+---+---+---+---+---+---+---+---+
| Class |   Payload / Slot / Sub-Opcode   |
+---+---+---+---+---+---+---+---+
  00 (0x00..0x3F): Object Lifecycle / Create (Slots 0..63)
  01 (0x40..0x7F): Dynamic Kinematic Interpolation / Update (Slots 0..63)
  10 (0x80..0xBF): Engine Events & Control Commands (0x80..0xBF)
  11 (0xC0..0xFF): Extended / Reserved (0xFF = Slice Terminator)
```

### 3.2 Object Type Flags (`type_flags: u8`)

Encountered in Object Lifecycle opcodes (`0x00..0x3F`):

| Bit Flag | Mask | Name | Description & Engine Behavior |
| :---: | :---: | :--- | :--- |
| **Bit 0** | `0x01` | `SIF_EXISTS` | Slot Allocation: Slot is active in the scene. If cleared, object is destroyed/culled. |
| **Bit 1** | `0x02` | `SIF_DRAW` | 3D Renderable Mesh: Object binds a 3D `.SOD` mesh (`shape_id: u16`). **If cleared, object is an invisible camera rig or spatial locator!** |
| **Bit 2** | `0x04` | `SIF_SHADOW` | Ground Shadow: Object casts a flat-shaded projected ground shadow polygon. |
| **Bit 3** | `0x08` | `SIF_MOVES` | Dynamic Translation: Position changes per-slice; evaluated via `interp` stream. If cleared, position is fixed static keyframe. |
| **Bit 4** | `0x10` | `SIF_ROTATES` | Dynamic Orientation: Rotation changes per-slice; evaluated via `interp` stream. If cleared, rotation is fixed static keyframe. |
| **Bit 5** | `0x20` | `SIF_ANIMATES`| Animation Input: Carries a per-slice `animate: u16` value. `PLAYONE` keeps it at the slot record's `+0x16`, interpolates it between keys as an unsigned value, and an `OP_ANIMATE` with selector `0x16` picks its frame from it ([`sod-animate.md`](../playone-exe/sod-animate.md) § 2). |
| **Bit 6..7** | `0xC0`| *Reserved* | Unassigned bits (must be zero). |

### 3.3 Master Opcode Dispatch Table (`# [FMT-FLM-OPCODES]`)

| Opcode Range | Category | Mnemonic | Payload Data Structure | Engine State Transition | Evidentiary Tier |
| :---: | :---: | :--- | :--- | :--- | :---: |
| `0x00`–`0x3F` | Object | `create` | `type_flags: u8`<br>If `SIF_DRAW`: `shape_id: u16`<br>If `!SIF_MOVES`: `x: i32, y: i32, z: i32` ($16.16$ fixed-point)<br>If `!SIF_ROTATES`: `rz: u16, rx: u16, ry: u16` (BAM angles) | Allocates object slot `c & 0x3F`. If `!SIF_DRAW`, designates an invisible tracking camera rig. | `[Established]` |
| `0x40`–`0x7F` | Object | `interp` | If `SIF_MOVES`: `x: i32, y: i32, z: i32` ($16.16$, 12 bytes)<br>If `SIF_ROTATES`: `rx: u16, ry: u16, rz: u16` (BAM, 6 bytes)<br>If `SIF_ANIMATES`: `animate: u16` (2 bytes) | Updates kinematic channel for slot `c & 0x3F` for the current tick. | `[Established]` |
| `0x80`–`0x8F` | Control | `var_set` | `value: u16` (little-endian) | Writes variable `nextvar[c & 0x0F] = value`. `PLAYONE` interpolates variables linearly between keys every frame. Var 14 is palette brightness and var 15 palette saturation (`32768` = full); var 13 is a night term that darkens the scene and recolours the sky ([`research/playone-exe/palette-fade.md`](../playone-exe/palette-fade.md)). Other variables' meanings are open. | `[Established]` |
| `0x90`–`0x97` | Camera | `view_obj` | None (slot embedded in opcode) | Selects active camera viewpoint: `view_obj = c & 0x0F` ($0..7$). **Triggers instantaneous camera cut** (`cut_from_previous = true` per Invariant `[I4]`). | `[Established]` |
| `0x98` | UI | `credits_clear`| None | Clears active on-screen credit/title overlay text. | `[Established]` |
| `0x99` | UI | `credits_set` | `line1: cstr`, `line2: cstr` (null-terminated bytes, drawn by font code) | Renders two-line credit banner overlay on screen, centred in the view in `PFONT.BIN` ([`pfont.md` § 3.2](auxiliary/pfont.md#32-drawing-the-credits)). | `[Established]` |
| `0x9B` | Object | `max_obj` | `max_obj: u8` | Sets maximum active object slot index to scan for rendering/updates. | `[Established]` |
| `0x9C` | Audio | `sound` | `arg1: u8` (flags), `arg2: u16` (sample chunk id) | Starts a sound (§ 3.6). | `[Established]` |
| `0xA0`–`0xBF` | Control | `before` | `before_value: u16` | Records previous value of `nextvar[c & 0x1F]`. Used during backward scrubbing in film editor. `PLAYONE` accepts only `0xA0`–`0xAF` (`c & 0x0F`); `0xB0`–`0xBF` hit `int3` in its handler. | `[Established]` |
| `0xFF` | Control | `slice_end` | None | Terminates current time slice and advances timeline state. | `[Established]` |

### 3.4 Coordinate, Angle & Rotation-Order Conversion (`[I1]`)

- **Spatial Positions ($16.16$ Fixed-Point):** Original positions are signed 32-bit integers in $16.16$ fixed-point format:
  $$\mathbf{P}_{\text{raw}} = [x_{\text{raw}}, y_{\text{raw}}, z_{\text{raw}}]$$
  Dividing by $65536$ gives meters in **DOS axes** (the raw frame of slots and anchor points, see `GLOSSARY.md`), not yet `[I1]`:
  $$x_{\text{dos}} = \frac{x_{\text{raw}}}{65536.0}, \quad y_{\text{dos}} = \frac{y_{\text{raw}}}{65536.0}, \quad z_{\text{dos}} = \frac{z_{\text{raw}}}{65536.0}$$
  `[Bounded Observation]` DOS axes map to the metric right-handed basis ($+X$ Right, $+Y$ Up, $+Z$ Backward toward viewer, $-Z$ Forward) by a $180^\circ$ rotation about $Z$, applied by the evaluator to every slot, camera included:
  $$(x, y, z)_{\text{I1}} = (-x_{\text{dos}}, -y_{\text{dos}}, z_{\text{dos}}), \qquad \mathbf{q}_{\text{I1}} = \mathbf{q}_{z180} \cdot \mathbf{q}_{\text{dos}}, \quad \mathbf{q}_{z180} = [0, 0, 1, 0]$$
  Evidence: the `CTRY.FLM` tick 1 view slot has raw $y = -14.0$ (a negative altitude), the same flip terrain applies to `ANCHORPT.DAT` anchor points, and research/formats/auxiliary/map.md.
  The orientation half of the rule follows from treating the map as one rigid rotation; no orientation has been checked against `PLAYONE.EXE` output beyond the `CTRY.FLM` look direction.
  `roll_radians` is camera-local and is not remapped.
- **Binary Angular Measurement (BAM):** Rotation angles are unsigned 16-bit integers ($0..65535$):
  $$\theta_{\text{rad}} = \left(\frac{\text{raw\_u16}}{65536.0}\right) \times 2\pi, \quad \theta_{\text{deg}} = \left(\frac{\text{raw\_u16}}{65536.0}\right) \times 360.0$$
- **Rotation Endianness Difference:**
  - In `create` (`0x00..0x3F`), static rotations are streamed in **`rz, rx, ry`** order.
  - In `interp` (`0x40..0x7F`), dynamic rotations are streamed in **`rx, ry, rz`** order.
  - Parsers must respect this field order difference to avoid pitch/roll axis inversion.
- **Unit Quaternions:** Euler rotations $(r_x, r_y, r_z)$ evaluate in yaw-pitch-roll order into normalized unit quaternions $\mathbf{q} = [q_x, q_y, q_z, q_w]$ satisfying:
  $$\left|\|\mathbf{q}\| - 1.0\right| < 10^{-4}$$
  Affine model-to-world transform matrices are emitted column-major without shear tearing.

### 3.5 Camera Channel Architecture & Director Cuts (`[I4]`)

- **Camera Slot Allocation:** Slots 0 through 7 ($8$ slots) are reserved for recording-capable camera rigs and tracked vehicles.
- **Invisible Camera Rigs:** Pure camera rigs are characterized by `type_flags` having `SIF_EXISTS`, `SIF_MOVES`, `SIF_ROTATES`, but **`SIF_DRAW == 0`**.
  These slots represent virtual cameras (Pan, Tilt, Crane, Tracking, Dolly) placed in the world.
- **No camera mode in the film** (2026-11-01, `[Supported Inference]`).
  The Editing Room's camera behaviours (Face, Free, Seek, Spot, Follow, Attach N; *handbook* camera chapter) have no opcode or field: `view_obj` carries no payload and no other opcode names a mode or a target slot (FreeFlight `sifilm.cpp` likewise).
  The recorded rotation already holds the result: in `INTRO.FLM` and `CTRY.FLM` every view slot is an undrawn rig (flags `0x11` or `0x19`), and the tracking shots point within 0.2–0.4° (mean over the shot) of another slot.
  A player therefore reads the camera's aim from its `interp` rotation and needs no mode logic; whether `PLAYONE.EXE` recomputes a tracking aim at playback is not observed, and the 1.4° `CTRY.FLM` look-direction match (Q-FLM-08) argues against it.
- **Instantaneous Director Cuts:** When `view_obj` switches (a view slot moving far within one slice is interpolated, not cut: [`timeline-and-ticks.md` § 3.2](concepts/timeline-and-ticks.md#32-director-cut-suppression)):
  $$\text{cut\_from\_previous} = \text{true}$$
  Sub-tick interpolation is suppressed ($\alpha_{\text{eff}} = 0.0$), holding position and rotation at tick $t$ until tick $t+1$ arrives, preventing unnatural camera swooping across the terrain.

### 3.6 Audio Cue Event Dispatch

`0x9C` emits an `AudioCue` at its tick, read as `PLAYONE.EXE` does (`0x3DAC`, `0x4E99`, `0x1DEA:0x06B0`):
- `sample_id` is `arg2`, the chunk ([`sound-chunk.md`](audio/sound-chunk.md); a song when under `0xC0` or `0xC1`, [`music-tracks.md`](audio/music-tracks.md)); `sample_name` is a label.
- `arg1` bit `0x80` loops the sample; `0x10` picks mixer channel 0 or 1, a cue replacing what its channel plays; `0x0C` a gain, 0.22, 0.36, 0.6 or 1.0; the mixer reads no other bit.
- `pan` is 0 (a mono mixer).
- A cue starts only at normal speed (`0x0F06`); the rest of what the player does with it is [`sound.md`](../playone-exe/sound.md).

`[Established]`, read statically.
_Source: [the 0x9C handler](../../work/2026-12/2247_web-player-sound/journal.md#2026-12-11-the-0x9c-handler-the-cues-start-and-the-mixer)._

---

## 4. Open Questions & Analysis Backlog

The following backlog documents open questions and investigations regarding `.FLM` choreography streams:

| ID | Topic / Investigation Area | Current Evidence & Finding | Evidentiary Tier | Recommended Handling in Engine |
| :--- | :--- | :--- | :---: | :--- |
| **Q-FLM-01** | Opcode Class `0xF0` | Resolved for the corpus: `CORSAIR.FLM`'s `0xF0` (`0x42DF`), like `JASON.FLM`'s `0xCC` and `PITTS.FLM`'s `0xFD`, lies in filler after the film's `0xFF` epilogue (§ 2.3), which `flm_walk` and `FlmPlayer` do not read, and no corpus film uses one inside a slice (`flm_walk`, which rejects any class-3 tag but `0xFF`, rejects only the truncated `SR71FLM.FLM`, § 2.3); `PLAYONE.EXE`'s class-3 dispatch is not read. | `[Bounded Observation]` | Stop at the epilogue (§ 2.2); `flm_walk` defines no class-3 opcode other than `0xFF`. |
| **Q-FLM-02** | `arg1` bits | Resolved: `0x80` loop, `0x10` channel, `0x0C` volume, no pan (§ 3.6). | `[Established]` | Applied. |
| **Q-FLM-03** | `before` Opcode Delta Table | Confirmed across 7,933 occurrences (27-film sample) to mirror prior variable states for reverse playback in the Editing Room: 7,931 (99.97%) are immediately followed by a `var_set` of the same index, and 98.46% carry the slot's previously known value. | `[Established]` | Ignored during forward playback; essential for backward scrubbing. |
| **Q-FLM-04** | Interpolation on Non-Existent Slots | `CORSAIR.FLM`'s case (slot 56, `0x78` at `0x42DE`) is filler after its epilogue (§ 2.3), as are the uncreated slots `FilmParser` reports in `JASON.FLM` and `PITTS.FLM`; the rest of the corpus was not checked for a case inside a film. | `[Bounded Observation]` | Engine ignores update or creates stub slot without throwing fatal error. |
| **Q-FLM-05** | Slerp Antipodal Quaternions | When $\mathbf{q}_t \cdot \mathbf{q}_{t+1} < 0.0$, slerp traverses the long path on $S^3$. | `[Established]` | Negate target quaternion prior to spherical interpolation. |
| **Q-FLM-06** | Real-Mode Dynamic Buffer Allocation for Variable Slice Rates | In low-memory real-mode conditions, `PLAYONE.EXE` may have dynamically throttled slice ingestion buffers when `tick_duration` dropped to 1 tick. | `[Hypothesis]` | Modern stream parser processes variable slice durations with zero buffer reallocation. |
| **Q-FLM-07** | Kaitai encodability | `interp` widths depend on slot flags mutated by `create`, with 2,278,626 intra-slice dependencies and 109,185 slot flag changes across the 561 films that walked before #1303; the state cannot cross a Kaitai `repeat`. | `[Established]` | [`flm_slice.ksy`](flm_slice.ksy) plus `stunt_reel.flm_walk` masks; `SR71FLM.FLM`, truncated on disk (§ 2.3), is the one film pinned as a corpus anomaly. |
| **Q-FLM-08** | Raw rotation handedness | Resolved: `PLAYONE.EXE`'s actor and camera matrix builder `0824:04E5` composes the slot words as $R_y(-w_2) R_x(w_1) R_z(w_0)$ on column vectors, and `quat_from_euler(w2, -w1, w0)` is that same rotation (up to its 12-bit angle lookup and Q15 rounding), so the pitch negation compensates `quat_from_euler`'s sign and is not a handedness difference ([`coordinates-and-units.md` § 3.4](concepts/coordinates-and-units.md#34-rotation-conventions--unit-quaternions-seam-2)). | `[Established]` | Keep the pitch negation and the `q_z180` map; `test_dos_rotation_matches_playone_actor_matrix_builder` pins the builder. |
| **Q-FLM-09** | End-of-film palette fade | Resolved: the fade is authored. `CTRY.FLM` ramps film variable 14 (palette brightness) from 32768 to 0 with `var_set` keys between ticks 993 and 1333, and `PLAYONE.EXE` interpolates it per frame into the palette for entries 0–239; cursor and button-bar entries 240–255 are never rebuilt. Predicted brightness matches the measured fade level to 0.006 mean absolute error. See [`research/playone-exe/palette-fade.md`](../playone-exe/palette-fade.md). | `[Established]` | Applied: `TrajectoryRecord.palette` carries vars 13–15 and the renderer rebuilds its palette from them each frame (`PaletteControls::film_palette`). |
| **Q-FLM-10** | Film opcodes versus Editing Room handbook | "Prop slots 1 through 8 are slots that record film" and "8 possible camera shots: one from the stunt aircraft (prop slot 1), one from the spotter plane (prop slot 2), and six from other positions ... (prop slots 3 through 8)" (*handbook* pp.62, 78), which matches `view_obj` `0x90`–`0x97` = `c & 0x0F` (0–7) from bytes alone and names what slots 1 and 2 are, which the bytes cannot. | `[Supported Inference]` | `view_obj` selects the active recording slot. The "16 flags, 16 slots" reading does not follow: the handbook's flags are -128 to 127, a signed byte, while film variables are 16-bit, so mapping flags onto `nextvar[0..15]` stays `[Hypothesis]`. |
| **Q-FLM-11** | A film truncated mid-slice | How `PLAYONE.EXE` plays `SR71FLM.FLM`, whose last slice is cut (§ 2.3), is not observed: its loader `0x3834` checks the magic and keeps the file size plus 2 at the film struct's `+0x0A:+0x0C`, which sizes the film buffer (`0x384E` → `0x19B6` under 64 KiB, else `0x1000` paragraphs; the reload `0x38B6` likewise) and which `0x3A6C` tests to end a 7-byte film (the magic and one header) at once; it does not compare the stream with the file size, and what its step reads past the end is unread. | `[Unknown]` | `flm_walk` rejects the film; `FlmPlayer` stops at the cut slice and keeps the error as `last_error`; the adversarial suite counts it as its one expected truncation. |

---

## 5. Attribution & Provenance

Documentation of the `.FLM` format represents the culmination of deep community analysis:

### 5.1 Community Researchers & Tool Authors

- **Doug Armknecht**: Primary researcher of the `.FLM` binary stream.
  Authored `flm_extract.py`, `flm_compare.py`, `flm_corpus_analyze.py`, and `flm_trace_flags.py` in `corpus/siarchive/Developer/SI_FLM_Format/`.
  Decoded the 3-byte slice header and solved the reverse-scrubbing back-pointer across all 15,544 corpus slices.
- **FreeFlight Development Team**: Authors of `sifilm.h` and `sifilm.cpp` in `corpus/siarchive/Developer/FreeFlight/src/`, establishing initial opcode classifications (`create`, `interp`, `view_obj`, `sound`).
- **Dave Palmowski & Dean Newbury**: Authors of technical documentation on the Stunt Island Editing Room timeline mechanics, subobject animations, and actor slot constraints in `corpus/siarchive/SITools/Docs/`.
- **Adrian Stephens**: Original Assembly Line Developer; architected the choreography engine, fixed-point kinematics, and BAM angle system.
- **Chris Phillips**: Decoded `.SOD` subobject bindings driven by `.FLM` joint angles.
- **Neil Halelamien**: Author of `.SET` scenery format research (2004); documented world object coordinates, prop placements, and scene initialization referenced by `.FLM` choreography streams in `Developer/Notes_SETFile/Stunt_Island_SET_fileformat_notes.txt`.
- **Ángel Eduardo**: Documented actor slot allocation in Stunt Island Set Designer.

### 5.2 Primary Reference Paths in `corpus/siarchive/`

- `Developer/SI_FLM_Format/FLM_NOTES.md` (Doug Armknecht's format specification)
- `Developer/SI_FLM_Format/CORPUS_FINDINGS.md` (Statistical analysis across 50 corpus films)
- `Developer/SI_FLM_Format/Source/flm_extract.py` (Python extraction script)
- `Developer/FreeFlight/src/sifilm.cpp` (C++ choreography player)
- `Developer/FreeFlight/src/sifilm.h` (C++ opcode and struct definitions)

---

## Ruled out

- **`arg1 & 0x7F` as volume, and a pan bit (Q-FLM-02).**
  _Source: [the 0x9C handler](../../work/2026-12/2247_web-player-sound/journal.md#2026-12-11-the-0x9c-handler-the-cues-start-and-the-mixer)._
- **`JASON`, `MOVIE`, `PITTS`, `ROD` and `TUTORIAL` truncated on disk.**
  Each ends in a `0xFF` epilogue with filler after it; of the six films the adversarial suite once reported, only `SR71FLM` is cut (§ 2.3).
  _Source: [five films are padded after their epilogue and SR71FLM is truncated](../../work/2026-11/1276_adversarial-unparseable/journal.md#2026-11-29-five-films-are-padded-after-their-epilogue-and-sr71flm-is-truncated)._
- **That these films carry class-3 opcodes `0xF0`, `0xCC` and `0xFD`, and that `CORSAIR.FLM` interpolates slot 56 before creating it.**
  Each byte lies in filler after its film's epilogue (Q-FLM-01, Q-FLM-04); whether `PLAYONE.EXE` defines a class-3 opcode is not read.
  _Source: [five films are padded after their epilogue and SR71FLM is truncated](../../work/2026-11/1276_adversarial-unparseable/journal.md#2026-11-29-five-films-are-padded-after-their-epilogue-and-sr71flm-is-truncated)._

## Open questions

The backlog is § 4; Q-FLM-11 asks how `PLAYONE.EXE` plays the truncated `SR71FLM.FLM`.
