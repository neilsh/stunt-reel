# SPEC: StuntReel (`stunt-reel`) — Stunt Island Film Playback, Reconstruction & glTF Exporter

* **Project Name:** StuntReel; binary CLI `stuntreel`.
* **Status:** Phases 0–2 delivered (Milestone 1 and 2 gates passed); Milestone 3's fidelity backlog open ([GitHub issues][issues]).

[issues]: https://github.com/neilsh/stunt-reel/issues
[notice]: ../NOTICE.md
[adr0054]: adr/0054-depth-is-reversed-and-infinite.md
[adr0066]: adr/0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md
[adr0080]: adr/0080-decals-write-a-pushed-back-depth-before-the-decal-pass.md

---

## 1. Goal & Strategic Objectives

### 1.1 Executive Summary & Core Purpose

**StuntReel** is a GPU-accelerated film player and ahead-of-time (AOT) animation exporter for the standalone films of Disney and The Assembly Line's 1992 *Stunt Island*, at any modern resolution (4K, ultrawide) and unlocked framerates ($\ge 60\text{ FPS}$).

It covers the film player (`PLAYONE.EXE`) and its batch linker (`MAKEONE.EXE`), not the interactive flight simulator (`STUNT.EXE`, § 2.1).
A film is a deterministic, pre-recorded choreography: its stage setups, camera cuts, actor trajectories, articulated subobject states and sound triggers are baked into a `.FLM` stream and its paired `.ALL` scene archive.

Three principles govern the offline, test-driven method:
1. **Asset isolation:** retail executables and assets are only a specification oracle, never committed or distributed with engine code; the credited exceptions and the site's player kit: `[I7]`.
2. **Evidentiary tiering:** each recovered struct, offset and opcode has a machine-checked tier (§ 2.4).
3. **Routing and anchors:** 1-hop routing tables (`docs/ARCHITECTURE.md`) and test-verified anchors (§ 2.4) spare agents context bloat and citation drift.

### 1.2 Phased Delivery Architecture

Delivery is sequential: Phases 0–2 (foundation, the capture harness with the glTF exporter, the native Rust engine), then Milestone 3's fidelity backlog.
Each phase's scope and status: [`phased-delivery.md`](phased-delivery.md).

---

## 2. System Architectural Invariants & Guardrails

### 2.1 Explicit Scope Boundaries & Non-Goals

* **No Game Flight Simulator:** `STUNT.EXE`'s 6-DOF flight integration, lift, drag, stall physics and joystick loops are excluded; films play from keyframe trajectories and timeline events.
  The web player may fly a film's aircraft on our own model, which takes nothing from `STUNT.EXE` ([ADR 0079](adr/0079-the-web-player-can-fly-a-films-plane.md)).
* **No Authoring GUI Systems & Timeline Scrubbing:** the Set Designer, Prop Placement, Sound Stage and Editing Room DOS interfaces are excluded.
  In Milestone 2, GUI chrome and timeline scrubbing are deferred; playback launches by CLI argument with Space (pause/resume), M (sound on/off) and Esc (quit).
  A film may be written as a text script ([ADR 0084](adr/0084-films-can-be-written-as-toml-scripts.md)).
