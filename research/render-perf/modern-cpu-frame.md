---
summary: "Modern-look CPU frame time (#3739): the scenery walk and the world stream lead, in the browser its chunk comparison until #3744; instancing is a few percent."
sidebar_label: "Modern-look CPU frame"
---
# Render Perf: CPU Time of a Modern-Look Frame

* **Scope**: where the CPU time of preparing and encoding a modern-look frame goes on `POLICE`, `LOCATION` and `SZ3`, on the open models at 1280x960 natively and in the web player.
* **Sources**: one cloud session on 2026-12-27 (4 vCPUs), `main` at `f8dd37b` except section 4's ground ranks, impact dust, walk and ground cache, which name their own builds; native runs use wgpu's noop backend, the web player runs cloud Chromium on SwiftShader at 96x72.
* **Evidence tier**: `[Bounded Observation]` throughout; each figure holds for that tree and machine.

## 1. Method and limits

The native build carries scratch timers, and the web player is profiled by sampling; the commands are in the journal entry below.
A native part's share is its median of five interleaved rounds over the sum of `scene_frame`, `prepare`, the encoding passes, `finish` and `submit`.
A web share is over the page's frame callback.

* The noop backend leaves out the driver, and the native build leaves out JavaScript bindings.
* The laptop's unthrottled POLICE profile spent 27.90 ms per frame inside `writeBuffer` on Radeon 610M and 1.39 ms on RTX 4070.
  Serialization reduced the Radeon page's measured `writeBuffer` calls from 16.00 to 1.01 ms per frame in its initial control runs.
  The laptop profiles therefore include time the browser can spend waiting for the queue.
  [Laptop GPU-process study](modern-gpu-frame.md#chrome-gpu-process-tasks).
* The web canvas is 96x72, which changes the pixels drawn and the outline brush stamps but not the level-of-detail or outline cuts; compare shares between the two builds, not totals.
* No decision here rests on the software renderer's drawing time.
* The cloud percentages describe their original workload.
  At the later laptop revision on RTX 4070, `writeBuffer` and `WorldInstances::partition` were the largest named functions by sampled self time on POLICE and LOCATION 1300.
  `writeBuffer` took 1.39 and 2.15 ms per frame, and `partition` took 0.44 and 0.95 ms respectively.

_Source: [Chrome GPU-process tasks and queue waits](../../work/2026-12/3738_modern-gpu-frame/journal.md#2026-12-29-chrome-gpu-process-tasks-and-queue-waits)._

_Source: [CPU time of a modern-look frame](../../work/2026-12/3739_modern-cpu-frame-prep/journal.md#2026-12-27-cpu-time-of-a-modern-look-frame-native-and-in-the-web-player)._

## 2. Native, ms a frame (share)

Standard quality. POLICE ticks 0–499 every 10th, LOCATION 1300–1399 and 2350–2449 and SZ3 5500–5599, 6180–6279 and 400–499 every 4th.
The tree predates [#3684](https://github.com/neilsh/stunt-reel/issues/3684)'s fix, which lowers SZ3 400's actor figure (section 4).

| Part | POLICE | LOC 1300 | LOC 2350 | SZ3 5500 | SZ3 6180 | SZ3 400 |
|---|--:|--:|--:|--:|--:|--:|
| total | 13.9 | 29.1 | 25.2 | 18.5 | 5.6 | 29.1 |
| `prepare` | 10.9 | 24.5 | 19.4 | 11.9 | 3.3 | 24.4 |
| scenery walk | 4.37 (32%) | 12.68 (44%) | 7.29 (29%) | 7.20 (39%) | 0.71 (13%) | 9.20 (32%) |
| actors and sprites | 2.08 (15%) | 3.13 (11%) | 0.01 | 0.04 | 1.10 (20%) | 7.73 (27%) |
| restage the stream | 2.04 (15%) | 3.81 (13%) | 5.59 (22%) | 2.40 (13%) | 0.71 (13%) | 3.67 (13%) |
| pack, compare, write | 1.70 (12%) | 3.44 (12%) | 5.49 (22%) | 1.42 (8%) | 0.50 (9%) | 2.83 (10%) |
| `scene_frame` | 1.22 (9%) | 1.63 (6%) | 1.57 (6%) | 5.16 (28%) | 1.61 (29%) | 1.84 (6%) |
| instance partition | 0.55 (4%) | 1.15 (4%) | 0.71 (3%) | 0.65 (4%) | 0.08 (1%) | 0.75 (3%) |
| instance upload | 0.04 | 0.10 | 0.07 | 0.06 | 0.03 | 0.07 |
| main pass encoding | 0.35 (2%) | 0.60 (2%) | 0.99 (4%) | 0.47 (3%) | 0.17 (3%) | 0.62 (2%) |
| `finish` | 0.53 (4%) | 0.93 (3%) | 1.41 (6%) | 0.74 (4%) | 0.30 (5%) | 1.07 (4%) |
| `submit` | 0.74 (5%) | 1.39 (5%) | 1.66 (7%) | 0.08 | 0.20 (3%) | 0.97 (3%) |

The lowest and highest of the five rounds, in ms, `prepare` at both qualities and the parts at Standard:

| `prepare` or part | POLICE | LOC 1300 | LOC 2350 | SZ3 5500 | SZ3 6180 | SZ3 400 |
|---|--:|--:|--:|--:|--:|--:|
| `prepare`, Standard | 9.9–11.8 | 23.8–25.9 | 17.2–20.0 | 11.1–12.7 | 2.9–3.6 | 23.0–26.1 |
| `prepare`, High | 9.1–10.7 | 22.7–30.1 | 16.6–18.2 | 11.8–12.7 | 3.2–3.6 | 22.8–35.2 |
| scenery walk | 3.81–4.86 | 12.09–13.58 | 6.52–7.57 | 6.66–7.53 | 0.65–0.88 | 8.88–9.88 |
| actors and sprites | 1.89–2.21 | 3.06–3.25 | 0.01–0.01 | 0.04–0.04 | 0.97–1.22 | 7.38–8.30 |
| restage the stream | 1.88–2.29 | 3.78–3.94 | 5.06–5.76 | 2.27–2.65 | 0.61–0.78 | 3.29–3.95 |
| pack, compare, write | 1.56–1.92 | 3.35–3.71 | 4.74–5.64 | 1.35–1.53 | 0.49–0.59 | 2.54–2.93 |
| `scene_frame` | 1.16–1.28 | 1.56–1.69 | 1.34–1.61 | 4.73–5.59 | 1.43–1.83 | 1.63–1.93 |

At High the walk led where it did at Standard, and on both LOCATION spans restage and stream write were level within the rounds' spread; High adds sun-map encoding (0.77–1.66 ms, 4–7%, on the spans with sun), occlusion encoding (0.15–0.31 ms) and `cull_casters` (up to 0.28 ms).

* **The walk** runs twice a frame, backward for the base slices and forward for ground and decals; on LOCATION 1300 each pass visits 53,059 nodes and rejects 445 by frustum and 16,433 by level of detail, and takes 7.6 and 5.1 ms.
* **The stream** was mostly ground before [#3745](https://github.com/neilsh/stunt-reel/issues/3745) (section 4): 80–99% of the 1.6–12.5 MB staged a frame.
  Stepping every tick, which is nearer what a player does, wrote 0.0009–10.0 MB a frame, less on every span than the steps above (0.004–11.9 MB).
* **A frame where nothing moves** (one tick drawn 30 times) still cost 5.9–26.9 ms of `prepare` with 0 bytes written (five of the six spans; SZ3 6180 was not held).
* **Instances**: 19–390 KB a frame.
* **Steadiness**: LOCATION is steady from tick to tick; POLICE is uneven (median 7.0, mean 11.6, maximum 26.2 ms of `prepare`); SZ3 5500–5599 is two spans in one, so its column is a mix: stepping every tick, ticks to 5547 took a mean 25.5 ms of `prepare` and 1.7 ms of `scene_frame` a frame, and from 5548 0.3 and 7.8 ms.
  Its `scene_frame` share comes from the second half, which the web runs (ticks 5500–5507) did not cover.

_Source: [CPU time of a modern-look frame](../../work/2026-12/3739_modern-cpu-frame-prep/journal.md#2026-12-27-cpu-time-of-a-modern-look-frame-native-and-in-the-web-player)._

## 3. Web player, ms a frame (share of the frame callback)

Standard quality, three runs each on the first three columns (median), one on the last two.
`dirty_runs` comes from the runs that stop it being inlined; the two SZ3 columns on the right ran only that way.

| Part | POLICE 10–29 | LOC 1300–1307 | SZ3 400–407 | SZ3 5500–5507 | SZ3 6180–6187 |
|---|--:|--:|--:|--:|--:|
| frame callback | 26.3 | 32.3 | 26.7 | 38.3 | 12.7 |
| scenery walk | 7.20 (27%) | 11.17 (35%) | 4.68 (18%) | 13.12 (34%) | 4.91 (39%) |
| pack, compare, write | 7.75 (29%) | 6.50 (20%) | 4.90 (18%) | 11.61 (30%) | 1.49 (12%) |
| of which `dirty_runs` | 6.16 (23%) | 3.75 (12%) | 3.44 (13%) | 9.26 (24%) | 0.09 (1%) |
| restage the stream | 4.56 (17%) | 5.12 (16%) | 3.05 (11%) | 6.27 (16%) | 1.57 (12%) |
| outlining decoded actors | 0.01 | 0.00 | 5.54 (21%) | 0.00 | 0.00 |
| `scene_frame` | 1.58 (6%) | 2.57 (8%) | 2.37 (9%) | 1.91 (5%) | 2.17 (17%) |
| of which ground ranks | 1.42 (5%) | 2.42 (7%) | 2.11 (8%) | 1.73 (5%) | 1.87 (15%) |
| instance partition | 1.24 (5%) | 1.69 (5%) | 0.67 (3%) | 2.01 (5%) | 0.71 (6%) |
| recording the draws | 1.14 (4%) | 1.44 (4%) | 1.01 (4%) | 1.72 (5%) | 0.68 (5%) |
| `writeBuffer` | 1.03 (4%) | 2.13 (7%) | 2.17 (8%) | 0.45 (1%) | 0.92 (7%) |

`dirty_runs` shares are over that run's own callback (27.1, 30.4, 25.7, 38.3 and 12.7 ms).
On the first three spans a frame made 1,600–2,800 `setPipeline` calls (median per span) and about twice as many `setVertexBuffer` calls; `finish` and `submit` took 0.12 ms or less in every run.

_Source: [CPU time of a modern-look frame](../../work/2026-12/3739_modern-cpu-frame-prep/journal.md#2026-12-27-cpu-time-of-a-modern-look-frame-native-and-in-the-web-player)._

## 4. Verdicts

A part taking 10% or more of a film's frame, with a change that could halve it, has an issue.

| Part | Issue |
|---|---|
| comparing the stream in wasm | [#3744](https://github.com/neilsh/stunt-reel/issues/3744) |
| restaging the ground | [#3745](https://github.com/neilsh/stunt-reel/issues/3745) |
| walking the tree, and redoing it on still frames | [#3746](https://github.com/neilsh/stunt-reel/issues/3746) |
| building the scene on SZ3, where the web player spent 15% ranking the ground patches on ticks 6180–6187 | [#3747](https://github.com/neilsh/stunt-reel/issues/3747) |

The figures in sections 2 and 3 are without the fixes below. Outlining actors whose wheels turn was [#3684](https://github.com/neilsh/stunt-reel/issues/3684): with its fix applied, SZ3 400 spent 0.13 instead of 4.79 ms a frame outlining.

**Ranking the ground patches** ([#3747](https://github.com/neilsh/stunt-reel/issues/3747)) visited every step of the scenery walk each frame, 83,501 on POLICE and about 124,000 on LOCATION and SZ3, to sort 158 patches whose paths use 159 of them.
Keeping those steps, and each of their 52 eye-dependent splits once, took it from 0.76–1.16 to 0.008–0.026 ms a frame natively, with the same ranks on all 200 ticks timed.
The old ranking was 94–98% of `scene_frame` on POLICE 0–499, LOCATION 1300–1399 and SZ3 5501–5547 and 6180–6279.
It was 22% on SZ3 5549–5599, where impact dust, on screen from tick 5548, took 4.0 ms a frame, 2.7 of it finding the ground's colour (filed as [#3759](https://github.com/neilsh/stunt-reel/issues/3759)).
These figures are of `6e3e3ec` against the fix with timers, in the same kind of container, at 320x240 on the software renderer, with no frame drawn.
The web player has not been timed again.

_Source: [ground ranks from the steps they use](../../work/2026-12/3747_ground-order-ranks/journal.md#2026-12-27-ground-ranks-from-the-steps-they-use)._

**Impact dust** ([#3759](https://github.com/neilsh/stunt-reel/issues/3759)) searched the prop triangles lying on the ground one by one for its colour, and read every placement for its solids, on each frame with dust up.
A plan grid over the triangles and a table of the placements' bounds took `impact_draws` from 2.87 to 0.19 ms a frame with dust up, after the first such frame, on SZ3 ticks 5500–5599 (modern look, 320x240, median of five rounds).
The colours and placement records matched the old search on those ticks and on ticks 0–1399 of `CTRY` and `INTRO`.
The grid takes 37–38 ms to build on SZ3: at load when dust or blasts are on, otherwise on the first colour lookup (an explosion, an impact, or the flight model's water test).
These figures are of `b7c999b` against the fix with timers, in a cloud container, with no frame drawn; the web player has not been timed.

_Source: [impact dust with indexes](../../work/2026-12/3759_impact-dust-cost/journal.md#2026-12-28-impact-dust-with-an-indexed-ground-cover-and-placement-bounds)._

**Walking the scenery tree and reusing unchanged frames** ([#3746](https://github.com/neilsh/stunt-reel/issues/3746)) replaces the two-pass walk on the static world with a flat forward-DFS pre-order `WalkPlan` (40-byte nodes, no per-node child `Vec` indirection or `GROUND_NODE` string compare, `Always` fast-path, hoisted six-plane `Frustum` with an `Inside` subtree short-circuit guarded by ancestor-box containment) and caches post-stream world slices and walk metadata on `StreamedWorld` across unchanged frames.
Against `main` at `e2b1387` (five interleaved rounds in a 4-vCPU cloud container, noop backend, 1280x960, open models, Standard), the walk fell from 3.73 to 0.48 ms a frame on `POLICE` 0–499, 12.69 to 1.22 on `LOCATION` 1300–1399, 7.07 to 0.91 on `LOCATION` 2350–2449, 0.67 to 0.12 on `SZ3` 6180–6279 and 0.94 to 0.18 on `INTRO` 2500–2529, and `prepare` fell by 12–51% on them.
On `SZ3` 5500–5599 and 400–499 the branch walked on 1 of 24 frames and reused the last walk on the rest, so `prepare` fell by 98.9% and 80.5%.
Holding one tick for 30 frames did no walk after the first frame on the six `POLICE`, `LOCATION` and `SZ3` ticks tried, and `prepare` fell from 5.3–24.8 ms to 0.08–0.87 ms.
Modern-look pages at 640x480 on lavapipe matched `main`'s on every tick of the seven moving spans.
In the Mode 13h `icount` spans the four store hashes matched `a9eb5af`'s.
The web player has not been timed again.

_Source: [all the spans, five rounds](../../work/2026-12/3746_single-scenery-walk/journal.md#2026-12-28-all-of-3739s-spans-five-rounds-against-current-main-3746) and, for the store hashes, [single-pass WalkPlan and unchanged-frame world cache](../../work/2026-12/3746_single-scenery-walk/journal.md#2026-12-27-single-pass-walkplan-and-unchanged-frame-world-cache-3746)._

**Keeping the ground on the device** ([#3745](https://github.com/neilsh/stunt-reel/issues/3745)) copies a ground slice there the first time a frame draws it, and later frames draw it from there ([ADR 0060](../../docs/adr/0060-the-static-world-is-streamed-each-frame-not-uploaded.md)).
Against `main` at `f9eea69` (five interleaved rounds, noop backend, 1280x960, open models, Standard), restage plus stream write, per restaged frame and leaving out each run's first (which creates and fills the cache), fell from 3.63 to 0.42 ms on `POLICE` 0–499, 7.67 to 0.93 on `LOCATION` 1300–1399, 11.50 to 0.52 on `LOCATION` 2350–2449 and 1.29 to 0.16 on `SZ3` 6180–6279, and from 0.14 to 0.05 and 20.75 to 4.84 on `SZ3` 5500–5599 and 400–499, each of which restaged only one frame a round after its first.
The cache holds at most 64 MiB; played tick by tick, `LOCATION` 0–6500 filled it and emptied it once, and `SZ3` 0–9800 reached 60.9 MB.
Whole-frame time on lavapipe on `POLICE` did not move beyond the runs' spread.
The web player and a real GPU have not been timed.

_Source: [the ground kept on the device](../../work/2026-12/3745_cache-ground/journal.md#2026-12-28-the-ground-kept-on-the-device-3745)._

## 5. Memory the instanced outlines read

The open-shape world's segment buffer is 40,428,872 bytes.
A frame's drawn groups name 0.9–4.5 MB of distinct segments, while its quads times 88 bytes, if each quad read its segment once, come to 2.8–42 MB.
Copies of a mesh share segments, so the memory touched is nearer the first.
The later GPU study measured the marginal cost of suppressing instanced outlines, including the pixels those draws would have covered. [Main-pass draw groups](modern-gpu-frame.md#main-pass-draw-groups).

_Source: [CPU time of a modern-look frame](../../work/2026-12/3739_modern-cpu-frame-prep/journal.md#2026-12-27-cpu-time-of-a-modern-look-frame-native-and-in-the-web-player)._

## Ruled out

### Instance upload and caster culling

Uploading instances took a median 0.11 ms a frame or less and `cull_casters` a median 0.28 ms or less, about 1% of a frame ([journal](../../work/2026-12/3739_modern-cpu-frame-prep/journal.md#2026-12-27-cpu-time-of-a-modern-look-frame-native-and-in-the-web-player)).

### Encoding the ground and world decals

`paint_ground` took a median 0.82 ms or less (3%) and the world decal loop 0.02 ms or less natively, and recording all draws in the web player 4–5% ([journal](../../work/2026-12/3739_modern-cpu-frame-prep/journal.md#2026-12-27-cpu-time-of-a-modern-look-frame-native-and-in-the-web-player)).

## Open questions

1. **Batching modern fills, then outlines.**
   It is not promoted: the page records the draws in 4–5% of its callback.
   The laptop trace measured elapsed GPU-process tasks, including waits.
   The outline control suppressed draws and left their state-setting calls in place, so the saving from changing the calls remains open. [Chrome GPU-process tasks](modern-gpu-frame.md#chrome-gpu-process-tasks).
2. **The rest of the actor work** (natively 1.4–3.8 ms a frame on the four spans timed with #3684's fix): no change that would halve it was identified.
3. **`partition`, and GPU-side culling with `draw_indexed_indirect` and persistent instance records**: `partition` is 1–4% natively and 3–6% in the web player, on either side of the 5% line.
   With upload and caster culling, those ideas would remove at most about 7% of a measured frame's CPU time, under the 10% an issue takes, so none is filed.
4. **`finish`, `submit` and `writeBuffer`**: up to 6%, 7% and 13% natively on the noop backend.
   The laptop grid recorded page calls on both GPUs and found substantial `writeBuffer` time in the unthrottled Radeon POLICE callback.
   The intrinsic API cost and queue waiting remain unseparated. [Untimestamped wall time](modern-gpu-frame.md#untimestamped-wall-time).
5. **Comparing the stream (`dirty_runs`)**: 12–24% of the callback on four of five web spans, but 0.6–3.2% natively.
   #3744 cut the web cost ([`wasm-stream-compare.md`](wasm-stream-compare.md)), so section 3's frame callbacks, its `dirty_runs` and stream write figures and every share of those callbacks predate it; the native side needs nothing on these figures.
6. **`rewrite_vertices`**: 7–8% of the callback on web SZ3 400, about 2–3% on POLICE and LOCATION.
7. **Sun-map encoding at High**: 4–7% natively; the web player was not profiled at High.
8. **Compact segment storage** for instanced outlines still needs a same-coverage comparison to isolate memory cost. [Main-pass draw groups](modern-gpu-frame.md#main-pass-draw-groups).
