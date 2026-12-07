# Journal: distilling `lavapipe-render-time.md` (December)

The superseded figures and per-change detail of [`lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md) as of commit `6e829b9`, moved here verbatim when the note was distilled a second time; the first distillation's journal is [`2026-11/distill-lavapipe-render-time`](../../2026-11/distill-lavapipe-render-time/journal.md).
Only relative link paths changed, and `main` became "the branch" before two commits that are not on `main` (the journal rule); a section number in the moved text names the note as it stood at `6e829b9`.

## 2026-11-15: `LP_NUM_THREADS` and `GALLIVM_PERF=nopt` before #596 and #644

From Ruled out:

* **`LP_NUM_THREADS` or `GALLIVM_PERF=nopt` before #596 and #644** (`52d84e6`): `LP_NUM_THREADS` 1, 4 or unset left Span A flat at about 151 s and 1.00 core, and `nopt` took 47.5 s against 48.4 s on `LOCATION 12-100`, while staging allocation held half the main-thread samples; [`lavapipe-render-workers.md` § 1](../../../research/render-perf/lavapipe-render-workers.md#1-thread-scaling-under-lp_num_threads-after-596-and-644) supersedes it; [journal](../../2026-11/596_lavapipe-staging-buffers/journal.md#2026-11-15-one-model-matrix-upload-per-frame).

**Lives in** [`lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md) Ruled out.

## 2026-11-22: the view-facing cull and the loop medians of #933 and #942 to #944

From section 1's table:

