---
summary: "Lamp light on a laptop (#2489, #3881): about 1 ms or less on RTX 4070; a dedicated lamp draw list saved 0.43 ms of Radeon lamp passes and missed the 5% wall bar."
sidebar_label: "Lamp light frame time"
---
# Render Perf: Lamp Light Frame Time on a Laptop's GPUs

* **Scope**: what the modern look's lamp light adds to a frame, against the soft pools (`--no-lamp-lights`), on one Windows laptop.
* **Sources**: `#2489`, one session on 2026-12-25 at `0e04263`, on open models.
  * **Evidence tier**: `[Bounded Observation]` throughout; each figure holds for that tree, machine and run.

## 1. Chrome (WebGPU)

`[Bounded Observation]`: canvas 1280×960, seek-driven with the frame-rate limit off, mean ms per frame over one round of 3 passes of 100 ticks, LAND from tick 1000 and LOCATION from tick 2700.
"Modern Standard" is the web player's Modern look at Standard quality; "Low" is its Modern, no cel shading look at Low quality.
Quality High was not measured.
Each cell is one round, so no gap between on and off has a measured run-to-run spread; the 610M's gaps are single readings, and one of its day cells read 1.7 ms slower with lamp light off.

| Film, time, setting | RTX 4070, on / off | Radeon 610M, on / off |
|---|---|---|
| LAND night, Modern Standard | 6.2 / 5.2 | 116 / 112 |
| LAND night, Low | 3.0 / 2.6 | 105 / 88 |
| LOCATION night, Modern Standard | 6.5 / 5.9 | 168 / 165 |
| LOCATION night, Low | 6.4 / 5.7 | 134 / 127 |
| LAND day, Modern Standard | 2.8 / 2.7 | 96 / 95 |
| LAND day, Low | 2.6 / 2.5 | 65 / 67 |
| LOCATION day, Modern Standard | 6.3 / 6.7 | 142 / 141 |
| LOCATION day, Low | 6.4 / 6.3 | 115 / 113 |

