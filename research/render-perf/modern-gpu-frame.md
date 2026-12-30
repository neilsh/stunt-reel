---
summary: "Modern-look frame timing on the Radeon 610M and RTX 4070, with separate Chrome WebGPU render-pass timings and CPU queue-pacing controls."
sidebar_label: "Modern-look GPU frame"
---

# Render Perf: GPU Time of a Modern-Look Frame

## Method

`[Bounded Observation]` These measurements cover one Windows laptop at player build `4889c48ba`.
Chrome renders the films with the open models at 1280×960 and seeks while paused.
Each timing run warms the scene with the same 100 ticks it then measures.
The two adapters are the Radeon 610M (`0x164e`) and RTX 4070 Laptop GPU (`0x2860`).

The GPU runs use a WebGPU timestamp at the beginning and end of every render pass and wait for submission to complete each frame.
The span runs from the earliest to the latest timestamp.
The union counts overlapping pass intervals once.
The difference captures time between render-pass timestamps, including any work Chrome executes in that interval and gaps between submissions.
The span excludes work before the first timestamp and after the last one.

The CPU runs measure the page callback and elapsed time without timestamp queries.
The callback includes WebGPU calls that can block behind earlier work.
The control with `--serial` waits after each frame, while the unthrottled run waits at the end of each sample pass.
Chrome trace thread time is elapsed time in tasks, including waits.
These measures can overlap.

