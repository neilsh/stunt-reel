---
summary: "Which renderer changes cut headless render time on lavapipe and the GPU, from #596 to #1791 with what each one measured, where the loop's time goes, and what was deferred or ruled out."
---
# Parity: Render Time on Lavapipe

* **Scope**: how long a headless render takes on lavapipe, Mesa's software Vulkan driver, and on the GPU, which renderer changes cut it, and where the loop's time goes; split from [`lavapipe.md`](../parity/lavapipe/lavapipe.md), which holds how lavapipe's frames differ from the GPU's.
  How much one binary's loop time spreads against itself, and what other processes' load does to it, is in [`lavapipe-timing-noise.md`](lavapipe-timing-noise.md).
  What the world's base and decal draws cost, where lavapipe spends that time and how much of the world a frame emits are in [`lavapipe-world-draws.md`](lavapipe-world-draws.md); how a render uses cores and RAM (thread scaling, `--workers`, memory per worker) is in [`lavapipe-render-workers.md`](lavapipe-render-workers.md).
* **Sources**: `cdb` stack samples, timed renders and CPU counts from #596 to #1018, on mesa-dist-win 25.2.8 (`llvmpipe (LLVM 21.1.7, 256 bits)`) and the RTX 4070 laptop, set up by [`render-on-lavapipe.md`](../../docs/howto/render-on-lavapipe.md), Ubuntu 24.04's `mesa-vulkan-drivers` `25.2.8-0ubuntu0.24.04.5` (`llvmpipe (LLVM 20.1.2, 256 bits)`) under WSL 2, and a cloud Ubuntu session (4 vCPUs).
  * **Evidence tier**: `[Bounded Observation]` throughout unless a claim says otherwise; each figure holds for the tree, machine and span it names.
* **Spans**: Span A is `LOCATION 12..=300` (289 ticks, eye at `7.00 m`), Span B `LOCATION 3680..=3979` (300 ticks, an elevated overview, median eye `125.0 m`) and Span C `INTRO 2500..=2949` (450 ticks); the whole films are `LOCATION 12..=8262` (8,251 ticks) and `INTRO 12..=3818` (3,807 ticks).
  The loop is the per-tick render loop; whole-process wall adds the scene build and the renderer open.

## 1. Changes that cut render time

Each landed change but #811, whose effect on the stores this note does not record, left the render stores (`frames.zst`, `layers.zst`, `palettes.zst`, and `shapes.zst` once it existed) byte-identical on the ticks its journal entry names.
Each row's before is its own tree, so the rows do not chain (one machine took 88.7 s on lavapipe for `5844b4b8`, #602's before, against 81.8 s for `80a3ad5`, #596's after).