Chrome used the Radeon 610M by default there, though the player asks for the high-performance GPU: its console said Windows Chrome ignores `powerPreference` ([crbug 369219127](https://crbug.com/369219127)).
The 4070 cells were forced by a launch flag.

_Source: [2026-12-25: lamp light costs on a laptop's two GPUs](../../work/2026-12/2489_lamp-light-default/journal.md#2026-12-25-lamp-light-costs-on-a-laptops-two-gpus)._

## 2. Native, RTX 4070

`[Bounded Observation]`: 300 ticks as headless 1280×960 stills, at night and by day, with the default finishes and with antialiasing, bloom and cel shading off.
The latter is not the web player's Low quality, which also turns detail off.
The medians of five rounds run from 25.8 to 32.5 ms a frame, the PNG write included.
A cell's medians with lamp light on and off differ by at most 1.6 ms, while its rounds spread by 11.8 ms or more (the first two ran much slower), so no cost is resolved.

_Source: [2026-12-25: lamp light costs on a laptop's two GPUs](../../work/2026-12/2489_lamp-light-default/journal.md#2026-12-25-lamp-light-costs-on-a-laptops-two-gpus)._

## 3. Dedicated lamp draw list

`[Bounded Observation]`: On `02e24ac98`, a prototype built a per-frame lamp draw list from the ground, base and decal slices that hold an `OP_DOT` lamp corner, instead of walking every slice in the lamp passes (`renderer::lamps` and `SceneRenderer::draw_lamp_glow`); the shaders and summed-light scene copy were unchanged.
On LOCATION `2350:2450:1`, Standard, open models, Modern look, Radeon 610M, `--mode cpu --passes 1 --calls` over ticks `2350:2370:1` showed 5004.1 fewer `drawIndexed` calls a frame (12750.7 to 7746.6), while `setPipeline` stayed 5005.1.
Interleaved stock/prototype runs on both adapters (5 GPU and 6 CPU dusk rounds each; 100-frame warm-up; 100 frames per GPU run and 500 per CPU run) gave:

| Workload | Radeon 610M | RTX 4070 |
|---|---:|---:|
| Timestamped lamp passes, dusk (clean rounds, stock → prototype) | 4.49 → 4.10 ms; light 3.75 → 3.55, apply 0.48 → 0.47, glow 0.26 → 0.08 | 0.52 → 0.46 ms; light 0.45 → 0.43, apply 0.02 → 0.02, glow 0.05 → 0.01 |
| Dusk lamp passes across the rounds (stock / prototype) | 4.61 / 4.18 ms | 0.67 / 0.50 ms |
| Un-timestamped wall, clean dusk rounds (stock → prototype) | 43.50 → 43.17 ms (0.33 ms, 0.76%) | 8.33 → 7.93 ms (0.39 ms, 4.70%; stock spread 0.71) |
| Un-timestamped wall over six dusk rounds (stock / prototype; spread) | 44.22 / 44.35 ms (4.96 / 4.35) | 8.65 / 8.02 ms (2.27 / 0.69) |
| Page callback, clean dusk rounds (stock → prototype) | 30.43 → 25.59 ms (4.84 ms, 15.90%) | 6.79 → 6.04 ms (0.74 ms, 10.95%) |

The Radeon wall stayed GPU-bound at 43–44 ms after the callback fell; the Radeon lamp-light pass still took 3.6 ms because its fragment work, not walking non-lamp slices, dominates.
On the film-sun control the list saved the glow pass alone: Radeon 610M GPU glow 0.23 → 0.03 ms with wall 49.25 → 47.78 ms (2.97%), RTX 4070 GPU glow 0.07 → 0.02 ms, and RTX 4070 CPU wall 8.00 → 7.79 ms (2.62%), on clean rounds.
Each of the eight stock/prototype still pairs was a byte-identical PNG: LOCATION dusk ticks 2350, 2380 and 2420, LOCATION film sun tick 2380 and POLICE dusk ticks 100, 250 and 400 on the Radeon 610M, and LOCATION dusk tick 2380 on the RTX 4070.
The prototype missed [#3881](https://github.com/neilsh/stunt-reel/issues/3881)'s bar of over 5% of wall time in two rounds and above the run spread on both adapters and was dropped unlanded.

_Source: [Dedicated lamp draw list prototype](../../work/2026-12/3881_lamp-draw-list/journal.md#2026-12-31-dedicated-lamp-draw-list-prototype)._

## Ruled out

1. Lamp light as the cause of the player's low frame rate on the Radeon 610M: with it off the same scenes still took 67 to 165 ms a frame (§ 1; [journal](../../work/2026-12/2489_lamp-light-default/journal.md#2026-12-25-lamp-light-costs-on-a-laptops-two-gpus)).
2. Dedicated lamp draw list as a 5% wall-time saving on LOCATION dusk in the modern look: it removed 5004.1 of 12750.7 `drawIndexed` calls a frame and saved 0.40–0.43 ms of Radeon lamp passes, but Radeon clean wall saved 0.76% (0.33 ms), RTX 4070 clean wall saved 4.70% (0.39 ms, stock spread 0.71 ms) and its GPU wall did not change; film-sun controls saved less, and stills matched ([journal](../../work/2026-12/3881_lamp-draw-list/journal.md#2026-12-31-dedicated-lamp-draw-list-prototype)).

## Open questions

The later Radeon pass grid puts most of the measured POLICE film-sun GPU span in the main pass and identifies soft shadows as the largest separate pass group for POLICE at Standard.
Draw skips identify ground and instanced outlines as substantial main-pass costs on Radeon in POLICE and LOCATION 1300.
These results bound daytime costs at the later revision. [GPU pass grid](modern-gpu-frame.md#gpu-pass-grid) · [Main-pass draw groups](modern-gpu-frame.md#main-pass-draw-groups).

The later LOCATION study saw peak p95 of 160.2 ms unthrottled, 112.2 ms with serial waits and 165.7 ms with Chrome throttling.
The earlier 390–700 ms p95 remains unexplained. [LOCATION frame pacing on Radeon](modern-gpu-frame.md#location-frame-pacing-on-radeon).

The Radeon 610M lamp-light pass still takes 3.6 ms after the lamp draw list; the prototype does not separate its fragment work from the remaining slice overhead.
