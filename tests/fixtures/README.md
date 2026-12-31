# Synthetic Test Fixtures (`tests/fixtures/`)

This directory contains committed, synthetically constructed minimal fixtures used by Rust and Python test suites. Because proprietary game data (`corpus/`) cannot be checked into the repository or downloaded in continuous integration environments, these mock fixtures ensure 100% offline, deterministic CI testing.

---

## Fixture Inventory

### 1. `synthetic_minimal.res` (77 bytes)
A synthetically constructed resource container conforming to `[fmt res]` and the binary offset layout discovered in `RIPRES.C`:
- **Header**: `RS` magic signature (2 bytes: `0x52, 0x53`) followed by `res_index` (`0x01`) and `item_count` (`0x03`); `item_count` equals `ofs_data / 4 - 2`.
- **Offset Table**:
  - `ofs[0] = 20` (`0x14`): Offset to the name table.
  - `ofs[1] = 45` (`0x2D`): Offset to `PLANE.SOD` payload (16 bytes).
  - `ofs[2] = 61` (`0x3D`): Offset to `PROP.SOD` payload (16 bytes).
  - `ofs[3] = 77` (`0x4D`): Offset marking end-of-file.
- **Name Table**: Null-separated ASCII string list (`"TEST\0PLANE.SOD\0PROP.SOD\0\0"`), whose string 0 (`TEST`) is the category title, so `PLANE.SOD` and `PROP.SOD` name payloads 0 and 1 (`research/formats/res.md` § 3.1).
- **Payloads**: Deterministic test bytes verifying container offsets and payload slicing.

### 2. `synthetic_minimal.flm` (17 bytes)
A minimal film stream conforming to `[fmt flm]`:
- **Header**: ASCII `FILM` magic signature (4 bytes).
- **Slice 0** (header at 0x0004): `prev_slice_len` `0x0000`, `tick_duration` `0x01`, opcodes `0x80` (`var_set 0 = 0x9890`), `0x90` (`view_obj 0`), `0x98` (`clear_credits`), `0xFF` (`end_slice`).
- **Slice 1** (header at 0x000D): `prev_slice_len` `0x0009`, `tick_duration` `0x01`, opcode `0xFF` (`end_slice`).

### 3. `oracle_intro_trajectory.json`
Golden oracle trajectory snapshot conforming to `Seam 2: TrajectoryRecord` (`crates/stunt-core/src/contracts/trajectory.rs`):
- Holds evaluated `[I1]` records, not raw DOS axes. `build_synthetic_intro_flm` authors its slots in DOS axes to match: every `INTERP` stores the negated `x` and `y` of the position listed here, and both slots store `rz = 0`: an actor's rotation converts by conjugation with `q_z180`, so a zero rotation evaluates to the identity `rotation_quat` `[0, 0, 0, 1]` recorded below, and the camera's look direction is unaffected because `q_z180` fixes `+Z`.
- Contains a sequence of discrete simulation ticks (ticks 0 and 1). The ticks are 50 Hz cumulative ticks (slice $i$ at the sum of `tick_duration` over slices `0..=i`), not slice ordinals, of the film produced by `build_synthetic_intro_flm(2)` in `crates/stunt-core/tests/it/common/mod.rs` (test-only, not part of the library). Its slices are authored with `tick_duration` 0 and then 1, so slice $t$ lands on tick $t$. `compute_position_rmse` samples `FilmTimeline` at each oracle tick.
- Evaluates `CameraTransform` (`eye`, `target`, `fov_degrees`, `roll_radians`).
- Evaluates `ActorTransform` (`actor_id`, `model_name`, `rotation_quat`, `position_meters`, `state_mask`).
- Evaluates `AudioCue` events (`tick`, `sample_name`, `volume`, `pan`); it predates `sample_id`, `channel` and `looped`, which load as their defaults (0, 0, false).
- Used to test serialization/deserialization and golden trajectory regression comparisons.

### 4. `synthetic_minimal.sod` (76 bytes)
A synthetically constructed minimal `.sod` bytecode model conforming to `[fmt sod]`:
- **Header**: 10 bytes (`OP_ID = 0x000c`, `bounding_size = 100`, `yoff = 0`, `scale = 1` ($0.5\text{ m}$), `collision = 0`).
- **Opcodes**:
  - `OP_VECTORS` (`0x0075`): 5 vertices uploading base triangular wing and inner coplanar decal triangle.
  - `OP_COLOR` (`0x0129`) + `OP_POLYZ` (`0x00f3`): Base facet (palette index 40).
  - `OP_COLOR` (`0x0129`) + `OP_POLYZ` (`0x00f3`): Overlapping coplanar decal facet (palette index 15) testing Invariant `[I5]`.
    The decal lies inside its base, so the decoder puts both in a decal tie (`SodVertex::decal_tie` = 1), which a placed world prop keeps (`world_test.rs`).
  - `OP_RETURN` (`0x0195`): Clean bytecode termination.

### 5. `synthetic_minimal.all` (84 bytes)
A synthetically constructed full-movie archive container conforming to `# [FMT-ALL-CHUNKS]` and `[fmt all]`:
- **Header**: 8 bytes (`num = 1`, `ids = [0x0001]`, `offsets = [0x00000008]`).
- **Payload**: Bundles `synthetic_minimal.sod` (76 bytes) as chunk `0x0001` (`MODEL_0001.SOD`).
- Used to verify end-to-end `.ALL` archive parsing, scene bundle assembly, and headless trajectory evaluation offline without requiring proprietary assets.

### 6. `synthetic_anchors.bin` (84 bytes)
A synthetically constructed 28-byte anchor-point table matching the `ANCHORPT.DAT` record layout consumed by `OP_TAP` (`0x022E`):
- **Record 0**: `x = 100`, `y = 0`, `z = 200`.
- **Record 1**: `x = 300`, `y = -500`, `z = 400`.
- **Record 2**: `x = 500`, `y = -32500` (boundary sentinel), `z = 600`.
- Remaining 22 bytes of each record are zero; the VM maps coordinates through `[-x, -y, z]` and decodes sentinel elevations as zero.