* **No CPU Software Rasterizer:** GPU rasterization and depth buffering replace Mode 13h span filling, Sutherland-Hodgman CPU clipping and painter/BSP sorting; depth is reversed and infinite, in `Depth24Plus` ([ADR 0054][adr0054]) but `Depth32Float` in the Modern look ([ADR 0082](adr/0082-the-modern-look-takes-32-bit-depth.md)).
  Under the film's camera the parity and Modern looks order actors against each other on the CPU, as `PLAYONE`'s scenery walk does, and the GPU paints them in that order ([ADR 0081](adr/0081-actors-are-painted-over-each-other-in-the-scenery-walks-order.md), [ADR 0085](adr/0085-the-modern-look-paints-actors-in-the-games-order.md)).
  Exceptions that follow `PLAYONE`:
  * inside a shape where at least a tenth of the display-list places are spheres, depth follows the display list, not geometry ([ADR 0056](adr/0056-sphere-shapes-are-drawn-in-list-order.md));
  * in the parity look with a perspective camera, and in the Modern look for an actor with a place in the walk's order (a replaced model aside), the CPU orders the triangles of an actor's shape in display-list order, each `OP_SORT`'s branches as its facing flag picks; depth orders the actor against the world, and against other actors under cameras other than the film's ([ADR 0066][adr0066], [ADR 0081](adr/0081-actors-are-painted-over-each-other-in-the-scenery-walks-order.md), [ADR 0085](adr/0085-the-modern-look-paints-actors-in-the-games-order.md));
  * inside a per-frame shape's Gouraud polygon, other than on an actor of our own shape, the fragment stage replays `PLAYONE`'s edge walk instead of interpolating a triangle ([ADR 0062](adr/0062-per-frame-gouraud-polygons-are-filled-by-playones-edge-walk.md));
  * the Mode 13h look's world draw (ground, base and decal lists), and under the film's camera a game actor that reaches behind the eye, are cut by Sutherland-Hodgman on the CPU at the eye plane and `PLAYONE`'s four side planes before their vertices snap; the GPU clips the rest ([ADR 0063](adr/0063-the-ground-is-cut-at-the-eye-plane-before-it-is-snapped.md)).

  Where the orders disagree, and the painter-imitating rules at coplanar ties: [`render-model.md`](../research/parity/drawing/render-model.md).
* **No Analog CRT Post-Processing Shaders (Milestone 2 Deferral):** scanlines, phosphor bloom, barrel curvature and temporal dithering are deferred; reproduction uses the $256 \times 32$ palette LUT and `@interpolate(flat)`.

### 2.2 Mathematical & Spatial Invariants

#### [I1] Metric Right-Handed Coordinates, Attribute-Preserving Vertex Welding & Angle/FOV Normalization

  * glTF 2.0's right-handed metric basis: $+X$ right, $+Y$ up, $+Z$ toward the viewer ($-Z$ forward).
  * Signed 16-bit fixed-point coordinates ($12.4$ and $8.8$) become `f32` meters at ingest ($1.0 = 1.0\text{ m}$).
  * **Attribute-Preserving Vertex Welding:** positions within $\epsilon_{\text{weld}} = 10^{-4}\text{ m}$ snap together, closing fixed-point T-junction cracks; to keep flat-shaded facet edges, `SodModelIr` deduplicates indices on the full attribute tuple, not position alone:
    $$\text{WeldKey} = \left(\text{quantize}(\mathbf{position}, 10^{-4}),\; \text{quantize}(\mathbf{normal}, 10^{-3}),\; \text{palette\_index},\; \text{flags}\right)$$
  * **Binary Angular Measurement (BAM):** a 16-bit angle ($\text{raw\_u16} \in [0, 65535]$) is, in radians, $\theta_{\text{rad}} = \left(\frac{\text{raw\_u16}}{65536.0}\right) \times 2\pi$.
  * **Vertical Field of View ($\text{FOV}_y$) Convention:** `CameraTransform::fov_degrees` is vertical, in degrees.
    The unverified camera-rig mock converts a positive DOS focal length (`focal_dist`) against the aspect-corrected half-height ($H_{\text{half}} = 120.0$):
    $$\text{FOV}_y = 2 \arctan\left(\frac{H_{\text{half}}}{\text{focal\_dist}}\right) \times \frac{180}{\pi}$$
    Films differ: square pixels on the $320 \times 200$ raster and $\text{FOV}_y = 2\arctan(100/256) = 42.67^\circ$ at the default lens (aspect $320/200$), then the 4:3 stretch of `[I6]` ([`framing-and-actors.md`](../research/parity/drawing/framing-and-actors.md) § 2).

#### Real-Mode Physical Address Translation

  * Every MS-DOS `Segment:Offset` pointer read in dosbox-automation's Lua, GDB or disassembly must be normalized to a 20-bit linear address (`0x00000`–`0xFFFFF`): $\text{Address}_{\text{linear}} = (\text{Segment} \ll 4) + \text{Offset}$.