| Change | What it does | Measured cut |
|---|---|---|
| View-facing frustum cull (#914) | `SceneRenderer::prepare` skips a view-facing draw whose model box `frustum_keeps` rejects; a model with disc rim vertices is kept under any lens but the default, since `squeeze_disc` can move a rim into view | Windows lavapipe probe on `6955e159`: loop 80.6%, 52.4% and 76.6% shorter on Spans A, B and C, putting lavapipe below the unculled RTX 4070 on A and C. As landed, whole-process wall: Ubuntu lavapipe 68.1%, 47.0% and 82.4% shorter; Windows lavapipe (before the disc guard) 65.2%, 38.7% and 72.0%; RTX 4070 Span A 14.6% |

From section 1:

#942, #943, #944 and #933 were timed on one machine with other agents rendering: their phase cuts resolve, but their loop medians scattered (#942 `-20.9%..+2.3%` on Windows lavapipe and `-18.6%..-11.6%` on the RTX 4070; #943 down `0.7%..23.0%`, ranges separated in six of nine cells; #933 down `4.0%..28.4%` with Spans A and B's lavapipe ranges overlapping), so no loop saving is claimed for #942, #943 or #944, and #933's is its copy cut.

**Lives in** [`lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md) section 1 and Open questions.

## 2026-11-22: where loop time went after #914 and inside `FilmScene::frame` before #942

From section 3:

**After #914 (`682f74c`, #931's probe, before #933 and #942 to #944).**
Loop medians on Windows lavapipe were 1,292.8, 2,467.4 and 2,089.6 ms on Spans A, B and C, and on the RTX 4070 852.4, 863.8 and 1,499.2 ms.
`pass_encode_submit` took 22.8% to 53.9% of the lavapipe loop (largest on Span B) and 2.9% to 11.4% of the GPU's; `scene_frame` 19.7% to 30.4% and 27.9% to 39.1%; `readback_copy` 17.2% to 21.8% and 26.6% to 31.8%; and on Span C `prepare_relight_decode` 16.8% and 22.9%.
`prepare_world` (whose main call is `collect_world_meshes`) took at most 0.3% to 2.1% and `prepare_view_facing` 0.4% to 2.9% on either adapter.
In the pre-#914 probe `pass_encode_submit` was almost all `queue.submit` and the readback polls took under 29 ms a span; at one frame in flight `poll_color` absorbed the execution wait.
#933 has since cut `readback_copy`, and #942 to #944 `scene_frame` (section 1).
_Source: [where loop time went after #914](../../2026-11/distill-lavapipe-render-time/journal.md#2026-11-22-where-loop-time-went-after-914-931), [phase breakdown before #914](../../2026-11/distill-lavapipe-render-time/journal.md#2026-11-21-phase-breakdown-and-ab-probes-before-914), [the #919 and #915 probes](../../2026-11/distill-lavapipe-render-time/journal.md#2026-11-21-the-919-and-915-probes-and-one-time-startup)._

**Inside `FilmScene::frame` (`9ccfd39c`, before #942).**
Collecting the view-facing props took 82.4% to 92.6% of `scene_frame` on every span and adapter: each frame scanned all of them (20,916 on `LOCATION`, 15,663 on `INTRO`), looked each shape up and tested each prop's `SP_1NODE` and distance gates (65,606 to 116,791 tests a tick), to keep 1,099 to 3,191 props that `SceneRenderer::prepare`'s cull then nearly all dropped.
On Windows lavapipe the gate tests took 61.8% to 76.7% of `scene_frame` and the shape lookup 12.9% to 13.6%, though on `stuntreel`'s path it rejects no prop (`FilmScene::drawn_only` keeps every view-facing prop's shape).
`LOCATION`'s props hold 132,383 gate references but 42,652 distinct gates; since #943 a frame tests at most 48,604 on `LOCATION` (27,719 `SP_1NODE` branches and 20,885 per-prop distance gates) and 36,584 on `INTRO` (20,985 and 15,599), a bound counted from the world's nodes and props, not from tests made.
`shadow_top` took 6.8% to 15.3% of `scene_frame`, largest on Span C (6.36 shadowed actors a tick against 1 on `LOCATION`), walking up to every placement record (56,585 or 26,386) per shadowed actor, stopping only at a carry, though only 4,085 or 2,979 carry a collision list; after #944 it still takes 16.2 to 74.1 ms a span at the median, and the visits #944 removed were roughly 7% to 34% of it.
Timeline sampling (0.2% to 0.4%), the other per-actor work and `sprite_draws` (each at most 1.0%) are small.
_Source: [`FilmScene::frame`, #942 and #944](../../2026-11/distill-lavapipe-render-time/journal.md#2026-11-22-where-filmsceneframe-spent-its-time-942-and-944), [verdicts](../../2026-11/distill-lavapipe-render-time/journal.md#2026-11-22-optimization-verdicts-as-of-f6976e67)._

**Lives in** [`lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md) section 3.

## 2026-11-22: culling actor bodies, shadows and sprites after #914

From Ruled out:

* **Frustum-culling actor bodies, shadows and sprites after #914:** the actor-body slices fell (110 to 0 a frame on Span B) but no loop change resolved from the noise on either adapter (GPU Span B, with nearly every actor draw gone, ran 3% to 7% slower), and their CPU preparation is 0.25% to 1.19% of the loop, so the code and its pose handling buy nothing measured (skipping every actor and its relight cut the lavapipe loop 20% on A and 22.5% on C, B unchanged: what actors cost, not their off-screen draws); [journal](../../2026-11/distill-lavapipe-render-time/journal.md#2026-11-22-culling-actor-bodies-shadows-and-sprites-and-the-world-disc-guard-914), which keeps the patch.

**Lives in** [`lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md) Ruled out.

## 2026-11-22: startup on the `a0fcd348` binary (#920)

From section 3:

**Startup (#920, the `a0fcd348` binary).**
On the whole `LOCATION` film the scene build took 894 ms on lavapipe and 888 ms on the RTX 4070, and the renderer open 650 and 796 ms: 5.3% and 15.1% of a single process's wall.
The world's CPU build is 622 ms of the scene build (382 ms of it `TerrainSurface::new` and `build_world_ir`, under one timer) and its device upload 471 and 520 ms of the open; the shape uploads take 1.2 ms.
Against a 4-worker chunk estimated as a quarter of the loop plus startup (not measured; no multi-worker RTX 4070 run exists), startup is 18.5% and 43.9% on `LOCATION` and 58.1% and 72.3% on Span C, and a cached world build would save at most 7.5% and 16.2% of a chunk; the upload is per device.
_Source: [per-worker startup](../../2026-11/distill-lavapipe-render-time/journal.md#2026-11-22-where-per-worker-startup-goes-920), [the #919 and #915 probes and startup](../../2026-11/distill-lavapipe-render-time/journal.md#2026-11-21-the-919-and-915-probes-and-one-time-startup)._

**Lives in** [`lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md) section 3.

## 2026-11-24: timing noise on Span B (#1018)

From section 3:

**Timing noise.**
`[Bounded Observation]`, Windows `mesa-dist-win 25.2.8`, Span B, one release binary as both variants of `mise run ab` or run back to back: other processes' load slowed the lavapipe loop (8 spinning processes `19.3%`, 16 `75.2%`), and seven runs on a quiet machine still spread `9.6%` unexplained, so `mise run ab` records other load per run, waits for the machine to be at most `10%` busy and runs an untimed warm-up round; the figures and what was ruled out are in [`lavapipe-timing-noise.md`](../../../research/render-perf/lavapipe-timing-noise.md).

**Lives in** [`lavapipe-timing-noise.md`](../../../research/render-perf/lavapipe-timing-noise.md).

## 2026-11-27: the per-vertex prop shape word (#1001)

From section 1's table:

| Change | What it does | Measured cut |
|---|---|---|
| Per-vertex prop shape word (#1001) | A world prop vertex carries its shape word in the second vertex stream (`ApexVertex::prop_shape`, 4 B), so the plane's fragment stage no longer binary-searches the world's prop runs (31,441 on `LOCATION`) for each prop pixel | Measured on `acf55a0`, before the rebase onto the point-and-radius apex stream. Windows lavapipe, one run of 4 interleaved pairs: whole `LOCATION` loop median `-8.3%` (faster in 3 of 4 pairs, so the gate's all-4-pairs clause missed and it landed on the owner's call; the fourth `+1.1%` at the run's highest other load), Span B `-5.9%` (4 of 4); cloud instruction counts on Span B's first 30 and 60 ticks `-4.97%` and `-8.97%` of the whole run, `299.6x` and `618.4x` the base's 3-repeat range; the RTX 4070's whole film `+4.6%` slower (0 of 4); lavapipe peak memory `+24.1` MiB on `LOCATION` ticks 12-120 (on `ce42f628`) |

The note's sources for these figures: [#1001's gates and the owner's call](../../2026-11/1001_prop-shape-shader-search/journal.md#2026-11-27-the-gates-on-the-rebased-change-and-the-owners-call), [#1001's peak memory](../../2026-11/1001_prop-shape-shader-search/journal.md#2026-11-26-stores-and-peak-memory-with-the-per-vertex-shape-word).

**Lives in** [`lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md) section 1.

## 2026-11-28: the frame-streamed world and the un-baked static props (#1093, #1094)

From section 1's table:

| Change | What it does | Measured cut |
|---|---|---|
| Frame-streamed world (#1093, stage C of #999) | The world is no longer uploaded: each frame copies the slices its walk keeps into one growable buffer with one `write_buffer` (`world_stream.rs`, `stream_buffers.rs`), and the baked upload and buffer splitting are gone | No lavapipe cut resolved. On `181fabc9` against `459f46d2`, one run of 4 interleaved pairs at a 15% load bar: whole `LOCATION` loop median `24165` to `24068.5` ms (`-0.4%`, faster in 3 of 4; each side's four runs spread `1.1%` and `2.3%`), under the issue's `+2%` bar; the RTX 4070's `9312` to `10664.4` ms (`+14.5%`, slower in all 4, not traced). Peak memory on `LOCATION` ticks 12-120 `285.6` to `287.4` MiB lower on lavapipe and `16.3` to `17.3` MiB lower on the RTX 4070 (3 of 3 pairs each); stores identical on the seven reference films on both |
| Un-baked static props (#1094, stage D of #999) | The static props that share a mesh (and stand on no ground-dependent split) are kept as a table of placements on shared meshes, and the stream replays the bake's own additions; the glTF export expands the table back | No lavapipe cut resolved. On `a6015622` against its merge base `1a9126c0`, one run of 4 interleaved pairs at the default load bar (other load `4%..5%`): whole `LOCATION` loop median `28056.1` to `28139.6` ms (`+0.3%`, faster in 2 of 4, ranges overlapping), under the issue's `+2%` bar; the RTX 4070's `11065.6` to `11052.7` ms (`-0.1%`, faster in 3 of 4, ranges overlapping), not gating. Peak memory on `LOCATION` ticks 12-120 `464.6` to `466.8` MiB lower on both adapters (3 of 3 pairs each); stores identical on the seven reference films on both; `export-gltf` of `LOCATION` at tick 120 and over ticks 100..=160 byte-identical |

The note's sources for these figures: [#1093's gates](../../2026-11/999_frame-streamed-world/journal.md#2026-11-28-stage-c-the-stream-as-the-only-world-path-loop-memory-and-stores), [#1094's gates](../../2026-11/999_frame-streamed-world/journal.md#2026-11-28-stage-d-the-un-baked-static-props-loop-memory-stores-and-gltf).

**Lives in** [`lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md) section 1.

## 2026-11-29: the changed-chunk stream write and the RTX 4070 stream (#1227)

From section 1's table:

| Change | What it does | Measured cut |
|---|---|---|
| Changed-chunk stream write (#1227) | `StreamBuffers::write` keeps the bytes its buffer holds and writes only the 4 KiB chunks of the packed stream that differ from them, adjacent ones merged | No lavapipe cut resolved, and on the RTX 4070 one resolved only in the probe's own run. On `4ac80005`'s tree, one run of 4 interleaved pairs each: whole `LOCATION` loop median `24393.7` to `24075.9` ms on lavapipe (`-1.3%`, faster in 3 of 4, ranges overlapping), under the issue's `+2%` bar, and `10191.5` to `10007.9` ms on the RTX 4070 (`-1.8%`, 3 of 4, ranges overlapping), not gating; in the probe's own run `10449.4` to `10096.4` ms (`-3.4%`, 4 of 4, ranges disjoint); stores identical on the seven reference films on both |

From section 3:

**The world stream on the RTX 4070 (#1227, probes on `4ac80005`).**
`[Bounded Observation]`, one machine (RTX 4070 Laptop, NVIDIA 621.40, Vulkan), the whole `LOCATION` loop, one probe run of 4 rounds.
Against #1093's base `459f46d2` the loop was still `+13.6%` slower (`9113.6` to `10349.9` ms at the median, slower in all 4 pairs), `1236.3` ms.
The stream's CPU steps took about `1299` ms of a `10504.4` ms loop (`0.157` ms a frame): the `write_buffer` call `923.7` ms, `WorldStream::restage` `315.8` ms and packing the four sections `59.4` ms; the loop streamed `352.9` KiB a frame on average (`130.2` KiB at the median, `3.83` MB at most).
The write call's time grows with the bytes at `2.88` B/ns with no per-call cost (a fit over all `8251` frames, every size band alike), and a second write a frame cost the loop `945.7` ms with `queue.submit` and the readback wait unchanged, so the cost is the call's own CPU copy, not a copy or barrier on the GPU's timeline.
`3702` of the `8251` frames streamed the same bytes as the frame before, and `68.3%` of the streamed bytes lay in 4 KiB chunks that differed from the last frame's at the same offset; writing only those cut `write` from `923.1` to `688.1` ms at the median of the probe's 4-round diff run.
_Source: [where the stream's RTX 4070 time goes](../../2026-11/1227_stream-gpu-time/journal.md#2026-11-29-where-the-streams-rtx-4070-time-goes-and-writing-only-the-chunks-that-changed)._

From Ruled out:

* **A mapped staging ring or double-buffered stream buffers for the RTX 4070 stream (#1227):** not built; the write's per-call cost fits at about zero and its per-byte cost is the copy a ring would still make into the same `MAP_WRITE` memory, and a second write a frame left `queue.submit` and the readback wait unchanged, so no copy-then-barrier stall shows for a second buffer to remove; 256 B chunks were no faster than 4 KiB (`10243.8` against `10096.4` ms); [journal](../../2026-11/1227_stream-gpu-time/journal.md#2026-11-29-where-the-streams-rtx-4070-time-goes-and-writing-only-the-chunks-that-changed).

The note's sources for these figures: [#1227's change](../../2026-11/1227_stream-gpu-time/journal.md#2026-11-29-where-the-streams-rtx-4070-time-goes-and-writing-only-the-chunks-that-changed).

**Lives in** [`lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md) section 1, section 3 and Ruled out.

## 2026-12-01: the modern soft shadow's costlier variants (#1473)

From Ruled out:

* **The modern soft shadow's composite as one pass of 25 taps, or its shadow box widened by an atomic write from every mask fragment (#1473):** on a 60-frame modern `CTRY 400..=459` at 1280x960 in a cloud session the first cost `+45.8%` of the loop and the second `+44.9%` (medians of three and of three interleaved runs), against a median `+5.5%` (pairs `+4.6%` to `+13.3%`, against the branch at `ad98288`) for a two-pass filter over a box each fragment widens only when it extends a bound, read first, and `+7.5%` (pairs `+1.6%` to `+13.7%`) once its mask also marked the casters' pixels and the shadow's footprint, as landed (against the branch at `84dd7d0`, with its FXAA pass); with its atomics never taken, the mask pass of the second cost `4217.1` ms against `5263.4` ms; [journal](../../2026-12/1473_modern-soft-shadows/journal.md#2026-12-01-the-passes-the-pictures-and-what-they-cost).

**Lives in** [`lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md) Ruled out.

## 2026-12-02: an on-disk wgpu pipeline cache (#1658)

From Ruled out:

* **An on-disk wgpu pipeline cache for start-up (#1658):** lavapipe stores nothing in it (a 96-byte file of headers) and `RenderPipelines::build` counts 1.679 G main-thread instructions on a one-tick `CTRY` with and without it (1.685 G on `INTRO`); on the RTX 4070 the driver fills a 359,684-byte cache but a warm run's median equals the uncached one on `CTRY` (0.373 s) and is 0.001 s higher on `INTRO`, while a cold run pays 0.010 to 0.015 s to write it.
  Mesa's shader disk cache is what keeps lavapipe's one-tick `CTRY` at 0.506 s rather than 2.683 s; [journal](../../2026-12/1658_pipeline-cache/journal.md#2026-12-02-an-on-disk-wgpu-pipeline-cache-on-lavapipe-and-the-rtx-4070), which keeps the patch.

**Lives in** [`lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md) Ruled out.

## 2026-12-04: the cost of the modern look's explosions (#1741)

From section 3:

**The modern look's explosions (#1741).**
`[Bounded Observation]`, a cloud session (4 vCPUs), Valgrind counts at 160x120 of `CTRY 840..=900` and `INTRO 2700..=2760`: with `--explosions` on, `FilmScene::frame_spanned` and the particles take about 1.0 M instructions a frame more on CTRY and 3.9 M more on INTRO, averaged over the span, than `742b4ce` without them.
Over the 61 ticks, INTRO's extra is mostly gathering the solids near each blast (`blast_solids`, 135.9 M) and sampling the ground grid (47.0 M), and CTRY's the particles (31.7 M) and the ground grid (27.1 M); the age track is built once a scene (11.9 M on INTRO).
The three binaries' wall-clock loops scattered 493 to 674 ms with no order, so no wall-clock cost resolves at that size; Mode 13h renders build no blast.
_Source: [particle explosions in production](../../2026-12/1741_modern-particles-production/journal.md#2026-12-04-particle-explosions-in-production)._

**Lives in** [`lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md) section 3.

## 2026-12-05: a quarter-resolution first bloom level (#1791)

From section 1's table:

| Change | What it does | Measured cut |
|---|---|---|
| Quarter-resolution first bloom level (#1791) | The modern look's bloom chain downsamples the scene to a quarter, not a half, into its first level (`BLOOM_FIRST_DIVISOR`), so at 320x200 it runs 80x50 and 40x25 and skips the 160x100 level's two passes; a last level at most 64 rows tall in place of 32 saved nothing that resolved | `[Bounded Observation]`, a 4-vCPU cloud session at load average 22 to 37 from other agents: bloom's added loop over 60 frames, medians of 4 interleaved rounds against `--no-bloom`, INTRO `2500..=2559` 214.8 to 96.9 ms and CTRY `840..=899` 190.5 to 66.5 ms, lower in 4 of 4 rounds on both, bloom-on ranges overlapping on INTRO and disjoint on CTRY; of 14 rounds of `main` against the branch, INTRO 253.4 to 104.4 ms (added cost lower in 11 of 14) and CTRY 290.2 to 220.4 ms (8 of 14), ranges overlapping on both, so no cut is confirmed on either film. Mode 13h builds no bloom pass. _Source: [journal](../../2026-12/1791_bloom-reduced-res/journal.md#2026-12-05-a-quarter-resolution-first-bloom-level)_ |

**Lives in** [`lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md) section 1.

## 2026-12-05: explosions against cels on the RTX 4070 (#1748)

From section 3:

On the RTX 4070 (NVIDIA 621.40, `811daa1a`), `INTRO 2700..=2760` at 1280x960 with `--bloom` and video, `[Bounded Observation]`, one machine, 4 rounds: the loop took 748.1 ms at the median with `--explosions textured-facets` and 731.6 ms with `cels`, +16.5 ms (+2.3%, about 0.27 ms a frame), slower in 3 of 4 rounds; each variant's rounds spread 28.6 to 40.2 ms and their ranges overlap, so 4 rounds do not separate the cost from the spread between rounds.
_Source: [explosions against cels on the RTX 4070](../../2026-12/1748_gpu-particle-timing/journal.md#2026-12-05-explosions-against-cels-on-the-rtx-4070)._

**Lives in** [`lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md) section 3.