### 7. `synthetic_tap.sod` (38 bytes)
A minimal TAP display list referencing `synthetic_anchors.bin` by byte offset:
- **Header**: 10 bytes (`OP_ID = 0x000c`, `bounding_size = 100`, `yoff = 0`, `scale_index = 1`, `collision = 0`).
- **Opcodes**:
  - `OP_TAP` (`0x022e`): `reg_off = 0`, `count = 3`, anchor offsets `0, 28, 56` (variable-width operand form).
  - `OP_COLOR` (`0x0129`, palette index 40) then `OP_POLYZ` (`0x00f3`, 3 registers) and `OP_RETURN` (`0x0195`).
- Used by `sod_tap_test.rs` to prove variable operand width, anchor resolution, and non-degenerate polygon emission.

### 8. `synthetic_timeline.flm` (148 bytes)
A three-slice film exercising authored `tick_duration` and timeline sampling:
- **Slice 0** at tick 0 (`tick_duration = 0`): `max_obj = 2`, camera slot 0 (`view_obj 0`), actor slot 1 (`shape_id 1`), a `sound` cue `9C 7F 01 C0` (`arg1` `0x7F`: channel 1, no loop, the loudest volume; sample `0xC001`, `SND_C001.VOC`), camera at `(0, 10, 50)` and actor at `(0, 10, 0)`.
- **Slice 1** at tick 2 (`tick_duration = 2`): camera to `(0, 10, 48)`, actor to `(0, 10, 2)`.
- **Slice 2** at tick 12 (`tick_duration = 10`): `view_obj 1` (camera cut), a `sound` cue `9C 7F 02 C0` (`SND_C002.VOC`), camera slot to `(0, 10, 40)`, actor remains at `(0, 10, 2)`.
- **Axes**: the coordinates above are the evaluated `[I1]` positions. The bytes are authored in DOS axes, so each `INTERP` opcode stores the negated `x` and `y` (`y = -10.0` is `0xFFF60000`, `x = 0` is unchanged) and the unchanged `z`. All rotations are zero; a zero DOS rotation evaluates to `q_z180 = [0, 0, 1, 0]`, which the timeline tests do not inspect and which fixes the `+Z` camera look axis.- Used by `crates/stunt-core/tests/it/flm_timeline_test.rs` to verify cumulative timestamps, interpolation, cut suppression, and audio-cue intervals, and by the `stuntreel --game` tests in `crates/stunt-cli/src/scene/tests.rs` as a film whose actor draws shape `0x0001`.

### 8a. `synthetic_view_turn.flm` (43 bytes)
A two-slice film whose view slot turns, for the camera's per-word angle blend (`0x3E6C`, research/formats/concepts/timeline-and-ticks.md § 3.2):
- **Slice 0** at tick 0 (header `00 00 00`): `9B 01` (`max_obj = 1`), `00 11` creates slot 0 with `SIF_EXISTS | SIF_ROTATES` and a static position of twelve zero bytes, `90` makes it the view, and `40 0000 0008 00F8` sets its words `[rz, rx, ry] = [0x0000, 0x0800, 0xF800]` (pitch 11.25 degrees, heading -11.25 degrees); `FF`.
- **Slice 1** at tick 10 (header `1C 00 0A`: back-pointer 28, `tick_duration = 10`): `40 0000 0018 0008` sets `[0x0000, 0x1800, 0x0800]`; `FF`.
- So between the slices the heading crosses `0xFFFF -> 0x0000` the short way and the pitch rises: at tick 5 each word is halfway, `[0x0000, 0x1000, 0x0000]`, a view 22.5 degrees up and straight ahead, which a blend of the two look-at points misses.
- Used by `crates/stunt-core/tests/it/flm_timeline_test.rs`.

### 9. `mode13h_palette.json`
A JSON array of 256 `[r, g, b]` triples: the Stunt Island Mode 13h master palette (`[I3]`) — 240 scene entries plus 16 UI entries, game-derived (see `crates/stunt-core/src/contracts/palette/mod.rs`) — not a synthetic construction. Entries `0..239` are the `SODParse/pal.h` scene palette, entries `240..254` are `PLAYONE.EXE`'s embedded `0x801E` palette resource (`>> 2 << 2`), and entry `255` is its `0x3F` override (`252`). `crates/stunt-core/src/contracts/palette/tests.rs` asserts `MODE_13H_PALETTE` equals it exactly, so the Rust table cannot drift from it.

### 10. `dos_math_goldens.json`
Golden vectors for the DOS math helpers, generated at full float precision from the Python implementations that have since been removed: `bam_to_radians`, `focal_to_fov_y`, `quat_from_euler` (`[yaw, pitch, roll]` -> `[x, y, z, w]`) and `world_matrix` (`position` + `quat` -> 16 column-major floats). The Rust tests in `flm/interpolate/tests.rs` and `tests/it/contracts_trajectory_test.rs` assert agreement within `1e-5`.

### 11. `synthetic_empty.flm` (4 bytes)
A film that is only the `FILM` magic: its header parses, but it holds zero slices. `crates/stunt-cli/src/scene/tests.rs` and `export.rs` tests check that naming it is an error rather than a fall back to the synthetic orbit. The same tests cover a named path that does not exist and a named film with the wrong magic (`synthetic_minimal.sod`), which need no fixture of their own; the no-input case needs no file.

`crates/stunt-gltf/tests/it/export_test.rs` reuses `synthetic_minimal.all`, `synthetic_minimal.sod`, `synthetic_tap.sod` with `synthetic_anchors.bin`, and `synthetic_timeline.flm` to check exported `.glb` structure; it adds no fixtures of its own.