#### [I4] Discrete Simulation Ticks & Cut-Aware Sub-Tick Interpolation

  * `.FLM` choreography advances at the runtime's fixed $50\text{ Hz}$ tick ($20.0\text{ ms}$; `PLAYONE.EXE` PIT divisor `0x5D38`).
    A slice's `tick_duration` is the ticks since the previous slice, so slice $i$'s timestamp is $\sum_{k \le i}\text{tick\_duration}_k$.
  * **Record tick semantics:** `TrajectoryRecord.tick` is always this cumulative 50 Hz authored tick, never a slice ordinal (only an index in the timeline); oracle ticks, `AudioCue.tick` and parity sample points share this clock.
  * **Single sampling interface:** `FilmTimeline` (`flm/timeline.rs` in `stunt-core`) is the only public path from a `.FLM` film to trajectory records, by tick (`sample`) or per slice (`slices()`); `FlmPlayer` and the interpolation helpers are crate-private, and no per-slice-ordinal evaluator is public.
  * **Partial films:** a slice that fails to decode keeps the slices before it and `stop_reason()` says why, like a Partial SOD ([`GLOSSARY.md`](../GLOSSARY.md)); only an invalid header is an error.
  * Presentation runs unlocked ($\ge 60\text{ FPS}$); for sub-tick factor $\alpha \in [0.0, 1.0)$ between consecutive slices at $T_t$ and $T_{t+1} = T_t + 20\text{ ms} \times \text{tick\_duration}_{t+1}$:
    * **Continuous Motion (`cut_from_previous == false` at tick $t+1$):** position is lerped and the unit rotation quaternion slerped:
      $$\mathbf{P}_{\text{render}}(\alpha) = (1.0 - \alpha)\mathbf{P}_t + \alpha\mathbf{P}_{t+1}, \quad \mathbf{q}_{\text{render}}(\alpha) = \text{slerp}(\mathbf{q}_t, \mathbf{q}_{t+1}, \alpha)$$
    * **Camera Cuts (`cut_from_previous == true` at tick $t+1$):** when `.FLM` switches camera rigs (`view_obj`), $\alpha_{\text{eff}} = 0.0$: $\mathbf{P}_t$ and $\mathbf{q}_t$ hold until tick $t+1$, so the camera cuts, not swoops.
      A rig moving far within one slice is not a cut: `PLAYONE.EXE` interpolates a slot's position across a slice whatever the distance (image `0x3E7A..0x3ECA`, [`timeline-and-ticks.md` § 3.2](../research/formats/concepts/timeline-and-ticks.md#32-director-cut-suppression)).