_Source: [POLICE WebGPU smoke and controls](../../work/2026-12/3738_modern-gpu-frame/journal.md#2026-12-29-police-webgpu-smoke-and-controls)._

## POLICE smoke and pacing controls

`[Bounded Observation]` The initial Standard smoke used ticks `0:500:5`.
Each adapter reported 100 frames with hardware timestamps and zero uncaptured WebGPU errors.

In separate untimestamped runs the Radeon callback averaged 28.82 ms unthrottled and 5.00 ms with serialization.
Its `writeBuffer` calls averaged 16.00 ms unthrottled and 1.01 ms with serialization.
The RTX callback averaged 4.37 ms unthrottled and 4.83 ms with serialization.
The matching elapsed times were 39.70 and 45.35 ms on the Radeon and 5.32 and 11.54 ms on the RTX.

_Source: [POLICE WebGPU smoke and controls](../../work/2026-12/3738_modern-gpu-frame/journal.md#2026-12-29-police-webgpu-smoke-and-controls)._

## GPU pass grid

`[Bounded Observation]` The two rounds cover POLICE, LOCATION at 1300 and 2350, BALLOON and SZ3 at Standard and High with film sun and dusk.
These POLICE film-sun figures are means in ms/frame, with round one followed by round two.
The journal's CSV includes the dusk cases and every measured pass, including credits.

### Radeon 610M

| Bucket | Standard | High |
|---|---:|---:|
| Timestamped wall | 44.09 / 45.16 | 48.69 / 49.89 |
| Page callback | 4.12 / 4.43 | 3.68 / 3.80 |
| GPU timestamp span | 34.44 / 35.16 | 39.60 / 38.47 |
| GPU pass union | 34.04 / 34.71 | 38.49 / 37.16 |
| Between-pass gap | 0.40 / 0.45 | 1.11 / 1.31 |
| Main pass | 28.81 / 29.37 | 36.46 / 35.18 |
| Sun maps | — | 0.21 / 0.19 |
| Soft shadows | 3.42 / 3.43 | — |
| Lamps | 0.15 / 0.18 | 0.17 / 0.15 |
| Ink depth | 0.01 / 0.01 | 0.01 / 0.01 |
| Bloom | 0.27 / 0.32 | 0.28 / 0.26 |
| Final composite | 1.21 / 1.22 | 1.21 / 1.19 |

### RTX 4070 Laptop GPU

| Bucket | Standard | High |
|---|---:|---:|
| Timestamped wall | 9.42 / 10.10 | 9.68 / 12.54 |
| Page callback | 3.55 / 3.88 | 3.56 / 4.09 |
| GPU timestamp span | 2.39 / 2.66 | 2.37 / 2.36 |
| GPU pass union | 2.39 / 2.65 | 2.32 / 2.31 |
| Between-pass gap | 0.01 / 0.01 | 0.05 / 0.05 |
| Main pass | 1.42 / 1.59 | 2.15 / 2.15 |
| Sun maps | — | 0.01 / 0.01 |
| Soft shadows | 0.85 / 0.93 | — |
| Lamps | 0.04 / 0.04 | 0.05 / 0.04 |
| Ink depth | <0.01 / <0.01 | <0.01 / <0.01 |
| Bloom | 0.03 / 0.04 | 0.04 / 0.04 |
| Final composite | 0.04 / 0.05 | 0.06 / 0.06 |

In POLICE Standard, the Radeon elapsed time outside the main pass was 15.28 and 15.79 ms across the two rounds.
Subtracting the main pass from the GPU timestamp span leaves 5.63 and 5.79 ms on Radeon.
The same calculation gives 0.98 and 1.07 ms on RTX, against 8.00 and 8.50 ms of wall time outside the main pass.
The elapsed time outside the timestamp span includes page work, Chrome GPU-process work, pacing and work before the first or after the last timestamp.
The measurements leave its full attribution open.

The Radeon Standard LOCATION 2350 dusk runs spent 4.96 and 4.34 ms in the lamp passes.
Adding the increased between-pass gap over the film-sun controls yields a ceiling of about 9% and 8% of the respective wall times. [Lamp draw-list prototype](https://github.com/neilsh/stunt-reel/issues/3881).
The repeated POLICE Standard soft-shadow bucket has its own [mask prototype](https://github.com/neilsh/stunt-reel/issues/3882).

_Source: [Standard and High GPU pass grid](../../work/2026-12/3738_modern-gpu-frame/journal.md#2026-12-29-standard-and-high-gpu-pass-grid)._

## Chrome GPU-process tasks

`[Bounded Observation]` On the Radeon, `CrGpuMain` spent 66.14 ms per frame in tasks in the 74.96 ms unthrottled POLICE trace.
In the serial trace that dropped to 4.37 ms of tasks in 100.50 ms of wall time.
The separate untimestamped serial control next to the trace spent 96.63 ms per frame waiting for queue completion.
The RTX's unthrottled and serial traces gave 8.96 and 13.01 ms of `CrGpuMain` tasks in 9.38 and 21.85 ms of wall time.
The explicit queue wait accounts for most of the elapsed time in the Radeon serial control.
The Radeon LOCATION 1300 serial control likewise spent 65.97 of 73.16 ms per frame waiting for queue completion.
The unthrottled browser task intervals overlap page work and contain an unknown amount of waiting.
The unthrottled POLICE CPU profiles measured 27.90 ms per frame of self time in `writeBuffer` on Radeon and 1.39 ms on RTX.

_Source: [Chrome GPU-process tasks and queue waits](../../work/2026-12/3738_modern-gpu-frame/journal.md#2026-12-29-chrome-gpu-process-tasks-and-queue-waits)._

## Untimestamped wall time

`[Bounded Observation]` The two unthrottled CPU-grid rounds on POLICE Standard gave 34.71 and 34.67 ms wall on Radeon, of which 25.17 and 25.10 ms was the page callback.
The corresponding RTX wall means were 5.79 and 5.32 ms, with callbacks of 4.72 and 4.24 ms.
The Radeon spent 17.21 and 17.12 ms in `writeBuffer` calls and a further 6.71 and 6.79 ms per measured frame draining the queue at the end of each 100-tick pass.
The RTX had 0.97 and 0.94 ms in `writeBuffer` and 0.09 and 0.08 ms in the tail drain.
The lower unthrottled wall measurements are consistent with page and GPU work overlapping and with the serial submission fences adding elapsed time.

_Source: [Untimestamped CPU and wall grid](../../work/2026-12/3738_modern-gpu-frame/journal.md#2026-12-29-untimestamped-cpu-and-wall-grid)._

## High with ambient occlusion

`[Bounded Observation]` The alternate High build enables ambient occlusion.
On the Radeon, the depth pass took 1.49–2.51 ms on POLICE and 7.45–14.22 ms on LOCATION at tick 1300.
On the RTX it took 0.15–0.16 ms on POLICE and 0.50–0.51 ms on LOCATION.
The Radeon LOCATION dusk wall means were 145.36 and 227.53 ms across the two rounds.

_Source: [High with ambient occlusion](../../work/2026-12/3738_modern-gpu-frame/journal.md#2026-12-29-high-with-ambient-occlusion)._

## LOCATION frame pacing on Radeon

`[Bounded Observation]` Across three rounds at LOCATION ticks `2700:2800:1`, unthrottled p50 was 2.0–2.8 ms and p95 was 54.4–160.2 ms.
The end-of-pass GPU drain cost 31.0–87.8 ms per frame when spread over the preceding 100 seeks.
The p95-to-p50 ratio was at most 1.6 with serial waits or Chrome throttling.
Pacing tightened the interval distribution relative to its median, with some paced p95 readings higher in absolute milliseconds.
The largest single interval in the unthrottled runs was 500.7 ms.
The largest p95 with any pacing was 165.7 ms.

_Source: [LOCATION frame pacing on Radeon](../../work/2026-12/3738_modern-gpu-frame/journal.md#2026-12-29-location-frame-pacing-on-radeon)._

## Main-pass draw groups

`[Bounded Observation]` Skipping draws at Standard with film sun gave the following main-pass reductions in ms against adjacent unskipped controls.

| Outline group | POLICE Radeon | POLICE RTX | LOCATION Radeon | LOCATION RTX |
|---|---:|---:|---:|---:|
| Ground | 6.22 | 0.38 | 8.07 | 0.93 |
| Streamed | 0.61 | −0.15 | 0.10 | 0.05 |
| Instanced | 5.12 | 0.05 | 23.00 | 0.68 |

Skips expose previously hidden draws, so the deltas need not add up to the main pass.
Skipping flat ground also exposes the sky.
The compact-segment ceiling includes the pixels removed by the instanced-outline skip.
The other groups and their suppressed draw counts are in the journal CSV.

_Source: [Main-pass draw skips and shader rewrites](../../work/2026-12/3738_modern-gpu-frame/journal.md#2026-12-30-main-pass-draw-skips-and-shader-rewrites)._

## Ruled out

1. **Opaque-fill rewrite as a 5% saving in these tests.** Its largest main-pass reduction was 2.77% of wall on Radeon LOCATION.
2. **Standard shader specialization as a 5% saving in these tests.** Its largest positive reading was 1.13% of wall on Radeon POLICE, and both LOCATION variants regressed in the first round.

_Source: [Main-pass draw skips and shader rewrites](../../work/2026-12/3738_modern-gpu-frame/journal.md#2026-12-30-main-pass-draw-skips-and-shader-rewrites)._

## Open questions

1. Measure the net benefit of shared opaque depth against High + AO on LOCATION. The existing occlusion depth and ink depth form a ceiling before paying for the new pass. [#3883](https://github.com/neilsh/stunt-reel/issues/3883).
2. Isolate compact-segment and fills-then-edges savings while preserving pixel coverage. The skip controls leave pipeline calls in place and alter pixel coverage. Screen-space outlines stay with [#3600](https://github.com/neilsh/stunt-reel/issues/3600).
3. Explain the older Radeon 390–700 ms p95 and resolve the remaining host-side time outside GPU timestamps. The pacing controls characterize the current build and the trace includes overlapping task time.