| Change | What it does | Measured cut |
|---|---|---|
| One matrix upload per frame (#596) | Packs a frame's model matrices into one uniform buffer at dynamic offsets, uploaded with one `write_buffer`, where each draw had its own and wgpu allocated a staging buffer per call | Span A 150.5 s to 81.8 s on lavapipe, 20.9 s to 16.0 s on the GPU (one run each); the GPU's whole LOCATION 301.2 s to 229.6 s and INTRO 96.8 s to 67.8 s |
| Two frames in flight (#602) | The headless loop submits tick N+1 before mapping tick N's readback, and delivers pages in tick order (`FRAMES_IN_FLIGHT = 2`) | Span A 88.7 s and 89.9 s to 76.3 s and 78.2 s on lavapipe, 16.7 s and 16.6 s to 12.4 s and 12.6 s on the GPU; back at one frame in flight the Windows lavapipe loop of `6955e159` ran 25.8% to 43.5% longer on Spans A to C |
| World frustum cull (#644) | Culls world nodes whose box lies outside the view | Span A 81.7 s to 13.7 s on lavapipe, 14.6 s to 4.7 s on the GPU (one run each); the median frame's `draw_indexed` calls 127,910 to 6,791 |
| `ScaleReach` gate (#811) | Drops a view-facing prop on a frame once its largest eye-relative coordinate reaches `PLAYONE`'s `scale_index` distance cut ([`world-scene-residuals.md` § 6.4](../playone-exe/world-scene-residuals.md#64-the-ground-decal-pass)) | Span A's median non-world fills 6,764 to 2,571; a dropped prop need not have been in frame (14 in-frame placements past the cut, all on `LOCATION`) |
| View-facing frustum cull (#914) | `SceneRenderer::prepare` skips a view-facing draw whose model box `frustum_keeps` rejects; a model with disc rim vertices is kept under any lens but the default, since `squeeze_disc` can move a rim into view | Windows lavapipe probe on `6955e159`: loop 80.6%, 52.4% and 76.6% shorter on Spans A, B and C; as landed, Ubuntu lavapipe's whole-process wall 68.1%, 47.0% and 82.4% shorter and the RTX 4070's Span A 14.6%. _Source: [journal](../../work/2026-12/distill-lavapipe-render-time/journal.md#2026-11-22-the-view-facing-cull-and-the-loop-medians-of-933-and-942-to-944)_ |
| World disc guard (#914, PR #947) | The world walk keeps a node whose subtree holds a disc rim vertex ([`GpuNode::discs`](../../crates/stunt-render/src/mesh.rs)) under any lens but the default | A correctness fix: no cost resolved from the noise in eight Windows runs a cell, though it cost Ubuntu lavapipe's Span A (lens 22.1 degrees) 0.55 s of whole-process wall; world slices per frame 16 to 23 (A), 915.5 to 915.5 (B), 34 to 36 (C) |
| Row-wise `read_back` copy (#933) | Reserves each plane's `Vec` once and appends each row with `extend_from_slice`, where a byte-at-a-time iterator built it | `readback_copy` 66.9% to 92.0% shorter on Windows lavapipe and 81.0% to 86.7% on the RTX 4070 (333.7 to 696.9 ms a span); it is now 2.4% to 6.3% of the loop |
| Hoisted shape lookup and gate words (#942) | Looks each view-facing prop's shape up once a scene and computes the camera's gate words once a frame | `scene_frame` medians 20.2% to 51.2% shorter on both adapters and all three spans |
| Shared LOD gate tree (#943) | Tests each shared `SP_1NODE` gate once a frame, not once a prop | `scene_frame` medians a further 39.2% to 73.6% shorter, every cell's ranges disjoint |
| Collision-bearing `shadow_top` walk (#944) | Walks only the placement records with a collision list (`PlacementRecords::collision_bearing`) | `shadow_top` medians 3.0 to 20.3 ms (7.4% to 33.8%) shorter in nine back-to-back pairs a cell, head lower in 7 to 9 of 9 but the ranges overlapping in every cell |
| Per-vertex prop shape word (#1001) | A world prop vertex carries its shape word in the second vertex stream (`ApexVertex::prop_shape`, 4 B), so the plane's fragment stage no longer binary-searches the world's prop runs (31,441 on `LOCATION`) for each prop pixel | Measured on `acf55a0`, before the rebase onto the point-and-radius apex stream: Windows lavapipe whole `LOCATION` loop median `-8.3%` (faster in 3 of 4 pairs, landed on the owner's call) and Span B `-5.9%` (4 of 4); the RTX 4070's whole film `+4.6%` slower; lavapipe peak memory `+24.1` MiB on `LOCATION` ticks 12-120 (on `ce42f628`). _Source: [journal](../../work/2026-12/distill-lavapipe-render-time/journal.md#2026-11-27-the-per-vertex-prop-shape-word-1001)_ |
| Frame-streamed world (#1093, stage C of #999) | The world is no longer uploaded: each frame copies the slices its walk keeps into one growable buffer with one `write_buffer` (`world_stream.rs`, `stream_buffers.rs`), and the baked upload and buffer splitting are gone | No lavapipe cut resolved (whole `LOCATION` loop `-0.4%`, under the issue's `+2%` bar); the RTX 4070's `+14.5%` slower (section 3); peak memory on `LOCATION` ticks 12-120 `285.6` to `287.4` MiB lower on lavapipe and `16.3` to `17.3` MiB on the RTX 4070; stores identical on the seven reference films. _Source: [journal](../../work/2026-12/distill-lavapipe-render-time/journal.md#2026-11-28-the-frame-streamed-world-and-the-un-baked-static-props-1093-1094)_ |
| Un-baked static props (#1094, stage D of #999) | The static props that share a mesh (and stand on no ground-dependent split) are kept as a table of placements on shared meshes, and the stream replays the bake's own additions; the glTF export expands the table back | No cut resolved on either adapter (whole `LOCATION` loop `+0.3%` on lavapipe, `-0.1%` on the RTX 4070, ranges overlapping); peak memory on `LOCATION` ticks 12-120 `464.6` to `466.8` MiB lower on both; stores identical on the seven reference films, and `export-gltf` of `LOCATION` at tick 120 and over ticks 100..=160 byte-identical. _Source: [journal](../../work/2026-12/distill-lavapipe-render-time/journal.md#2026-11-28-the-frame-streamed-world-and-the-un-baked-static-props-1093-1094)_ |
| Changed-chunk stream write (#1227) | `StreamBuffers::write` keeps the bytes its buffer holds and writes only the 4 KiB chunks of the packed stream that differ from them, adjacent ones merged | No lavapipe cut resolved (`-1.3%`, ranges overlapping); the RTX 4070's `-1.8%` (ranges overlapping), and `-3.4%` with disjoint ranges only in the probe's own run; stores identical on the seven reference films. _Source: [journal](../../work/2026-12/distill-lavapipe-render-time/journal.md#2026-11-29-the-changed-chunk-stream-write-and-the-rtx-4070-stream-1227)_ |
| Workers (#916) | `stuntreel --workers N` renders in N child processes | [`lavapipe-render-workers.md` § 2](lavapipe-render-workers.md#2-multi-vkdevice-in-process-versus-child-processes) |
| Parallel pipeline build (#1787) | `RenderPipelines::build` creates each pipeline, or each modern-look group, on a scoped thread of its own; lavapipe compiles each `mode13h.wgsl` scene pipeline whole, at 40 to 110 ms apiece | `renderer_open` medians of three on a 4-vCPU cloud session: modern `INTRO` 1016 to 337 ms and `CTRY` 976 to 335 ms, Mode 13h `INTRO` 520 to 184 ms and `CTRY` 462 to 198 ms; peak RSS up 44 to 52 MB. _Source: [journal](../../work/2026-12/1787_parallel-pipelines/journal.md#2026-12-05-renderer_open-before-and-after)_ |
| One depth draw per painted actor (#1789) | A painted actor's depth-only pass is one draw over its paint runs, not one per slice | `INTRO 1350..=1649` depth-only draws about 70,000 to 2,500; no loop cut resolved (medians `-14.7%` and `-4.5%` over 8 and 20 rounds, ranges overlapping); stores identical. _Source: [journal](../../work/2026-12/1789_batched-painter-draws/journal.md#2026-12-05-draws-per-frame-and-the-loop-before-and-after)_ |
| Quarter-resolution first bloom level (#1791) | The modern look's bloom chain downsamples the scene to a quarter, not a half, into its first level (`BLOOM_FIRST_DIVISOR`), so at 320x200 it runs 80x50 and 40x25 and skips the 160x100 level's two passes; Mode 13h builds no bloom pass | No cut confirmed: `[Bounded Observation]`, on a loaded 4-vCPU cloud session bloom's added loop over 60 frames fell in 4 of 4 rounds against `--no-bloom` (INTRO 214.8 to 96.9 ms, CTRY 190.5 to 66.5 ms), but over 14 rounds of `main` against the branch the ranges overlap on both films. _Source: [journal](../../work/2026-12/distill-lavapipe-render-time/journal.md#2026-12-05-a-quarter-resolution-first-bloom-level-1791)_ |

#933, #942, #943 and #944 were timed on one machine with other agents rendering: their phase cuts resolve but their loop medians scattered (#933 down `4.0%..28.4%` with Spans A and B's lavapipe ranges overlapping; #942 `-18.6%..-11.6%` on the RTX 4070; #942's Windows lavapipe and #943's in Open question 1), so no loop saving is claimed for #942, #943 or #944, and #933's is its copy cut.
_Source: [Render time of #596, #602 and #644](../../work/2026-11/distill-lavapipe-render-time/journal.md#2026-11-16-render-time-of-596-602-and-644-on-location-12-300), [draws before and after #644 and #811](../../work/2026-11/distill-lavapipe-render-time/journal.md#2026-11-22-draws-per-frame-before-and-after-644-and-811), [phase breakdown before #914](../../work/2026-11/distill-lavapipe-render-time/journal.md#2026-11-21-phase-breakdown-and-ab-probes-before-914), [the view-facing cull as landed](../../work/2026-11/distill-lavapipe-render-time/journal.md#2026-11-22-the-view-facing-cull-as-landed-914), [the world disc guard](../../work/2026-11/distill-lavapipe-render-time/journal.md#2026-11-22-culling-actor-bodies-shadows-and-sprites-and-the-world-disc-guard-914), [`read_back`](../../work/2026-11/distill-lavapipe-render-time/journal.md#2026-11-22-row-wise-read_back-copy-933), [`FilmScene::frame`, #942 and #944](../../work/2026-11/distill-lavapipe-render-time/journal.md#2026-11-22-where-filmsceneframe-spent-its-time-942-and-944), [verdicts](../../work/2026-11/distill-lavapipe-render-time/journal.md#2026-11-22-optimization-verdicts-as-of-f6976e67)._

**Why the staging buffers cost lavapipe.**
Before #596, per-draw staging allocation (`gpu_allocator::FreeListAllocator::allocate`) held about half of lavapipe's main-thread samples, with the process at 1.00 core whatever `LP_NUM_THREADS` was; after it, 16 of 20 main-thread samples waited in `wait_for_fence` and lavapipe's work sat on its command-buffer thread (busy in 52 of 65 samples, [#600](https://github.com/neilsh/stunt-reel/issues/600)).
Why the allocation costs more on lavapipe than on the NVIDIA driver is not measured.
Before #602 the offscreen target waited for each frame's readback, so the main thread and that command-buffer thread did not overlap.
_Source: [Render time of #596, #602 and #644](../../work/2026-11/distill-lavapipe-render-time/journal.md#2026-11-16-render-time-of-596-602-and-644-on-location-12-300), [`lavapipe.md` distillation](../../work/2026-11/distill-lavapipe/journal.md#2026-11-15-one-model-matrix-upload-per-frame)._

## 2. Draws per frame

**The world.**
`LOCATION`'s built world has 158 terrain patches, 56,395 static props (6,702,570 vertices, 7,488,138 indices, uploaded as one chunk before #1093) and 31,314 `WORLD_REACH` nodes; `INTRO`'s has 158 patches, 26,386 props (819,169 vertices, 1,002,135 indices) and 8,336 nodes.
On `LOCATION` the frustum-surviving `WORLD_REACH` nodes number a median 5, p95 122.5 and max 214 a frame, and #811's distance cut drops 1,198 of 169,636 node-frame visits; on `INTRO` 437 node-frame visits survive the frustum and none is dropped.
_Source: [draws by category after #644 and #811](../../work/2026-11/distill-lavapipe-render-time/journal.md#2026-11-21-draws-by-category-after-644-and-811)._

**By category.**
CPU scans on `6955e159` matched live Windows lavapipe `SceneRenderer::draw` counts on every frame of Spans A, B and C; #914 left the world draws and `WORLD_REACH` survivors unchanged (CPU scan on `682f74c`).
Medians (p95, max) per frame:

| Draws | `LOCATION` whole | `INTRO` whole | Span A | Span B | Span C |
|---|---|---|---|---|---|
| World (fill + outline) | 229 (1,033, 1,962) | 36 (208, 259) | 29 (max 133) | 1,828 (max 1,962): base 596 + 595, decal 317 + 317 | 52 (max 115) |
| View-facing before #914 | 33 (2,782.5, 4,071) | 1 (8,320, 8,627) | 2,411 | 627.5 (max 3,138) | 4,712 (max 8,421) |
| View-facing after #914 | 0 (42, 245) | 0 (188, 237) | 0 on every frame | at most 10 | 0 on every frame |
| Actors, lit / unlit | 80 / 28 | 199 / 0 | | | 257 lit (max 284) |
| Shadows | 49 (max 62) | 137 (max 221) | | | 126 (max 221) |
| Total after #914 | | | 191 | 1,989 | 480 |

Before #644 the median Span A frame encoded 127,910 calls, 74.1% of them world base fills and outlines; because the world was one chunk and the walk visits child slices in reverse index order, coalescing contiguous slices removed no call (#603).
_Source: [draws by category after #644 and #811](../../work/2026-11/distill-lavapipe-render-time/journal.md#2026-11-21-draws-by-category-after-644-and-811), [view-facing draws after #914](../../work/2026-11/distill-lavapipe-render-time/journal.md#2026-11-22-view-facing-draws-after-914), [draws before and after #644 and #811](../../work/2026-11/distill-lavapipe-render-time/journal.md#2026-11-22-draws-per-frame-before-and-after-644-and-811)._

**Relighting.**
Over `INTRO`, `LitLayout::refresh` produced 26,394 `Keep`, 190 `Rewrite` (at most 1 a tick) and 2,014 `Upload` events (at most 11 a tick): vertex welding and outlines can move indices or nodes, or change vertex or shape counts, on a pose or light change, so uploads outnumber in-place rewrites (144 `Rewrite` against 466 to 472 `Upload` on Span C).
_Source: [draws by category after #644 and #811](../../work/2026-11/distill-lavapipe-render-time/journal.md#2026-11-21-draws-by-category-after-644-and-811)._

## 3. Where loop time goes

**After #914, before #933 and #942 to #944.**
After #914 (`682f74c`), `pass_encode_submit` took 22.8% to 53.9% of the Windows lavapipe loop and 2.9% to 11.4% of the RTX 4070's, `scene_frame` 19.7% to 30.4% and 27.9% to 39.1%, `readback_copy` 17.2% to 21.8% and 26.6% to 31.8%, and on Span C `prepare_relight_decode` 16.8% and 22.9%; before #914 `pass_encode_submit` was almost all `queue.submit`; `prepare_world` (whose main call is `collect_world_meshes`) took at most 0.3% to 2.1% and `prepare_view_facing` 0.4% to 2.9% on either adapter.
#933 has since cut `readback_copy`, and #942 to #944 `scene_frame` (section 1).
Before #942, collecting the view-facing props took 82.4% to 92.6% of `scene_frame`: each frame scanned all of them (20,916 on `LOCATION`, 15,663 on `INTRO`) and tested each prop's gates, to keep props that `SceneRenderer::prepare`'s cull then nearly all dropped.
`LOCATION`'s props hold 132,383 gate references but 42,652 distinct gates; since #943 a frame tests at most 48,604 on `LOCATION` (27,719 `SP_1NODE` branches and 20,885 per-prop distance gates) and 36,584 on `INTRO` (20,985 and 15,599), a bound counted from the world's nodes and props, not from tests made.
Before #944 `shadow_top` walked up to every placement record (56,585 or 26,386) per shadowed actor, stopping only at a carry; since #944 it walks only those that carry a collision list (4,085 or 2,979 at `9ccfd39c`), still stopping at a carry, and takes 16.2 to 74.1 ms a span at the median.
On `stuntreel`'s path `FilmScene::drawn_only` keeps every view-facing prop's shape.
Timeline sampling (0.2% to 0.4%), the other per-actor work and `sprite_draws` (each at most 1.0% of `scene_frame`) are small.
_Source: [journal](../../work/2026-12/distill-lavapipe-render-time/journal.md#2026-11-22-where-loop-time-went-after-914-and-inside-filmsceneframe-before-942)._

**The modern look's explosions (#1741).**
`[Bounded Observation]`, Valgrind counts at 160x120 in a cloud session: `--explosions` adds to `FilmScene::frame_spanned` and the particles about 1.0 M instructions a frame on `CTRY 840..=900` and 3.9 M on `INTRO 2700..=2760`, averaged over the span, against `742b4ce`, mostly `blast_solids` and the ground grid on INTRO and the particles and the ground grid on CTRY; no wall-clock cost resolves at that size, and Mode 13h renders build no blast.
_Source: [journal](../../work/2026-12/distill-lavapipe-render-time/journal.md#2026-12-04-the-cost-of-the-modern-looks-explosions-1741)._
On the RTX 4070 (`811daa1a`), `[Bounded Observation]`, one machine, `INTRO 2700..=2760` at 1280x960 with `--bloom` and video, 4 rounds: `--explosions textured-facets` took the loop +16.5 ms (+2.3%) over `cels` at the median, slower in 3 of 4 rounds, but each variant's ranges overlap, so no cost separates from the spread between rounds.
_Source: [explosions against cels on the RTX 4070](../../work/2026-12/1748_gpu-particle-timing/journal.md#2026-12-05-explosions-against-cels-on-the-rtx-4070)._

What the world's base and decal draws cost the loop, and where lavapipe spends it, are in [`lavapipe-world-draws.md`](lavapipe-world-draws.md).

**The world stream on the RTX 4070 (#1227, probes on `4ac80005`).**
`[Bounded Observation]`, one machine (RTX 4070 Laptop, NVIDIA 621.40, Vulkan), the whole `LOCATION` loop, one probe run of 4 rounds.
The stream's CPU steps took about `1299` ms of a `10504.4` ms loop: the `write_buffer` call `923.7` ms, `WorldStream::restage` `315.8` ms and packing the four sections `59.4` ms, for `352.9` KiB a frame on average.
The write call's time grows with the bytes at `2.88` B/ns with no per-call cost, and a second write a frame left `queue.submit` and the readback wait unchanged, so the cost is the call's own CPU copy, not a copy or barrier on the GPU's timeline.
`68.3%` of the streamed bytes lay in 4 KiB chunks that differed from the last frame's at the same offset; writing only those (#1227) cut `write` from `923.1` to `688.1` ms at the median of the probe's diff run.
_Source: [journal](../../work/2026-12/distill-lavapipe-render-time/journal.md#2026-11-29-the-changed-chunk-stream-write-and-the-rtx-4070-stream-1227), [where the stream's RTX 4070 time goes](../../work/2026-11/1227_stream-gpu-time/journal.md#2026-11-29-where-the-streams-rtx-4070-time-goes-and-writing-only-the-chunks-that-changed)._

**Why the RTX 4070 write is slow, untested.**
`[Hypothesis]`: the copy is slow because `write_buffer`'s `MAP_WRITE` staging lands in the driver's `DEVICE_LOCAL | HOST_VISIBLE` type, which `gpu-allocator` prefers and this driver lists on its device heap, so the CPU writes cross the bus; no run read the type the staging got.
_Source: [where the stream's RTX 4070 time goes](../../work/2026-11/1227_stream-gpu-time/journal.md#2026-11-29-where-the-streams-rtx-4070-time-goes-and-writing-only-the-chunks-that-changed)._

**Startup (#920, the `a0fcd348` binary, before #1093 and #1787).**
On the whole `LOCATION` film the scene build took 894 ms on lavapipe and 888 ms on the RTX 4070, and the renderer open 650 and 796 ms: 5.3% and 15.1% of a single process's wall.
The world's CPU build was 622 ms of the scene build (382 ms of it `TerrainSurface::new` and `build_world_ir`, under one timer) and its device upload 471 and 520 ms of the open, and the shape uploads 1.2 ms; #1093 has since removed that upload and #1787 shortened the open (section 1).
_Source: [journal](../../work/2026-12/distill-lavapipe-render-time/journal.md#2026-11-22-startup-on-the-a0fcd348-binary-920)._

**Timing noise.**
`[Bounded Observation]`, Windows lavapipe, Span B: other processes' load slowed the loop, and seven runs of one binary spread `9.6%` even on a quiet machine, so `mise run ab` records other load per run, waits for the machine to be at most `10%` busy and runs an untimed warm-up round: [`lavapipe-timing-noise.md`](lavapipe-timing-noise.md).

**The parity look's actor painter (ADR 0066).**
`[Bounded Observation]`, canonical lavapipe (LLVM 20.1.2), `intro` 2380-2440, 4 rounds: painting actor shapes in list order raised the loop median from 485.2 to 612.2 ms (+26.2%); the per-draw splice ran within 0.5% of #1736's per-draw sort on identical pixels (−0.3% and +0.5%, inside the rounds' spread), so the sort was not the cost; #1789 then made the depth-only second draw one draw an actor (section 1), and the overdraw of a pass writing no depth and unwelded polygons' extra vertices remain unattributed (`[Hypothesis]`).
_Source: [the production painter's cost](../../work/2026-12/1751_actor-painter-adoption/journal.md#2026-12-04-the-production-painters-cost-on-lavapipe), [against the prototype](../../work/2026-12/1751_actor-painter-adoption/journal.md#2026-12-04-the-production-painter-against-the-1736-prototype)._

## 4. Deferred and pending

- **#915 (a) bind-state dedup, defer:** `scene_draw` is at most 1.1% of the loop after #914.
- **#915 (c) apex-free world layout, defer:** revisit for about 76.7 MiB a worker of RAM headroom under #916.
- **#915 (d) pass discard, single poll and CPU readback reuse, defer:** `poll_plane` is under 0.8 ms, `OffscreenTarget` already reuses its `[Readback; 2]` staging buffers, and after #933 the copy needs no `Vec` reuse.
- **#920's memory case:** what un-baking the world could save, and when memory would justify it, is in [`lavapipe-render-workers.md` § 3](lavapipe-render-workers.md#3-memory-per-worker); [`#999`](https://github.com/neilsh/stunt-reel/issues/999) carries un-baking on architecture alone, with its gates: its stage C streams the world instead of uploading it (#1093) and stage D un-bakes the CPU mesh (#1094), both in section 1.

_Source: [verdicts](../../work/2026-11/distill-lavapipe-render-time/journal.md#2026-11-22-optimization-verdicts-as-of-f6976e67)._

## Ruled out

* **`LP_NUM_THREADS` or `GALLIVM_PERF=nopt` before #596 and #644** (`52d84e6`): `LP_NUM_THREADS` 1, 4 or unset left Span A at about 151 s and 1.00 core, and `nopt` took 47.5 s against 48.4 s on `LOCATION 12-100`, while staging allocation held half the main-thread samples; superseded by [`lavapipe-render-workers.md` § 1](lavapipe-render-workers.md#1-thread-scaling-under-lp_num_threads-after-596-and-644); [journal](../../work/2026-12/distill-lavapipe-render-time/journal.md#2026-11-15-lp_num_threads-and-gallivm_perfnopt-before-596-and-644).
* **One `plane_texture` target without `color_texture` (#919):** `-1.3%`, `+5.1%` and `+0.2%` of the loop on Spans A to C, while dropping `check_derivable`'s validation of the LUT output; [journal](../../work/2026-11/distill-lavapipe-render-time/journal.md#2026-11-21-the-919-and-915-probes-and-one-time-startup).
* **Skipping matching `apex_buffer` rewrites or a 2-slot relit ring (#915 b):** `-0.2%`, `-0.6%` and `-0.6%` combined on pre-#914 Span C, where the relight upload took 31.4 ms against 379.9 ms of CPU decode; [journal](../../work/2026-11/distill-lavapipe-render-time/journal.md#2026-11-21-the-919-and-915-probes-and-one-time-startup).
* **View-facing instancing (#926) after #914:** the forested `INTRO 2500..=2799` keeps no view-facing draw, Span B at most 10, no frame of either film more than 245; [journal](../../work/2026-11/distill-lavapipe-render-time/journal.md#2026-11-22-view-facing-draws-after-914).
* **Frustum-culling actor bodies, shadows and sprites after #914:** no loop change resolved on either adapter, and their CPU preparation is 0.25% to 1.19% of the loop; [journal](../../work/2026-12/distill-lavapipe-render-time/journal.md#2026-11-22-culling-actor-bodies-shadows-and-sprites-after-914).
* **Caching `collect_world_meshes` after #914:** `prepare_world` is at most 0.3% to 2.1% of the loop on Windows and Ubuntu lavapipe and the RTX 4070; [journal](../../work/2026-11/distill-lavapipe-render-time/journal.md#2026-11-22-where-loop-time-went-after-914-931).
* **A cloud session as the place to measure #629's relit-vertex rewrite cost:** whole `INTRO` took 147.4 s and 129.5 s with the rewrite against 133.7 s without; [journal](../../work/2026-11/629_relight-cost/journal.md#2026-11-18-the-rewrites-cost-on-the-clouds-lavapipe).
* **Speeding up timeline sampling, per-actor matrices, light, angle bank or `sprite_draws` (#934):** each is at most 1.0% of `scene_frame` (merging the previous tick's two samples would save under 0.1%); [journal](../../work/2026-11/distill-lavapipe-render-time/journal.md#2026-11-22-where-filmsceneframe-spent-its-time-942-and-944).
* **A mapped staging ring or double-buffered stream buffers for the RTX 4070 stream (#1227):** not built; the write's cost is its per-byte copy, which a ring would still make, and no copy-then-barrier stall shows; 256 B chunks were no faster than 4 KiB; [journal](../../work/2026-12/distill-lavapipe-render-time/journal.md#2026-11-29-the-changed-chunk-stream-write-and-the-rtx-4070-stream-1227).
* **The modern soft shadow's composite as one pass of 25 taps, or its shadow box widened by an atomic write from every mask fragment (#1473):** on a 60-frame modern `CTRY 400..=459` at 1280x960 in a cloud session they cost `+45.8%` and `+44.9%` of the loop, against `+5.5%` for the two-pass filter (`+7.5%` as landed, its mask also marking the casters' pixels, against a later `main` with an FXAA pass); [journal](../../work/2026-12/distill-lavapipe-render-time/journal.md#2026-12-01-the-modern-soft-shadows-costlier-variants-1473).
* **An on-disk wgpu pipeline cache for start-up (#1658):** lavapipe stores nothing in it (a 96-byte file of headers), and on the RTX 4070 a warm run is no faster than an uncached one; Mesa's own shader disk cache is what keeps lavapipe's one-tick `CTRY` at 0.506 s rather than 2.683 s; [journal](../../work/2026-12/distill-lavapipe-render-time/journal.md#2026-12-02-an-on-disk-wgpu-pipeline-cache-1658).
* **A last bloom level at most 64 rows tall in place of 32 (#1791):** saved nothing that resolved; [journal](../../work/2026-12/distill-lavapipe-render-time/journal.md#2026-12-05-a-quarter-resolution-first-bloom-level-1791).

## Open questions

1. What the loop gains from `#942`'s hoist and `#943`'s gate tree on Ubuntu lavapipe, where neither measured, and whether the Windows loop drop survives a run under controlled load: `#943`'s loop medians fell `0.7%..23.0%` across nine cells with ranges separated in six, under other agents' load, so no saving is claimed, and `#942`'s moved `-20.9%..+2.3%` on Windows lavapipe without a stable sign (on Span B `scene_frame` fell `31.1%` and `40.2%` while the loop moved `+2.3%` and `-3.6%`).
2. How the 272 ms of `LOCATION`'s scene build outside `build_world` and the 177 to 274 ms of the renderer open outside its two uploads divided on `a0fcd348` (before #1093 and #1787), whether four real `--workers` each pay the full startup, and what reading a cached world build would cost.
3. Whether keeping the world's slices resident across frames, at stable offsets with stable rebased indices, and streaming only the slices a frame adds, would remove the rest of the RTX 4070's stream cost (`688.1` ms of changed-chunk write and `315.8` ms of restage a `LOCATION` loop, section 3): a slice inserted early shifts and rebases everything after it, so `68.3%` of the bytes still change at the same offset; it rewrites the stream code `#1094` also edits.
