# System Architecture & 1-Hop Routing Table

Code path to the documents that govern it.
Every cell links to its single home: anchors resolve through the registry in [`python/stunt_reel/doc_anchors.py`](../python/stunt_reel/doc_anchors.py), byte layouts live in the `.ksy` schemas next to each format document, and the format catalog starts at [`research/formats/INDEX.md`](../research/formats/INDEX.md).
Nothing else is defined here, so a stale row is a broken link or a missing path and fails `mise run check`.
This table routes the Rust crates and research directories, with the Python files that pair with them; the rest of the Python package and scripts route from [`architecture-python.md`](architecture-python.md).
Each seam's contract type is named in the table's first five rows.

## 1. 1-Hop Module Routing Table

| Subsystem / Code Path | Seam Contract | Governing Anchors | Specification / Research Notes |
|---|---|---|---|
| [`crates/stunt-core/src/contracts/vfs.rs`](../crates/stunt-core/src/contracts/vfs.rs) | Seam 1 (`VfsArchive`) | [`[FMT-RES-HEADER]`][FMT-RES-HEADER], [`[FMT-ALL-CHUNKS]`][FMT-ALL-CHUNKS], [`[I7]`][I7], [`[I8]`][I8] | [`res.md`][], [`all.md`][], [`startup.md`](../research/playone-exe/startup.md) |
| [`crates/stunt-core/src/contracts/trajectory.rs`](../crates/stunt-core/src/contracts/trajectory.rs) | Seam 2 (`TrajectoryRecord`) | [`[I1]`][I1], [`[I4]`][I4] | [`flm.md`][], [`timeline-and-ticks.md`][] |
| [`crates/stunt-core/src/contracts/shape/mod.rs`](../crates/stunt-core/src/contracts/shape/mod.rs) | Seam 3 (`SodModelIr`) | [`[I2]`][I2] | [`sod.md`][], [`sod-vm.md`][], [`sod-vm-generators.md`][], [`sod-vm-screen-shapes.md`][], [`sod-vm-perfdisk.md`][], [`sod-vm-lines.md`][], [ADR 0066][] |
| [`crates/stunt-parity`](../crates/stunt-parity/) (typed render, capture, video and report documents; their JSON Schemas in [`schema/`](../crates/stunt-parity/schema/)) | Seam 4 (`VisualParityGate`) | [`[I6]`][I6] | [`method.md`](../research/parity/measurement/method.md#1-the-loop), [ADR 0011](adr/0011-parity-artifacts-are-a-versioned-port.md), [ADR 0057](adr/0057-a-captured-page-is-paired-by-the-slot-pass-before-the-one-that-drew-it.md), [ADR 0048](adr/0048-the-python-parity-adapter-is-checked-against-a-generated-schema.md) |
| [`crates/stunt-core/src/contracts/palette/mod.rs`](../crates/stunt-core/src/contracts/palette/mod.rs) | Seam 4 (`VisualParityGate`) | [`[I3]`][I3] | [`palette-and-shading.md`][] |
| [`crates/stunt-core/src/vfs/`](../crates/stunt-core/src/vfs/) | Seam 1 | [`[FMT-RES-HEADER]`][FMT-RES-HEADER], [`[FMT-ALL-CHUNKS]`][FMT-ALL-CHUNKS], [`[I8]`][I8] | [`res.md`][], [`all.md`][] |
| [`crates/stunt-core/src/link.rs`](../crates/stunt-core/src/link.rs), [`crates/stunt-cli/src/link/mod.rs`](../crates/stunt-cli/src/link/mod.rs) and [`python/stunt_reel/link.py`](../python/stunt_reel/link.py) (a film's `.ALL` as a committed manifest; every stock shape for `--game`) | Seam 1 | [`[FMT-ALL-CHUNKS]`][FMT-ALL-CHUNKS], [`[I7]`][I7], [`[I8]`][I8] | [ADR 0032](adr/0032-a-films-archive-is-committed-as-a-manifest.md), [`linking.md`](../research/makeone-exe/linking.md), [`superset.md`](../research/makeone-exe/superset.md) |
| [`crates/stunt-core/src/sod/`](../crates/stunt-core/src/sod/) | Seam 3 | [`[FMT-SOD-OPCODES]`](../research/formats/sod-opcodes.md#1-the-authoritative-107-opcode-reference-table--fmt-sod-opcodes), [`[FMT-SOD-IFVIS]`](../research/formats/sod-opcodes.md#25-bsp-sorting--two-sided-visibility-logic--fmt-sod-ifvis), [`[FMT-SOD-TAP]`](../research/formats/sod-opcodes.md#23-terrain-anchor-load-op_tap-0x022e--fmt-sod-tap), [`[FMT-SOD-ANIMATE]`][FMT-SOD-ANIMATE], [`[MEM-SOD-VM]`][MEM-SOD-VM], [`[MEM-SOD-ANCHOR-TABLE]`][MEM-SOD-ANCHOR-TABLE] | [`sod.md`][], [`sod-vm.md`][] and [the SOD VM notes it lists](../research/playone-exe/sod-vm.md#the-sod-vm-notes), [`sod-animate.md`][], [`light.md`](../research/playone-exe/light.md), [`sod-opcode-coverage.md`](../research/formats/sod-opcode-coverage.md) (unimplemented-opcode queue), [ADR 0066][] |
| [`crates/stunt-core/src/sod/gouraud.rs`](../crates/stunt-core/src/sod/gouraud.rs) (`PLAYONE`'s Gouraud edge walk in integers) and [`crates/stunt-render/src/gouraud.rs`](../crates/stunt-render/src/gouraud.rs) (its per-frame polygons; the walk in `mode13h.wgsl`) | Seam 3, Seam 4 | [`[I3]`][I3] | [`terrain-shade.md`](../research/playone-exe/terrain-shade.md#6-the-filler-writes-an-index-ramp) section 6, [ADR 0062](adr/0062-per-frame-gouraud-polygons-are-filled-by-playones-edge-walk.md) |
| [`crates/stunt-core/src/sprite.rs`](../crates/stunt-core/src/sprite.rs) (`OP_ANIMATE` image frames) | Seam 3 | [`[FMT-SOD-ANIMATE]`][FMT-SOD-ANIMATE], [`[I3]`][I3] | [`sod-animate.md`][], [`spr.md`](../research/formats/auxiliary/spr.md) |
| [`crates/stunt-core/src/flm/`](../crates/stunt-core/src/flm/) | Seam 2 | [`[FMT-FLM-OPCODES]`](../research/formats/flm.md#33-master-opcode-dispatch-table--fmt-flm-opcodes), [`[I4]`][I4] | [`flm.md`][], [`timeline-and-ticks.md`][] |
| [`crates/stunt-core/src/anchor.rs`](../crates/stunt-core/src/anchor.rs) | Seam 3, static world | [`[MEM-SOD-ANCHOR-TABLE]`][MEM-SOD-ANCHOR-TABLE], [`[I1]`][I1] | [`anchorpt.md`][], [ADR 0001][] |
| [`crates/stunt-core/src/island/`](../crates/stunt-core/src/island/mod.rs) (the island in a `PLAYONE.EXE`) | Static world | [`[I7]`][I7], [`[I1]`][I1] | [`scenery.md`][], [`anchorpt.md`][], [`compression.md`](../research/formats/concepts/compression.md), [ADR 0067][] |
| [`crates/stunt-core/src/world/mod.rs`](../crates/stunt-core/src/world/mod.rs) (the `World` build) | Seam 3, static world | [`[I1]`][I1], [`[I2]`][I2], [`[I3]`][I3], [`[I5]`][I5] | [`map.md`](../research/formats/auxiliary/map.md), [`anchorpt.md`][], [`world-scene.md`](../research/playone-exe/world-scene.md), [`world-scene-residuals.md`][], [`world-scene-ground-pass.md`][], [`render-model.md`][], [ADR 0001][], [ADR 0035](adr/0035-ground-lying-props-are-terrain-decals.md), [ADR 0045][] |
| [`crates/stunt-core/src/world/scenery/mod.rs`](../crates/stunt-core/src/world/scenery/mod.rs) (the scenery walk, its LOD gate and culls) | Static world | [`[I1]`][I1] | [`scenery.md`][], [`lod.md`](../research/playone-exe/lod.md), [`world-scene-residuals.md`][], [`attribution.md`][] |
| [`crates/stunt-core/src/world/placed.rs`](../crates/stunt-core/src/world/placed.rs) (placement records for the collision probe and the partition-ordered sprite draw) | Static world, Seam 3 | [`[I1]`][I1], [`[I2]`][I2] | [`sod.md`][], [`scene-walk-actors.md`][] |
| [`crates/stunt-core/src/world/unbaked.rs`](../crates/stunt-core/src/world/unbaked.rs) (the props production's `Bake::Shared` build keeps out of the world mesh for `stunt-render`'s stream, and their expansion for glTF and `Bake::All` comparisons) | Static world, Seam 3 | [`[I2]`][I2] | [ADR 0060][] |
| [`crates/stunt-core/src/world/probe.rs`](../crates/stunt-core/src/world/probe.rs) (the collision half of the ground and collision probe) | Static world, film scene | [`[I1]`][I1] | [`actor-shadow.md`](../research/playone-exe/actor-shadow.md), [`sod.md`][] |
| [`crates/stunt-core/src/world/slot_order.rs`](../crates/stunt-core/src/world/slot_order.rs) (an actor's place among the placement records; the Rust counterpart of `scene_tree.walk_slot`) | Static world | [`[I1]`][I1] | [`scene-walk-actors.md`][], [`sod-animate.md`][] |
| [`crates/stunt-core/src/world/open_model.rs`](../crates/stunt-core/src/world/open_model.rs) (the clean-room island and actor boxes of `--open-models`, from [`data/open/`](../data/open/features.toml), with no terrain relief; `stunt-scene` draws each prop by its first covering shape pack) | Static world, Seam 3 | [`[I1]`][I1], [`[I3]`][I3], [`[I7]`][I7] | [`NOTICE.md`](../NOTICE.md), [ADR 0072][] |
| [`crates/stunt-core/src/world/ground_order.rs`](../crates/stunt-core/src/world/ground_order.rs) (each area's place in the walk's Ground paint order) | Static world | [`[I1]`][I1] | [`world-scene-ground-pass.md`][] |
| [`crates/stunt-core/src/scene/mod.rs`](../crates/stunt-core/src/scene/mod.rs) (the film scene: frame, archive and `RES` shapes, view camera and LOD bounds, ground shadow, sprite bank) | Seam 2, Seam 3, film scene | [`[I1]`][I1], [`[I4]`][I4] | [`all.md`][], [ADR 0001][] |
| [`crates/stunt-core/src/font.rs`](../crates/stunt-core/src/font.rs) | — (game data read at run time) | [`[I3]`][I3], [`[I7]`][I7] | [`pfont.md`](../research/formats/auxiliary/pfont.md) |
| [`crates/stunt-core/src/credits.rs`](../crates/stunt-core/src/credits.rs) | — (film events beside the trajectory) | [`[I3]`][I3] | [`pfont.md`](../research/formats/auxiliary/pfont.md#32-drawing-the-credits), [`sod-vm.md`](../research/playone-exe/sod-vm.md#per-frame-routine-and-scene-composition) |
| [`crates/stunt-core/src/sound.rs`](../crates/stunt-core/src/sound.rs) | — (game data read at run time) | [`[I4]`][I4], [`[I7]`][I7] | [`sound-chunk.md`](../research/formats/audio/sound-chunk.md), [`sound.md`](../research/playone-exe/sound.md) |
| [`crates/stunt-core/src/xmidi.rs`](../crates/stunt-core/src/xmidi.rs) | — (game data read at run time) | [`[I4]`][I4], [`[I7]`][I7] | [`xmidi.md`](../research/formats/audio/xmidi.md), [`xmidi.ksy`](../research/formats/audio/xmidi.ksy) |
| [`crates/stunt-core/src/gtl.rs`](../crates/stunt-core/src/gtl.rs) | — (game data read at run time) | [`[I7]`][I7] | [`timbre-bank.md`](../research/formats/audio/timbre-bank.md), [`vdata.bin.ksy`](../research/formats/audio/vdata.bin.ksy) |
| [`crates/stunt-audio/`](../crates/stunt-audio/src/lib.rs) (a film's samples, song rules, our AdLib driver on `oplon` and the native mixer; reads no file) | — (game data read by the caller) | [`[I4]`][I4], [`[I7]`][I7] | [`music-driver.md`](../research/formats/audio/music-driver.md#33-voicing-a-note-driver3), [ADR 0074](adr/0074-the-music-synth-is-our-driver-on-oplon.md) |
| [`crates/stunt-core/src/set.rs`](../crates/stunt-core/src/set.rs) (lossless `.SET` reader and writer), [`set_vocab.rs`](../crates/stunt-core/src/set_vocab.rs) | — (format codec, not a seam) | [`[FMT-SET-HEADER]`](../research/formats/auxiliary/set.md), [`[I7]`][I7] | [`set.md`](../research/formats/auxiliary/set.md), [`set-props.md`](../research/formats/auxiliary/set-props.md), [`set-events.md`](../research/formats/auxiliary/set-events.md) |
| [`crates/stunt-core/src/frame.rs`](../crates/stunt-core/src/frame.rs) (Mode 13h frame geometry and layer ids, shared by renderer and scorer) | Seam 4 | [`[I3]`][I3] | [`method.md`](../research/parity/measurement/method.md#1-the-loop), [`attribution.md`][] |
| [`crates/stunt-gltf/`](../crates/stunt-gltf/) | Seam 3 | [`[I1]`][I1], [`[I3]`][I3], [`[I4]`][I4], [`[I5]`][I5] | [`sod.md`][], [`palette-and-shading.md`][], [ADR 0046][] |
| [`crates/stunt-plane-wasm/`](../crates/stunt-plane-wasm/) (the web plane toy's WebAssembly, #1891) | Seam 3 | [`[I1]`][I1], [`[I3]`][I3] | [`palette-and-shading.md`][] |
| [`crates/stunt-player/`](../crates/stunt-player/) (camera, events, `?debug` picks, #2277) and `stunt-player-wasm` (its page bindings, #2136; `crates/stunt-open-assets` lists the files the open-model fit reads for the site's open-assets zip) | Seam 2 | [`[I1]`][I1], [`[I4]`][I4] | [ADR 0067][] |
| [`crates/stunt-gen/`](../crates/stunt-gen/) (open models built at load time from a pack's `[[recipe]]` rows) | Static world | [`[I1]`][I1], [`[I3]`][I3] | [ADR 0069](adr/0069-open-models-draw-from-an-ordered-list-of-shape-packs.md), [ADR 0072][] |
| [`data/open/`](../data/open/palette.toml) and [`assets/packs/`][] (open-model rows and pack models) | Static world | [`[I3]`][I3] | [`docs/open-models/`](open-models/README.md) |
| [`crates/stunt-scene/`](../crates/stunt-scene/) (file-free film loading for the CLI and web player, #2135: `AssetSource`, the 50 Hz clock, the open-model loader, scene assembly; wasm32, file, environment and clock calls banned) | Seam 2 | [`[I1]`][I1], [`[I3]`][I3], [`[I4]`][I4], [`[I7]`][I7], [`[I8]`][I8] | [`timeline-and-ticks.md`][], [ADR 0067][] |
| [`crates/stunt-cli/src/scene/mod.rs`](../crates/stunt-cli/src/scene/mod.rs) | Seam 3, Seam 1 | [`[FMT-ALL-CHUNKS]`][FMT-ALL-CHUNKS], [`[I8]`][I8] | [`all.md`][], [`sod.md`][], [`coordinates-and-units.md`](../research/formats/concepts/coordinates-and-units.md#12-right-handed-metric-basis-i1) |
| [`crates/stunt-cli/src/shape_catalog/mod.rs`](../crates/stunt-cli/src/shape_catalog/mod.rs) (`stuntreel shape-catalog`), with [`shape_catalog.py`](../python/scripts/shape_catalog.py) (`mise run shape-catalog`) | Seam 3 | [`[I3]`][I3] | [`stock-shapes.md`](../research/formats/stock-shapes.md), [`catalog-the-stock-shapes.md`](howto/catalog-the-stock-shapes.md) |
| [`crates/stunt-cli/src/map_contacts/mod.rs`](../crates/stunt-cli/src/map_contacts/mod.rs) (`stuntreel map-contacts`: the placements each film touches or frames), with [`map_contacts.py`](../python/scripts/map_contacts.py) (`mise run map-contacts`) | Seam 3 | [`[I1]`][I1] | [`scenery.md`][], [`scene-walk-actors.md`][] |
| [`crates/stunt-cli/src/cad_export/mod.rs`](../crates/stunt-cli/src/cad_export/mod.rs) (`stuntreel cad-export`: open models as Claude 3D Builds files), with `mise run cad-export` | Seam 3 | [`[I5]`][I5] | [`review-open-models-in-3d-builds.md`](howto/review-open-models-in-3d-builds.md) |
| [`crates/stunt-cli/src/shape_boxes.rs`](../crates/stunt-cli/src/shape_boxes.rs) (`stuntreel shape-boxes`: `data/open/shapes.csv` rows) | Seam 3 | [`[I1]`][I1] | [`open-models.md`](../research/parity/measurement/open-models.md) |
| [`crates/stunt-cli/src/palette_nearest.rs`](../crates/stunt-cli/src/palette_nearest.rs) (`stuntreel palette-nearest`, `mise run palette-swatch`: a colour's nearest classic palette entry in the model snap range) | Seam 3 | [`[I3]`][I3] | [`palette-and-shading.md`][] |
| [`crates/stunt-cli/src/shape_views/mod.rs`](../crates/stunt-cli/src/shape_views/mod.rs) (`stuntreel shape-views`: orthographic views and a geometry hash), with [`shape_diff.py`](../python/scripts/shape_diff.py) (`mise run shape-diff`) and [`shape_atlas.py`](../python/scripts/shape_atlas.py) (`mise run shape-atlas`; its `--ref`/`--pr` commits are built by [`worktree_version.py`](../python/stunt_reel/worktree_version.py)) | Seam 3 | [`[I1]`][I1] | [`probes.md`](../research/parity/measurement/probes.md#8-tool-coverage) |
| [`crates/stunt-cli/src/xmidi_catalogue.rs`](../crates/stunt-cli/src/xmidi_catalogue.rs) (`stuntreel xmidi-catalogue`: the song catalogue's event-derived columns, `mise run xmidi-catalogue`) | — (game data read at run time) | [`[I7]`][I7], [`[I8]`][I8] | [`music-tracks.md`](../research/formats/audio/music-tracks.md), [`xmidi.md`](../research/formats/audio/xmidi.md) |
| [`crates/stunt-cli/src/music_wav.rs`](../crates/stunt-cli/src/music_wav.rs) (`stuntreel music-wav`: a game folder's song to a WAV and a register log) | — (game data read at run time) | [`[I7]`][I7] | [`music-driver.md`](../research/formats/audio/music-driver.md#33-voicing-a-note-driver3) |
| [`crates/stunt-cli/src/sound_catalogue.rs`](../crates/stunt-cli/src/sound_catalogue.rs) (`sound-catalogue`: effect and dialogue inventory) | — (game data read at run time) | [`[I7]`][I7], [`[I8]`][I8] | [`sound-effects.md`](../research/formats/audio/sound-effects.md), [`sound-dialogue.md`](../research/formats/audio/sound-dialogue.md) |
| [`crates/stunt-score/`](../crates/stunt-score/) (the GPU-free parity engine, called by [`stunt-cli/src/parity.rs`](../crates/stunt-cli/src/parity.rs)): [`src/parity/`](../crates/stunt-score/src/parity/) (the capture-vs-render compare and report) | Seam 4 | [`[I6]`][I6] | [`page-timing.md`](../research/playone-exe/page-timing.md), [`dosbox-x-legacy.md`](../research/playone-exe/dosbox-x-legacy.md), [`palette-and-shading.md`][], [`method.md`](../research/parity/measurement/method.md#1-the-loop), [`report-fields.md`](../research/parity/measurement/report-fields.md) |
| [`crates/stunt-cli/src/main.rs`](../crates/stunt-cli/src/main.rs) (subcommand dispatch; [`config/mod.rs`](../crates/stunt-cli/src/config/mod.rs), [`headless.rs`](../crates/stunt-cli/src/headless.rs), [`page_slot.rs`](../crates/stunt-cli/src/page_slot.rs), [`memory_report.rs`](../crates/stunt-cli/src/memory_report.rs), [`timing_report.rs`](../crates/stunt-cli/src/timing_report.rs), [`playback.rs`](../crates/stunt-cli/src/playback.rs), [`window.rs`](../crates/stunt-cli/src/window.rs), [`audio.rs`](../crates/stunt-cli/src/audio.rs)) | Seam 2, Seam 4 | [`[I4]`][I4], [`[I6]`][I6] | [`flm.md`][], [`timeline-and-ticks.md`][] |
| [`crates/stunt-render/`](../crates/stunt-render/) (`paint.rs`: an actor painted in list order in the parity look) | Seam 3, Seam 4 | [`[I3]`][I3], [`[I5]`][I5] | [`palette-and-shading.md`][], [`render-model.md`][], [`lavapipe.md`](../research/parity/lavapipe/lavapipe.md), [`lavapipe-depth-ties.md`](../research/parity/lavapipe/lavapipe-depth-ties.md), [`lavapipe-line-clip.md`](../research/parity/lavapipe/lavapipe-line-clip.md), [`lavapipe-render-time.md`](../research/render-perf/lavapipe-render-time.md), [`lavapipe-world-draws.md`](../research/render-perf/lavapipe-world-draws.md), [`lavapipe-render-workers.md`](../research/render-perf/lavapipe-render-workers.md), [ADR 0045][], [ADR 0046][], [ADR 0054](adr/0054-depth-is-reversed-and-infinite.md), [ADR 0056](adr/0056-sphere-shapes-are-drawn-in-list-order.md), [ADR 0060][], [ADR 0063](adr/0063-the-ground-is-cut-at-the-eye-plane-before-it-is-snapped.md), [ADR 0066][] |
| [`crates/stunt-render/src/video.rs`](../crates/stunt-render/src/video.rs) | Seam 2, Seam 4 | [`[I4]`][I4], [`[I6]`][I6] | [`timeline-and-ticks.md`][] |
| [`research/formats/`](../research/formats/) | All Seams | — | [`INDEX.md`][] (master catalog) |
| [`research/playone-exe/`](../research/playone-exe/) | — | [`[MEM-VSYNC-03DA]`](../research/playone-exe/memory-map-runtime.md#-mem-vsync-03da), [`[MEM-FLM-TICK]`](../research/playone-exe/memory-map-runtime.md#-mem-flm-tick), [`[MEM-SOD-VM]`][MEM-SOD-VM] | [`memory-map.md`](../research/playone-exe/memory-map.md) (offset tables) |

[ADR 0001]: adr/0001-sod-tap-anchor-table.md
[ADR 0045]: adr/0045-flat-ground-is-painted-in-walk-order.md
[ADR 0046]: adr/0046-coplanar-decals-are-drawn-in-an-ordered-pass.md
[ADR 0060]: adr/0060-the-static-world-is-streamed-each-frame-not-uploaded.md
[ADR 0066]: adr/0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md
[ADR 0067]: adr/0067-the-handbooks-free-player-kit-is-hosted-in-a-public-bucket.md
[ADR 0072]: adr/0072-new-procedural-open-models-consolidate-in-stunt-gen.md
[`all.md`]: ../research/formats/all.md
[`anchorpt.md`]: ../research/formats/auxiliary/anchorpt.md
[`assets/packs/`]: ../assets/packs/kenney/PACK.toml
[`attribution.md`]: ../research/parity/surveys/attribution.md
[`flm.md`]: ../research/formats/flm.md
[FMT-ALL-CHUNKS]: ../research/formats/all.md#21-on-disk-directory-layout--fmt-all-chunks
[FMT-RES-HEADER]: ../research/formats/res.md#21-on-disk-physical-header--offset-table-layout--fmt-res-header
[FMT-SOD-ANIMATE]: ../research/formats/sod-opcodes.md#24-animation-resource-draw-op_animate-0x01f8--fmt-sod-animate
[I1]: SPEC.md#i1-metric-right-handed-coordinates-attribute-preserving-vertex-welding--anglefov-normalization
[I2]: SPEC.md#i2-flat-arena-allocation-no-recursive-pointers
[I3]: SPEC.md#i3-authentic-vga-mode-13h-palette-indexing--flat-shading
[I4]: SPEC.md#i4-discrete-simulation-ticks--cut-aware-sub-tick-interpolation
[I5]: SPEC.md#i5-coplanar-decal-resolution
[I6]: SPEC.md#i6-visual-parity-acceptance-thresholds--vga-112-aspect-ratio-correction
[I7]: SPEC.md#i7-asset-isolation--small-pure-rust-core-dependencies
[I8]: SPEC.md#i8-dos-83-uppercase-path-normalization
[`INDEX.md`]: ../research/formats/INDEX.md
[MEM-SOD-ANCHOR-TABLE]: ../research/playone-exe/memory-map-vm.md#31-anchor-table-cache--mem-sod-anchor-table
[MEM-SOD-VM]: ../research/playone-exe/memory-map-vm.md#3-sod-display-list-vm-work-segment--mem-sod-vm
[`palette-and-shading.md`]: ../research/formats/concepts/palette-and-shading.md
[`render-model.md`]: ../research/parity/drawing/render-model.md
[`res.md`]: ../research/formats/res.md
[`scene-walk-actors.md`]: ../research/playone-exe/scene-walk-actors.md
[`scenery.md`]: ../research/formats/auxiliary/scenery.md
[`sod-animate.md`]: ../research/playone-exe/sod-animate.md
[`sod-vm-generators.md`]: ../research/playone-exe/sod-vm-generators.md
[`sod-vm-lines.md`]: ../research/playone-exe/sod-vm-lines.md
[`sod-vm-perfdisk.md`]: ../research/playone-exe/sod-vm-perfdisk.md
[`sod-vm-screen-shapes.md`]: ../research/playone-exe/sod-vm-screen-shapes.md
[`sod-vm.md`]: ../research/playone-exe/sod-vm.md
[`sod.md`]: ../research/formats/sod.md
[`timeline-and-ticks.md`]: ../research/formats/concepts/timeline-and-ticks.md
[`world-scene-ground-pass.md`]: ../research/playone-exe/world-scene-ground-pass.md
[`world-scene-residuals.md`]: ../research/playone-exe/world-scene-residuals.md

## Decoding Engine and Independent Oracle

`crates/stunt-core` is the only hand-written decoder for `.RES`/`.ALL`/`.SOD`/`.FLM`, the Mode 13h palette, and decal resolution; `stunt-render`, `stunt-gltf` and `stunt-cli` consume its output.
The Python package is not the engine's decoder: it reads game formats only for tooling and capture (`flm_walk.py`, `res_archive.py`, `all_archive.py`), while `crates/stunt-core` decodes them for the engine.

A decoded shape owns its provenance and its geometry: `stunt_core::sod::decode_sod` is the single entry point in strict, lenient or census mode, it attaches a `DecodeRecord` (header, first blocking opcode, census step-overs, last `OP_RETURN`) to the shape, and it enforces the shape invariants consumers rely on.
The world builder, renderer and glTF exporter therefore read `meshes()` and `extent()` instead of re-validating ranges or re-measuring bounds; authored shapes carry no decode record.

The one sanctioned second decoder is deliberate: the Kaitai `.ksy` schemas under `research/formats/` are written from the format description, not from the Rust code, and `python/scripts/verify_*.py` compare them against the corpus.
A disagreement there is evidence about the format, so the schemas stay independent of the Rust parsers.
`python/stunt_reel/flm_walk.py`, which supplies the slice masks the schemas cannot carry, follows `FlmPlayer::decode_slice`, so it checks the schemas, not the Rust parser.

## Direction and History

The 2026-10-25 architecture deepening programme (parity artifact port, decoded shape seam, renderer entry point, capture session) is closed; its decisions, closure note and residual risk are in [work/2026-10/architecture-deepening/overview.md](../work/2026-10/architecture-deepening/overview.md).