### 12. `synthetic_minimal.set` (282 bytes)
A synthetic scene exercising the three-record layout of `[FMT-SET-HEADER]`:
- **Header**: 84 bytes (`stunt_name` `"SYNTHETIC SET"`, `then_slot_count` `8` at `0x52`, `num_events = 2` at `0x53`).
- **Events**: two 67-byte records — `hits … Any Weapon` with `flag #3 = 0` and `wait 256` / `award $500` / `play` (loop, channel 2, volume 4, tape only) slots, then `500` ticks elapsed (the word at IF `+1`) with one `explode` slot.
- **Prop**: one 64-byte record (`prop_slot_id = 0`, `behavior_flags = 0x09`, `placement_flags = 0x01`, `object_model_id = 0x0102`, `display_flags = 0x40`).
- Used by `tests/test_set_schema.py` to prove the schema consumes the header, the `num_events`-driven events and the trailing prop stride offline, and rejects a byte-truncated file.

### 11a. `synthetic_epilogue_filler.flm` (140 bytes)
Written by stunt-core's `.FLM` encoder (`crates/stunt-core/src/flm/document.rs`) from `filler_film` in `crates/stunt-core/tests/it/flm_codec_test.rs` (`STUNT_BLESS=1` rewrites it):
- **Slice 0** (duration 0): `create` slot 0 as a moving, rotating camera; `create` slot 1 drawn (shape `0x0105`) and moving with a static rotation; `view_obj 0`, `max_obj 2`, `credits_set "EPILOGUE"/"FILLER"`.
- **Slice 1** (duration 10): `interp` of both slots, `sound 0x7F 0xC001`, `var_set 14`, `before 14`.
- **Slice 2** (duration 10): slot 1 re-created static (its `SIF_MOVES` cleared), `credits_clear`, `interp` slot 0.
- **Epilogue**: `0xFF` marker after a back-pointer of 46, then five `0x1A` filler bytes, the shape of the padded `FLMOnly` films (`research/formats/flm.md` § 2.3).
- Used by the Rust round-trip and edit tests and by `tests/test_flm_walk.py`, which walks it.

### 12a. `synthetic_prop_gap.set` (343 bytes)
Written by stunt-core's `.SET` encoder (`crates/stunt-core/src/set.rs`) from `synthetic_minimal.set`, by the edits in `test_encoder_writes_gap_fixture` (`crates/stunt-core/tests/it/set_codec_test.rs`; `STUNT_BLESS=1` rewrites it):
- **Header**: `stunt_name` `"PROP GAP"`, `num_events = 1` (the first event of `synthetic_minimal.set`).
- **Props**: slots 0, 1 and 3, a gap at slot 2; slot 0's trailing word `+0x3E` copies slot 1's flags `0x07 0x01`, and slot 1's stays zero because slot 2 is absent; slot 3 has `display_flags = 0x40`.
- Used by the Rust round-trip tests and by `tests/test_set_schema.py`, which parses it under `set.ksy`.

### 12b. `set_vocab.json`
The output of `stuntreel set vocab --json`, the `.SET` rule vocabulary in `crates/stunt-core/src/set_vocab.rs`; no game data.
`vocab_json_matches_the_pinned_fixture` in `crates/stunt-cli/src/set_cmd.rs` fails when the table and this file differ (regenerate it with that command), so `tests/test_blender_set.py` tests the Blender add-on's rule logic against the Rust table without building it.

### 13. `parity/v1/` (parity conformance corpus)

The shared wire-contract corpus for the two parity artifact adapters: the Rust port in `crates/stunt-parity` and the Python mirror in `python/stunt_reel/parity_artifacts/` (see [ADR 0011](../../docs/adr/0011-parity-artifacts-are-a-versioned-port.md)). It pins the documents, not a run; the geometry is deliberately tiny (4x3 with a 2-row viewport) so the page bytes are hand-checkable.

| File | Pins |
|---|---|
| `meta.json` | The Python capture document (`CaptureSet`): flat `film`/`flm_bytes`, two frames at film ticks 7 and 9, `width` 4 and `height` 3, plus the harness's `palette_source` diagnostics the port ignores on read. |
| `meta_legacy.json` | A pre-port capture: the same document with `schema_version`, `flm_bytes` and `palette_source` removed. It must read as version 1 with both `film_tick` values intact; a frame without one is rejected, so parity can still pair it with a render. |
| `report.json` | The Rust report document (`Report`): `reference_frames 3 = frames 2 + unmatched 1`, `frames 2 = scored_frames 1 + excluded_frames 1`, the I6 gate closed, the adapter `Test GPU` of class `hardware`, and a second frame that omits `index_agreement`, `loss_by_class` and `authored_fade_level` so `serde(default)` and Python's optional handling are exercised. A rewrite serialises those as `null`, so comparisons are typed, never byte-level. |
| `../v4/render/` | The Rust render store (`render.json` at schema version 4, `frames.zst`, `layers.zst`, `palettes.zst`, `shapes.zst`, `preview/`; [ADR 0027](../../docs/adr/0027-renders-store-planes-in-per-second-zstd-chunks.md)): film `SYNTH.FLM` at 17 bytes, 4x3 geometry with `viewport_rows: 2`, ticks 7, 9, 30 (second 0) and 100, 149 (second 2, second 1 empty). Tick 7's index plane is row 0 all sky (180), row 1 `0 40 40 0` (two actor pixels), row 2 `0 0 0 0`; its layers are row 0 none, row 1 `0 16 16 0` (actor layer 16), row 2 `16 16 16 16`, outside the 2-row viewport, so a viewport scan ignores it while the readers return all twelve. Every other tick has tick 7's indices plus `tick - 7` and the same layers. Every tick's shape plane is 5 on each layer-16 pixel and 0 elsewhere; `render.json` lists `shapes.zst` under `planes` with its SHA-256 and two spans. Tick 9 alone has `credits: true`. Ticks 30 and 149 use palette 1 (`(255 - i, i, 0)`, brightness 16384), the rest palette 0 (grey `(i, i, i)`), and each tick's camera eye has `z = 43 + tick`. The render names the adapter `Test GPU` of class `hardware`. |