#### [I5] Coplanar Decal Resolution

  * *Decoder:* a polygon coplanar with an earlier polygon of its shape's stream (runway markings, insignias, roundels) is a decal: matched by its front normal (the side `FrontFace::Cw` keeps) against the stream's earlier polygons as decoded, flagged, and left where it lies; `SodModelIr` carries no decal offset ([ADR 0046](adr/0046-coplanar-decals-are-drawn-in-an-ordered-pass.md)).
  * *Between placements:* the decoder rule does not reach faces of two placed shapes that tie in one plane; off the ground plane, only un-baked props are settled, against the one whose placement is out of sight, where there is one: the Modern look pushes that one back where it draws it instanced, and the other looks draw the winner first, within one draw list ([ADR 0082](adr/0082-the-modern-look-takes-32-bit-depth.md)).
  * *Phase 2 (`wgpu` Engine):* decals draw after all base geometry, in stream order, with `GreaterEqual` (nearer is larger), depth bias toward the viewer (`DepthBiasState { constant: 2, slope_scale: 2.0, clamp: 0.0 }`, [ADR 0054][adr0054]; the Modern look's constant is 32, [ADR 0082](adr/0082-the-modern-look-takes-32-bit-depth.md)) and no depth write, so a later coplanar decal covers an earlier one.
    Before it, the decals' depth alone is drawn with the bias turned away from the viewer, so a decal that overhangs its base or has none hides what is drawn later behind it ([ADR 0080][adr0080]); ground shadows, painted actors, lines that bound no face and world decal outlines write none there.
    Outlines follow their fills per fan in a shape and per slice in the world; ungated world decals share one `WORLD_DECAL` node, whose outlines follow all fills of each draw slice.
    World decal outlines are a line list, which wgpu cannot bias, so they compare `GreaterEqual` unbiased and can lose pixels to a base in their plane.
    An actor's ground shadow goes through this pass, flattened 1 mm above the ground, save a giant one under the film's camera, which is drawn at its place in the scenery walk with no depth test ([ADR 0081](adr/0081-actors-are-painted-over-each-other-in-the-scenery-walks-order.md)).
    With a perspective camera, the parity look paints an actor's decals at their list place in its draw, through the same biased pipeline, so the bias settles only ties with other objects ([ADR 0066][adr0066]); the Modern look paints a painted actor's decals at their list place, unbiased (ADR 0085); its other draws and the Diagnostic look keep this pass.
  * *glTF 2.0 export:* core glTF 2.0 has no depth bias or draw order, so `stunt-gltf` moves decal vertices $\epsilon = 0.001\text{ m}$ toward their front normal: $\mathbf{v}' = \mathbf{v} + 0.001\hat{\mathbf{n}}$.
    `cad-export` uses 0.2% of the largest extent.
  * *Flat ground (`wgpu` Engine):* the ocean quad below the ground plane `y = base_y`, the `MAP.BIN` patches flat on it and the prop triangles within 0.1 m of it draw outside the depth-bias pass, first and in walk order (which follows `PLAYONE`'s painter order only in part), each slice replacing what is under it while writing depth ([ADR 0045](adr/0045-flat-ground-is-painted-in-walk-order.md)); that depth never hides an actor painted in walk order ([ADR 0081](adr/0081-actors-are-painted-over-each-other-in-the-scenery-walks-order.md), [ADR 0085](adr/0085-the-modern-look-paints-actors-in-the-games-order.md)).

#### [I6] Visual Parity Acceptance Thresholds & VGA 1:1.2 Aspect Ratio Correction

  * VGA Mode 13h's $320 \times 200$ framebuffer fills a $4:3$ CRT, so pixels stretch vertically by $1.2$: $\text{Aspect}_{\text{physical}} = \frac{320}{200 \times 1.2} = \frac{4}{3}$.
  * Parity gates normalize reference captures to $4:3$ ($320 \times 240$) before SSIM.
  * Off-screen renders on the native `wgpu` engine (sky/horizon fills and static stage terrain included) must reach mean $\text{SSIM} \ge 0.88$ initially and $\ge 0.90$ at sign-off.
    For `stuntreel parity` the thresholds apply to `mean_ssim_scored`, SSIM over scored frames ([`method.md`](../research/parity/measurement/method.md#1-the-loop)).
    glTF export, a convenience format, has no parity gate: the former Phase 1 glTF SSIM tier (G05) retired with the Python exporter `crates/stunt-gltf` replaced.

### 2.3 Software Architecture Guardrails

#### [I2] Flat Arena Allocation (No Recursive Pointers)

  * Scene graphs and `.SOD` subobject hierarchies live in flat vectors (`Vec<SodNode>`) indexed by integer handles (`NodeId(pub u32)`).
  * Reference-counted pointers (`Rc<RefCell<T>>`, `Arc<Mutex<T>>`), dereferenced raw pointers and self-referential lifetimes (`&'a SodNode`) are banned from `stunt-core`; a pointer used only as an identity key is not.

#### [I3] Authentic VGA Mode 13h Palette Indexing & Flat Shading

  * Geometry keeps the 8-bit VGA palette index (`0..=255`) in `SodVertex::palette_index`.
  * In Phase 2, WGSL passes palette and facet lighting indices to the fragment stage with `@interpolate(flat)` and samples an uncompressed $256 \times 32$ RGBA lookup texture: 256 base colors by 32 directional lighting and haze levels.
  * `[I3]` governs the parity path; the viewer-only looks, `stuntreel --look modern` (which lights and fogs the same palette indices) and `--look diagnostic` (which colours, outlines and labels each object and draws a ground grid), use pipelines of their own and are exempt, never scored, stored or measured for agreement, and the render store refuses them.

#### [I7] Asset Isolation & Small Pure-Rust Core Dependencies

  * Retail binaries and data (`corpus/`) are gitignored, never committed or downloaded in CI.
    Documented exceptions: two small game-derived tables `[I3]` rendering needs, the 256-entry master palette and the 18-entry SOD scale table.
    The clean-room open-model island's data files (`data/open/`: feature positions and sizes, actor boxes by shape, the pack model each shape draws as, and each `OP_TAP` hill's anchor indices and colour) are a further exception.
    Illustrative comparison images, and composite videos with at most 10 s of captured footage per clip, that a note cites are the third.
    A short, silent clip of our own render of a demo film, which a blog post cites, is the fourth.
    All are credited and not relicensed ([`NOTICE.md`][notice]).
  * The handbook's free PLAYONE kit (the demo's unmodified `PLAYONE.EXE`, `PFONT.BIN`, `VDATA.BIN` and two stock films) is one pinned zip that each Pages deploy from `main` copies from the private bucket into the site (or deploys without it, warning, when the read secrets are unset); the repository commits only its README and its pin in `manifests/public-assets.toml`, and no test reads it ([ADR 0067](adr/0067-the-handbooks-free-player-kit-is-hosted-in-a-public-bucket.md)).
  * `crates/stunt-core` may depend on small pure-Rust crates that do no I/O and touch no windowing, GPU, audio or emulator code, so its unit and contract tests compile and run fully offline in $< 2\text{ seconds}$; the PR adding a crate justifies it ([ADR 0002](adr/0002-stunt-core-may-take-small-dependencies.md)).
  * `crates/stunt-scene`, the CLI's and web player's shared film loading, sits above `stunt-core` and may take larger pure-Rust crates (a zip reader, the glTF and PNG decoders) but reads no file, environment or clock: assets arrive through its `AssetSource`, and its `clippy.toml` forbids the common file, environment and clock calls.

#### [I8] DOS 8.3 Uppercase Path Normalization

  * MS-DOS paths ignore case and POSIX paths do not, so every `VfsArchive` insertion and lookup, and the corpus extraction tools, uppercase filenames (`to_ascii_uppercase()`).

### 2.4 Evidentiary Tiers & Contract Anchor System

* **Evidentiary Confidence Tiers:** each recovered struct, offset or opcode carries one tag.
  `EVIDENTIARY_TIERS` in [`catalog.py`](../python/stunt_reel/formats_docs/catalog.py) owns the vocabulary; `mise run check` fails if a document uses another tag or this section stops defining one.
  In promotion order:
  * **`[Unknown]`**: Unmapped padding bytes or unencountered opcodes; a parser meeting one must fail loudly, naming the byte offset.
  * **`[Hypothesis]`**: Proposed from reasoning, community notes or an offline mock, not observed in the binary or a corpus file; never cite as fact.
  * **`[Bounded Observation]`**: Observed in a single film or fixture; behavior outside the observed value ranges is unverified.
  * **`[Supported Inference]`**: Confirmed by cross-file byte alignment and passing trajectory/visual parity gates across multiple corpus files.
  * **`[Established]`**: Proven by disassembled code in `PLAYONE.EXE` / `MAKEONE.EXE` or a bit-exact runtime memory trap.
  * **`[Superseded]`**: Not a confidence level: a retired claim or label kept so old references resolve, pointing to its replacement.

* **Immutable Contract Anchors:**
  * Permanent bracketed tokens (`[I1]`–`[I8]`, `# [FMT-*]`, `# [MEM-*]`) are cited from code, tests and documents; [`doc_anchors.py`](../python/stunt_reel/doc_anchors.py) registers each with the one heading defining it.
  * `tests/test_doc_invariants.py` (in `mise run check`) fails if a registered anchor has no heading in its home file or a cited anchor is unregistered.

---

## 3. Format & Behaviour Reference

Binary-analysis findings live in `research/` with their evidence and tier; [`research/MAP.md`](../research/MAP.md) summarizes every note: `PLAYONE.EXE` behaviour in [`playone-exe/`](../research/playone-exe/); `DGROUP` and work-segment offsets and the `# [MEM-*]` anchors in [`memory-map.md`](../research/playone-exe/memory-map.md) and the files it lists; file formats in [`INDEX.md`](../research/formats/INDEX.md) and the `.ksy` schemas; parity in [`parity/`](../research/parity/).

---

## 4. Seam Contracts

Four seams join the system; the types in `crates/stunt-core/src/contracts/` alone define their fields:

* **Seam 1 (`VfsArchive`)**: `.RES` and `.ALL` extraction ([`vfs.rs`](../crates/stunt-core/src/contracts/vfs.rs)); layouts in [`res.md`](../research/formats/res.md) and [`all.md`](../research/formats/all.md).
* **Seam 2 (`TrajectoryRecord`, `FilmCapture`)**: per-tick film state on the cumulative 50 Hz clock, sampled through `FilmTimeline` ([`trajectory.rs`](../crates/stunt-core/src/contracts/trajectory.rs)); see `[I4]`.
* **Seam 3 (`SodModelIr`)**: the Shape IR, one shape's flat-arena node graph, from the single `decode_sod` entry point in strict, lenient or census mode; a decoded shape carries its `DecodeRecord` (an authored one none), and every shape owns its mesh slices and extent ([`shape/mod.rs`](../crates/stunt-core/src/contracts/shape/mod.rs)); see `[I2]`.
* **Seam 4 (`VisualParityGate`)**: capture-vs-render SSIM and the `[I6]` gate, reported by `stuntreel parity` ([`parity/`](../crates/stunt-score/src/parity/)); the seam has no core types ([`contracts/mod.rs`](../crates/stunt-core/src/contracts/mod.rs)).
  The pure [`stunt-parity`](../crates/stunt-parity/) port types its render, capture and report documents, one adapter per language ([ADR 0011](adr/0011-parity-artifacts-are-a-versioned-port.md)).

Each code path's seam, anchor and note: [`ARCHITECTURE.md`](ARCHITECTURE.md); Python: [`architecture-python.md`](architecture-python.md).

---

## 5. Master Verification Matrix

| Gate | Scope | Seam & Invariants | Command | Acceptance | Offline CI? |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`G01`** | Formatting, lints, types & doc anchors | All crates, `python/stunt_reel`, `docs/` | `mise run check` | Exit `0`, no warnings; anchors (§ 2.4), tiers and links validate | No (deny) |
| **`G02`** | Asset-isolated VFS extraction | Seam 1, `[I7]`, `[I8]` | `cargo test -p stunt-core --test it -- vfs_spec:: vfs_fuzz::` | 100% byte match on `synthetic_minimal.res`; uppercase 8.3 lookup | **Yes** |
| **`G03`** | Arena scene graph & attribute welding | Seam 3, `[I1]`, `[I2]`, `[I3]` | `cargo test -p stunt-core --test it -- sod_spec:: sod_fuzz::` | `size_of::<SodVertex>() == 44`; flat `NodeId(u32)` arena; sharp facet normals preserved | **Yes** |
| **`G04`** | Synthetic `.FLM`, cut-aware `[I4]` & oracle trajectory | Seam 2, `[I1]`, `[I4]` | `cargo test -p stunt-core --all-features --test it -- flm_spec:: flm_fuzz::` | $\text{RMSE}_{\text{pos}} \le 0.01\text{ m}$ vs. `oracle_intro_trajectory.json`: `compute_position_rmse` samples `FilmTimeline` of `build_synthetic_intro_flm` (test support) at each oracle tick; $\alpha = 0$ on cuts | **Yes** |
| **`G05`** | glTF export structure on synthetic fixtures | Seam 3, `[I5]` | `cargo test -p stunt-gltf` | Exported `.glb` parses back with matching accessor bounds, decal offset and camera orientation | **Yes** |
| **`G07`** | Captured-vs-rendered parity loop | Seams 2 and 4, `[I3]`, `[I5]`, `[I6]` | `mise run capture-ref`, a headless render, then `stuntreel parity` ([how-to](howto/score-a-render-change.md)) | `report.json` carries `mean_ssim`, `min_ssim`, `mean_iou`, `sky_indices` for every sampled frame, and `i6_gate`, booleans `initial` and `sign_off` per the `[I6]` thresholds; the exit code is unchanged | Local Corpus |
| **`G08`** | Headless interval capture & video export | Seams 2 and 4, `[I4]`, `[I6]`, `[I7]` | `cargo test -p stunt-render` | Headless renders of synthetic fixtures give the exact interval frame count and page size; video export gives a valid container with ffmpeg (with a sound track only when given sound), else an informative error | **Yes** |