**Authorship.** Python authors `meta.json` and `meta_legacy.json` by building a `CaptureSet` and calling `write_capture`; Rust authors `report.json` and the `v4/render/` store, which are the port's own documents (the store with `cargo test -p stunt-score write_v4_render_fixture -- --ignored`). The bytes are committed, and a change to a document is made on its authoring side while both adapters are re-run against the result.

**Evolution.** v1 may gain optional fields in place: a reader that uses `serde(default)` or `.get(...)` tolerates them, and the fixtures and both conformance tests are updated without touching `SCHEMA_VERSION`. A required change — a new required field, a rename, or a changed shape — forks the fixture directory and bumps the schema version; the v1 fixtures and tests stay while v1 is accepted. The render document did this three times: `render.json` is at version 4 (`RENDER_SCHEMA_VERSION`; 2 moved its planes into chunks, 3 added each tick's `credits` flag, 4 lists each optional plane file) while captures and reports stay at 1, and an older render is refused rather than read, so its fixture moved from `v2/` to `v3/` and then to `v4/`.

**Schema.** Every `render.json`, `report.json` and `meta*.json` under `tests/fixtures/parity/` is also validated against the JSON Schema generated from the `stunt-parity` types (`crates/stunt-parity/schema/`; [ADR 0048](../../docs/adr/0048-the-python-parity-adapter-is-checked-against-a-generated-schema.md)), so a new fixture there must conform to it.

**Read-only.** The conformance tests read these files and never write them; round-trip tests write to their own temporary directories. `git status` after a test run must show the corpus unchanged.


### 14. `parity/video/` (video capture document)

A synthetic video capture directory, shaped like a film's stored one (`captures-video/<film>/` in the data root, [ADR 0028](../../docs/adr/0028-a-film-has-one-capture-of-each-kind.md)), holding only `meta.json`: the `VideoCapture` document (`kind` `video`) for film `SYNTH.FLM`, a 4x2 raster, a four-row tick log (frames 101 to 104, film ticks 7, 7, 8, 9, so `film_start_frame` is 103) and a palette history of a 256-entry grey-ramp `initial` plus one 32-entry red change at frame 103. It predates `playone_sha256` and omits it, so both loaders must read a capture without the engine hash. There is no `capture.avi` and no game data; the Rust loader (`load_video_capture`) and the Python loader (`load_video_capture`) both read it in their conformance tests.

`parity/video/with-slots/meta.json` is the same capture with the optional fields set: `slot_clock` (5, 5, 6, 7) and `slot_ticks` (0, 1, 2, 1) columns, `bank_word_12` (0, 0, 256, 256) and `previous_var10` (3, 3, 4, 5) columns, the whole-film fields (`video` with a made-up hash and the frame rate `[2190197, 31250]`, `emulator`, `layout` naming Patch #3's bank offsets and its slot offsets inferred, `film_ticks` `[7, 9]`) and the counts and provenance the writer emits (`video_frames`, `rows`, `palette_changes`, `dgroup_segment`, `captured_on`, `checkout`, `sound_samples`).
Both loaders and the schema check read it, and a round-trip test needs it to leave no optional field unset.

`parity/video/with-slots/derived.json` is the `VideoDerived` document of that capture (`kind` `video-derived`, [ADR 0048](../../docs/adr/0048-the-python-parity-adapter-is-checked-against-a-generated-schema.md)): `source` holds the SHA-256 of the `meta.json` beside it and the made-up `video.sha256` the `meta.json` names (there is no `capture.avi` here), `rules` are `adr-0057` and `palette-change-frame`, and the columns are `render_tick` (6, 5, 5, 7) and `palette_step` (false, false, true, false), which the slot columns above give.
Its `reference_check` is made up (5 pages, 1 skipped, offsets `-1` on 2 and `0` on 2, 1 exact, 2 split and 1 band page, no pixel-equal figure from any recording).
The Python adapter's tests check its `source` against the `meta.json` and the schema check reads it; a change to `meta.json` makes it stale, and the adapter test that hashes the pair fails until `derived.json` is regenerated.

`parity/video/synthetic.avi` (22 KB) is a ZMBV recording that the Rust decoder, deleted in #1133, was tested against: 12 frames of 64x48 `bgr0`, one keyframe (16x16 blocks, zlib) followed by delta frames. Frame `n`, pixel `(x, y)` is `[(x*4 + n*3) & 255, (y*5) & 255, ((x + y + n*7)*2) & 255, 0]`, plus an 8x8 block of `[255, 255, 255, 0]` at `(4 + 3n, 4 + 2n)`. It was made by writing those frames raw to `frames.raw` and running `ffmpeg -f rawvideo -pix_fmt bgr0 -s 64x48 -framerate 70 -i frames.raw -c:v zmbv -g 5 synthetic.avi`; the gate never runs ffmpeg. Its decoder test (`zmbv::tests::the_synthetic_fixture_decodes_exactly`) went with the decoder; no test reads this file now. FFmpeg's encoder emitted a single keyframe in spite of `-g 5`, so delta handling is covered by the later frames and by a hand-built raw delta test.

### 15. `parity/bench/` (parity bench, numpy against Rust)

Two film ticks (10 and 20) of 320x200 content, for the numpy copy of the scorer in `python/stunt_reel/bench/`. Rows 0-59 are sky (indices 227-238 cycling by row), rows 60-184 terrain (layer 2) in an 8-pixel checker of indices 40 and 41, a 20x16 actor (index 16, layer 16) sits at x 100, y 120, and rows 185-199 are a bar of index 250. The capture palette gives entry `i` the colour `(i, 255 - i, i // 2)`.

| Path | Holds |
|---|---|
| `capture/` | The reference: `meta.json` (via `write_capture`), `tick_0001.idx`, `tick_0002.idx` and `palettes_0001.json`, `palettes_0002.json`. At tick 20 the actor is 4 columns to the right. |
| `render/` | The test render, a render store (via `write_render_store`): `render.json`, `frames.zst`, `layers.zst`, `palettes.zst` and `preview/`, holding ticks 10 and 20 in one second. Its palette is the capture palette scaled by 0.9 and rounded, so neither tick scores 1.0 and the golden tests the arithmetic, not just identity. |
| `render_before/` | `render/` with the terrain checker phase flipped at tick 20, the "before" side of a regression pair. |

In both render stores tick 20 alone has `credits: true` (`CREDITS_TICK` in `make_fixture.py`); the capture has no cursor there, so the goldens are the same under either mask.
| `golden.json` | `ssim`: `{"10": ..., "20": ...}`, each frame's `ssim` from the Rust scorer. `differential["20"]`: `changed_idx`, `changed_luma`, `changed_by_layer` and `delta` from the numpy `differential` (`python/stunt_reel/bench/metrics.py`) with `render_before` as the before side and `render` as the after side, at tick 20; the Rust verdict test reads it. |

**Authorship.** `make_fixture.py` (run with `mise exec -- uv run python tests/fixtures/parity/bench/make_fixture.py`) writes the three directories. `golden.json` comes from `cargo run -p stunt-cli --release -- parity --reference tests/fixtures/parity/bench/capture --test tests/fixtures/parity/bench/render --output <tmp>`, copying `film_tick` and `ssim` from the report's `per_frame`. `differential["20"]` is not from the Rust scorer: it is the numpy `differential` run on the fixture, and the Rust verdict is checked against it. To regenerate it, run a few lines of Python (`mise exec -- uv run python`) that call `differential(load_capture(bench / "capture")[20], RenderTree(bench / "render_before").load(20), RenderTree(bench / "render").load(20))`, with `load_capture` and `RenderTree` from `stunt_reel.bench.planes`, and store its `changed_idx`, `changed_luma`, `changed_by_layer` and `delta` as `golden["differential"]["20"]`.

**Pinned by.** `bench_fixture_matches_its_golden_ssim` (Rust, within 1e-6) keeps the golden equal to the real scorer; `tests/test_bench_ssim.py::test_numpy_ssim_matches_the_rust_golden` (within 1e-4) keeps numpy equal to the golden; `tests/test_bench_metrics.py::test_differential_matches_its_golden` (within 1e-9) and `parity::tests::verdict_matches_the_numpy_golden` (Rust, within 1e-6 on the fractions and 1e-4 on `delta`) pin `differential["20"]` to the numpy and the Rust verdict. `.gitattributes` marks `*.idx`, `*.layer` and `*.zst` binary, since an index plane with no NUL byte would otherwise be treated as text and have its `0x0D 0x0A` pairs rewritten.

### 16. `synthetic_pfont.bin` (1,152 bytes)
A made-up font in the `PFONT.BIN` layout ([`pfont.bin.ksy`](../../research/formats/auxiliary/pfont.bin.ksy)): 128 width bytes, then 128 glyphs of 8 one-byte rows, bit 7 leftmost. Four codes are defined and every other width is 0:
- `' '` (`0x20`): width 3, no ink.
- `'1'` (`0x31`): width 3, rows 0..6 `0x40` (a stem one column in).
- `'I'` (`0x49`): width 2, rows 0..6 `0x80`.
- `'L'` (`0x4C`): width 4, rows 0..5 `0x80`, row 6 `0xE0`.
- Row 7 is empty in every glyph. None of these glyphs is `PLAYONE`'s.
- Used by `crates/stunt-core/tests/it/font_spec.rs` (parsing, advance, credits layout), the renderer's `credits_paint_index_layer_and_colour_in_mode13h_pixels`, the web player's `credits_draw_ink_over_a_shadow_on_a_transparent_page` and the CLI's font lookup tests.

### 17. `link_*` (`.ALL` linker set)
A made-up film archive and the three source files it is linked from ([`linking.md`](../../research/makeone-exe/linking.md)). Each `.res` is `RS`, `res_index`, item count, then `ofs[0] = 4 * (count + 2)`, the rest of the offset table, and the regions; item `n` is region `n - 1`. No byte is the game's.

| File | Bytes | Holds |
|---|---|---|
| `link_scen.res` | 32 | Index `0x02`, a scenery-style file with no name table: items `0C 00 61 31`, `0C 00 61 32`, `0C 00 61 33`. |
| `link_mus_xma.res` | 24 | Index `0xC0`: items `78 31 78 31`, `78 32 78 32`. |
| `link_mus_ess.res` | 24 | Index `0xC0`, the same index for another sound setting: items `65 31 65 31`, `65 32 65 32`. |
| `link_film.all` | 36 | Chunks `0x0201` (scenery item 1), `0x0203` (scenery item 3) and `0xC002` (`.ESS` item 2): a 24-byte header with the sentinel offset, then the payloads unpadded. |
| `link_film.flm` | 4 | `FILM`, standing in for the film the archive was made for. |
| `link_film.toml` | | The manifest `stuntreel link extract` writes for `link_film.all` with the three files in a tree as `RES/SCEN.RES`, `RES/MUS.XMA` and `RES/MUS.ESS`: `game_root = "game"`, a zero `makeone_sha256`, and the real SHA-256 of each file. |

- `crates/stunt-core/tests/it/link_spec.rs` checks that `extract` picks the `.ESS` file because only it supplies `0xC002`, that `build` inverts it, and the not-linkable and malformed-manifest errors built from these bytes.
- `crates/stunt-cli/src/link/tests.rs` copies them into a temporary tree to run `stuntreel link extract` and `build` end to end.
- `link_spec.rs` also checks `shape_chunks` on `link_scen.res` and the music files, and on files built in code in the same layout (`res_file` in `crates/stunt-core/tests/it/common/mod.rs`, which reproduces `link_scen.res` byte for byte). `scene_test.rs` and the `stuntreel --game` tests in `crates/stunt-cli/src/scene/tests.rs` build their `.RES` files the same way around `synthetic_minimal.sod` and `synthetic_tap.sod`; none adds a fixture file.

### 18. `dbx/mcbs.txt` (DOSBox-X `DOS MCBS` output)
The body of DOSBox-X v2026.10.01's `DOS MCBS` debugger command, read over the debugger link while `PLAYONE.EXE` (unpatched) waited at its film dialog on 2026-11-04 (`core = normal`, `memsize = 16`). It is emulator output listing memory blocks and their owners, not game bytes. `PLAYONE`'s PSP is `0x0814`, so its image loads at paragraph `0x0824`.

- `tests/test_dbx_boot.py` checks that `parse_mcbs` finds that PSP.

### 19. `synthetic_cyclic.scn` (48 bytes)
A made-up `SCENERY.scn` of twelve little-endian 32-bit words whose list contains itself, for the walk's cycle stop. Pointers are byte offsets, so word `n` is pointed to by `2n`. No byte is the game's.

- **Word 1**: `SP_POS` (`0`) with `x = 10`, `y = 20`, `z = 30`, `next = 12` (word 6).
- **Word 6**: `SP_LIST` (`20`) with two children, `20` (word 10) and `12` (word 6 itself), then the `0` terminator at word 9.
- **Word 10**: `SP_LEAF` (`10`) with object `0x0105`, the shape `synthetic_minimal.sod` stands in for.
- Used by `cyclic_scenery_list_stops_promptly_and_reports_it` in `crates/stunt-core/tests/it/world_test.rs`: the leaf is placed once at `(-10, -20, 30)`, then the walk stops with `ScnStopReason::Cycle` at byte 24 (opcode 20) instead of recursing forever.

### 20. `parity/film_identity.json` (film-identity conflicts)
Pairs of made-up film identities, a capture's and a render's, each with a waiver flag and the outcome both languages must give: `agree`, `archive_unchecked`, `archive_waived`, or `refused` with the conflicting fields in order (`name`, `flm_bytes`, `flm_sha256`, `all_sha256`). The hashes are short placeholders, not real digests. Read by `every_shared_fixture_case_has_its_outcome` in `crates/stunt-parity/src/film.rs` and `test_every_shared_film_case_has_its_outcome` in `tests/test_parity_artifacts_render.py`.

### 21. `parity/matched_frames.json` (matched frames)
A made-up nine-frame capture set, the capture files present, the ticks a render holds and the bank span of each not drawn at 0 (`render_spans`), and which captured frames pairing them by render tick and bank span must match: frames missing a palette file, a frame file or a rendered tick are unmatched, a rendered tick equal to an ordinal matches nothing, and frames 7 to 9 match only a tick drawn at their own span (`parity/bank_span.json`'s rule). Read by `the_shared_fixture_matches_the_frames_it_names` in `crates/stunt-score/src/parity/matched.rs`. The Python half of #362 is to read it as well.

### 22. `parity/pairing/` (matched-frame pairing)

`meta.json` is a capture document of four frames to pair with `parity/bench/render/` (ticks 10 and 20), reusing the files of `parity/bench/capture/`: ordinals 1 and 2 match; ordinal 3 is at tick 30, which the render lacks; ordinal 4 names `tick_0004.idx`, which does not exist. `expected.json` lists the matched and unmatched ordinals. Pinned by `tests/test_matched_frames.py`; the Rust pairing step reads the same two files.

### 23. `synthetic_animate.sod` (32 bytes) and `synthetic_sprite.bin` (10 bytes)
A made-up `OP_ANIMATE` shape and the image both of its frames name. No byte is the game's.

- **`synthetic_animate.sod`**: header (`OP_ID`, `bounding_size = 100`, `yoff = 0`, `scale_index = 1`, 0.5 m a unit, `collision = 0`), then `CLRV`, `PUTV` register 0, `OP_ANIMATE` (`0x01F8`) with register offset 0, size 4 (2 m), selector `0x16` (the slot's animate word), a count of 2 and the ids `0x1F01`, `0x1F02`, then `OP_RETURN`.
- **`synthetic_sprite.bin`**: width 2, height 2, a zero word, then the pixels `05 00` / `00 07`, read from byte 6 as `PLAYONE`'s blitter reads them.
- Used by `scene_test.rs`: an actor bound to the shape draws one 2 m sprite of frame `0x1F01` at its position, and none when the archive lacks the frame's chunk.

### 24. `synthetic_walk_tree.bin` (96 bytes)
A made-up scene-tree segment of 16-bit little-endian words, for `scene_tree.walk_slot`. Pointers are byte offsets in the file. No byte is the game's.

- **`0x00`**: `SP_POS` (`0`) adding `(10, 0, 20)`, then `0x0A`.
- **`0x0A`**: `SP_XPLANE` (`6`) with the sortvalue 90, so the plane is at `x = 100`; child `+2` (greater) is `0x40`, child `+4` (lesser) is `0x12`.
- **`0x12`**: `SP_HSLOPE` (`16`) with slope 0 and coord 50, so the line is `z = 50`; child `+2` is the leaf `0x1C` (object `0x0C01`), child `+4` the leaf `0x22` (object `0x0C02`).
- **`0x40`**: `SP_1NODE` (`2`) for object `0x0D00`, next `0x4C`: an `SP_2NODE` (`4`) whose first child is the leaf `0x58` (object `0x0D01`) and whose second is the leaf `0x5C` (object `0x0D02`).
- Used by `tests/test_scene_tree.py` (the `walk_slot` tests: the far side first, the split by extent and by slope, the eye's side for a cut slot, the `SP_1NODE` gate, the depth order at a leaf), `tests/test_scene_walk.py`, and `the_records_order_a_slot_as_the_python_walk_does` in `crates/stunt-core/tests/it/world_test.rs`, which converts it to `SCENERY.scn` words (a leading 0 word, each link 2 higher) and checks `PlacementRecords::slot_order` against the orders the Python tests assert.

### 25. `synthetic_collision.sod` (122 bytes)
A made-up shape with a collision list of every record type and box code, for the seam 3 collision decode. Words are 16-bit little-endian; a list pointer is a shape-segment offset, the file offset plus 2 ([`sod.md`](../../research/formats/sod.md) § 2.3). No byte is the game's.

- **Header**: `OP_ID`, `bounding_size = 100`, `yoff = 0`, `scale_index = 1` (0.5 m a unit), `collision_meta = 0x000E` (file offset 12); then `OP_RETURN` at file offset 10.
- **Top list, file offset 12 (segment `0x0E`)**: a cube (type 0) centred at `(0, -8, 0)` with half-size 16 and nested list `0x48`; a box (type 2) over `x` −20..20, `y` −10..−2, `z` −20..20 coded 8 (its top); a box over `x` −4..4, `y` −8..0, `z` −4..4 coded 3; a plane (type 4) with normal `(32767, 0, 0)`, distance 4 and no nested list; then `0xFFFF`.
- **List at file offset 70 (segment `0x48`)**: a box over −16..16, −16..0, −16..16 coded 0; a box over −8..8, −8..0, −8..8 whose code `0x006A` is the next list; then `0xFFFF`.
- **List at file offset 104 (segment `0x6A`)**: a box over −2..2, −2..0, −2..2 coded 1; then `0xFFFF`.
- Used by `collision_fixture_decodes_every_record_type` in `crates/stunt-core/tests/it/contracts_shape_test.rs`, the world's placement-record test in `crates/stunt-core/tests/it/world_test.rs`, and `tests/test_sod_schema.py`, which parses it with `sod.ksy`.

### 26. `parity/bank_span.json` (render tick and bank span rules)
Made-up slot words of a page tagged 9 and of the emulated frame before it (`slot_clock`, `slot_ticks`, `prev_slot_clock`, `prev_slot_ticks`, `null` when absent), each case with the render tick and bank span both languages must give.
The render tick is `slot_clock + 1` on a stale page (the previous frame's words, the ticks word not above the clock), `slot_clock - slot_ticks + 1` on any other, and the tag without both words or with a ticks word above the clock.
The bank span is 0 without all four words, with a ticks word above the clock, on a stale page or a one-pass page (`slot_clock - slot_ticks == prev_slot_clock`), else 1.
Read by `every_shared_slot_word_case_has_its_render_tick_and_span` in `crates/stunt-parity/tests/it/capture_test.rs` and `test_every_shared_slot_word_case_has_its_render_tick_and_span` in `tests/test_parity_artifacts_capture.py`.

### 27. `synthetic_sphere.sod` (34 bytes)
One `OP_SPHERE`, the stream a tree crown is drawn from. Seventeen little-endian words; no byte is the game's.
- **Header**: 10 bytes (`OP_ID = 0x000c`, `bounding_size = 100`, `yoff = 0`, `scale_index = 0`, one metre a unit, `collision = 0`).
- **Opcodes**:
  - `OP_VECTORS` (`0x0075`): `count = 1` from register offset 12 (register 1), the stream vector `(-2, -3, 4)`, which the decoder turns half a turn about z to `(2, 3, 4)`.
  - `OP_COLOR` (`0x0129`, palette index 45).
  - `OP_SPHERE` (`0x00fc`): register offset 12, `radius = 5`.
  - `OP_RETURN` (`0x0195`).
- Used by `sphere_fixture_decodes_to_one_corner_polygon` in `crates/stunt-core/tests/it/contracts_shape_test.rs` to prove the sphere's Seam 3 form: four `VERTEX_FLAG_SPHERE` corners at `(2, 3, 4) + 5 · (±1, ±1, ±1)`, each `normal` the vector to the centre.

### 28. `synthetic_block.sod` (34 bytes)
One `OP_BLOCK`, the stream a solid stand-in (a block of scenery) is drawn from. The same 34 bytes as `synthetic_sphere.sod` with `OP_BLOCK` in place of `OP_SPHERE`; no byte is the game's.
- **Header**: 10 bytes (`OP_ID = 0x000c`, `bounding_size = 100`, `yoff = 0`, `scale_index = 0`, one metre a unit, `collision = 0`).
- **Opcodes**:
  - `OP_VECTORS` (`0x0075`): `count = 1` from register offset 12 (register 1), the stream vector `(-2, -3, 4)`, which the decoder turns half a turn about z to `(2, 3, 4)`.
  - `OP_COLOR` (`0x0129`, palette index 45).
  - `OP_BLOCK` (`0x02d9`): register offset 12, `size = 5`.
  - `OP_RETURN` (`0x0195`).
- Used by `block_fixture_decodes_to_one_square_corner_polygon` in `crates/stunt-core/tests/it/contracts_shape_test.rs` to prove the block's Seam 3 form: four `VERTEX_FLAG_BLOCK` corners at `(2, 3, 4) + 5 · (±1, ±1, ±1)`, each `normal` the vector to the centre.

### 29. `synthetic_scenery.bin` (384 bytes)
A made-up prop graph in the `SCENERY.BIN` layout ([`scenery.bin.ksy`](../../research/formats/auxiliary/scenery.bin.ksy)): six 64-byte blocks, each record padded with zeros; no byte is the game's.
- **Block 0**: header, `0xFF` then zeros, as `SD.EXE` creates it.
- **Block 1**: the root object, a group: `first_link = 2`, no name, `shape_header_cache = 0xFFFF`.
- **Block 2**: a link, `child = 3`, `next = 4`, offset `(100, 0, -50)`, `owner = 1`.
- **Block 3**: a named object, `flags = 1`, `first_link = 0`, `split_distance = 400`, name `box`.
- **Block 4**: a second link to the same child (an instanced object), `next = 0`, offset `(-20, 8, 30)`, `owner = 1`.
- **Block 5**: a freed block, all zeros.
- Built by `tests/test_scenery_bin_schema.py`'s `_fixture()`, which the test compares with the committed bytes; read by that test through the compiled schema.

### 30. `synthetic_rej_tape.sod` (100 bytes)
A made-up shape whose `REJ` faces sit on an `OP_IPG` cube's registers and on a vertical quad's, so the decoder's register tape records one and leaves the other; no byte is the game's.
- **Header**: 10 bytes (`OP_ID = 0x000c`, `bounding_size = 100`, `yoff = 0`, `scale_index = 0`, one metre a unit, `collision = 0`).
- **Opcodes**:
  - `OP_IPG` (`0x0063`) type 0, a cube: `dx = dy = dz = 4` from register offset 0, registers 0 to 7.
  - `OP_GETV` (`0x0009`) register offset 0, `OP_SHRV` (`0x0048`) by 1, `OP_PUTV` (`0x0012`) register offset 96 (register 8).
  - `OP_IPG` type 8, a vertical quad: `dx = dy = 4` from register offset 108, registers 9 to 12.
  - `OP_REJ` (`0x01b9`): `first = 1`, `count = 2`, faces at register offsets `(96, 12, 24)` and `(108, 120, 132)`.
  - `OP_COLOR` (`0x0129`, palette index 45).
  - `OP_IFVIS` (`0x017a`) flag 1, `size = 12`, over `OP_POLYZ` (`0x00f3`) of register offsets `(0, 12, 24)`.
  - `OP_IFVIS` flag 2, `size = 12`, over `OP_POLYZ` of register offsets `(108, 120, 132)`.
  - `OP_RETURN` (`0x0195`).
- Used by `rej_tape_fixture_records_the_cube_program_and_leaves_the_quad_face_to_its_plane` in `crates/stunt-core/tests/it/contracts_shape_test.rs`: the tape holds the cube's four computed corners, its four negated ones, the `SHRV` program and the first face, and the quad's face keeps the float test.

### 31. `synthetic_sort.sod` (114 bytes)
A made-up shape whose `OP_SORT` flag names an `OP_REJ` face, so a painted decode records the sort's branches and its facing gate; no byte is the game's.
- **Header**: 10 bytes (`OP_ID = 0x000c`, `bounding_size = 100`, `yoff = 0`, `scale_index = 0`, one metre a unit, `collision = 0`).
- **Opcodes**:
  - At 10: `OP_VECTORS` (`0x0075`), count 5, start 0: `(0,0,0) (10,0,0) (0,10,0) (0,0,10) (10,10,10)`.
  - At 46: `OP_REJ` (`0x01b9`): `first = 1`, `count = 1`, a face at register offsets `(12, 0, 24)`.
  - At 58: `OP_SORT` (`0x018c`) `38, 20, 1`: the continuation at 98, the second branch at 82, flag 1.
  - At 66, the inline branch: `OP_COLOR` (`0x0129`) 5, `OP_POLYZ` (`0x00f3`) 3 of register offsets `(0, 12, 24)`, `OP_RETURN` (`0x0195`).
  - At 82, the second branch: `OP_COLOR` 9, `OP_POLYZ` 3 of `(0, 12, 36)`, `OP_RETURN`.
  - At 98, the continuation: `OP_COLOR` 7, `OP_POLYZ` 3 of `(0, 24, 48)`, `OP_RETURN`.
- Used by `sort_fixture_records_its_branches_when_painted` in `crates/stunt-core/tests/it/contracts_shape_test.rs`: the painted decode gives places `[0, 1, 2]` and one sort `0..1..2` gated by the face, and the unpainted decode has no paint.

---

### 32. `film_script_barn_run.toml` (film script)

The example of [`docs/film-script.md`](../../docs/film-script.md), a script of ours: one 8 s scene with two cameras, two actors, a gun, an explosion and a sound.
It draws one warning, the truck leaving its camera's shot.
`crates/stunt-script/tests/it/` edits it for each rule, and `crates/stunt-cli/tests/it/script_test.rs` runs `stuntreel script check` on it.

---

### 33. `synthetic_ground_quad_rej.sod` (48 bytes)
A made-up shape whose `REJ` face sits on an `OP_IPG` ground quad's registers, which the register tape records; no byte is the game's.
- **Header**: 10 bytes (`OP_ID = 0x000c`, `bounding_size = 100`, `yoff = 0`, `scale_index = 6`, `collision = 0`).
- **Opcodes**:
  - `OP_IPG` (`0x0063`) type 2: `dx = dz = 0x2000` from register offset 0, registers 0 to 3.
  - `OP_REJ` (`0x01b9`): `first = 1`, `count = 1`, a face at register offsets `(0, 12, 24)`.
  - `OP_LINECOL` (`0x00b4`, palette index 15).
  - `OP_IFVIS` (`0x017a`) flag 1, `size = 6`, over `OP_DOT` (`0x02d0`) of register offset 0.
  - `OP_RETURN` (`0x0195`).
- Used by `ground_quad_rej_fixture_records_the_quad_and_its_face` in `crates/stunt-core/tests/it/contracts_shape_test.rs`.
