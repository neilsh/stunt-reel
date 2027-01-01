---
summary: "Lamp light on a laptop (#2489, #3881): about 1 ms or less on RTX 4070; a dedicated lamp draw list saved 0.39 ms of Radeon lamp passes and missed the 5%-above-spread wall bar."
sidebar_label: "Lamp light frame time"
---
# Render Perf: Lamp Light Frame Time on a Laptop's GPUs

* **Scope**: what the modern look's lamp light adds to a frame, against the soft pools (`--no-lamp-lights`), and what a dedicated lamp draw list saves against the stock lamp passes, on one Windows laptop.
* **Sources**: `#2489`, one session on 2026-12-25 at `0e04263`, and `#3881`, one session on 2026-12-31 at `02e24ac98`, both on open models.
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

`[Bounded Observation]`: On `02e24ac98`, a prototype built a per-frame lamp draw list from the ground, base and decal slices that hold an `OP_DOT` lamp corner, and the light and glow passes drew that list instead of walking every slice (`renderer::lamps` and `SceneRenderer::draw_lamp_glow`); the apply pass still drew its fullscreen triangle, and the shaders and summed-light scene copy were unchanged.
On LOCATION `2350:2450:1`, Standard, open models, Modern look, Radeon 610M, `--mode cpu --passes 1 --calls` over ticks `2350:2370:1` showed 5004.1 fewer `drawIndexed` calls a frame (12750.7 to 7746.6), while `setPipeline` stayed 5005.1.
Interleaved stock/prototype runs on both adapters after the owner's warning window (5 GPU and 6 CPU dusk rounds each; 100-frame warm-up; 100 frames per GPU run and 500 per CPU run; no rounds excluded) gave:

| Workload | Radeon 610M | RTX 4070 |
|---|---:|---:|
| Timestamped lamp passes, dusk (five rounds, stock → prototype) | 4.48 → 4.09 ms (0.39 ms); light 3.74 → 3.55, apply 0.47 → 0.46, glow 0.28 → 0.08 | 0.53 → 0.46 ms (0.07 ms); light 0.45 → 0.43, apply 0.02 → 0.02, glow 0.05 → 0.01 |
| Un-timestamped wall, six dusk rounds, mean (spread) | 45.12 (1.59) / 44.35 (0.26) ms | 8.45 (0.63) / 7.88 (0.69) ms |
| Dusk wall saving over six rounds (stock → prototype) | 0.77 ms, 1.71% | 0.58 ms, 6.82%; stock spread 0.63 |
| Page callback over six dusk rounds (stock → prototype) | 31.62 → 26.30 ms (5.32 ms, 16.83%) | 6.84 → 6.01 ms (0.84 ms, 12.26%) |

The timestamped totals sum the light, apply and glow means from the CSV before rounding.
On Radeon the CPU wall did not follow the callback (45.12 to 44.35 ms while the callback fell 5.32 ms), and the lamp-light pass still took 3.55 ms; the prototype does not separate its fragment work from the remaining slice overhead.
On the film-sun control the timestamped glow pass fell (Radeon 610M GPU 0.271 → 0.037 ms, RTX 4070 GPU 0.069 → 0.016 ms), and the un-timestamped wall saved less than at dusk on both adapters and modes: Radeon 610M GPU 49.88 → 49.24 ms (1.29% against 1.94% at dusk), RTX 4070 GPU 13.09 → 12.93 ms (1.22% against 2.77%), Radeon 610M CPU 36.29 → 36.18 ms (0.31% against 1.71%) and RTX 4070 CPU 8.30 → 7.88 ms (5.13% against 6.82%).
The eight checked stock/prototype still pairs were byte-identical PNGs: LOCATION dusk ticks 2350, 2380 and 2420, LOCATION film sun tick 2380 and POLICE dusk ticks 100, 250 and 400 on the Radeon 610M, and LOCATION dusk tick 2380 on the RTX 4070.
The prototype missed [#3881](https://github.com/neilsh/stunt-reel/issues/3881)'s bar of over 5% of wall time in two rounds and above the run spread on both adapters and was dropped unlanded.

_Source: [Dedicated lamp draw list prototype](../../work/2026-12/3881_lamp-draw-list/journal.md#2026-12-31-dedicated-lamp-draw-list-prototype)._

## Ruled out

1. Lamp light as the cause of the player's low frame rate on the Radeon 610M: with it off the same scenes still took 67 to 165 ms a frame (§ 1; [journal](../../work/2026-12/2489_lamp-light-default/journal.md#2026-12-25-lamp-light-costs-on-a-laptops-two-gpus)).
2. Dedicated lamp draw list as a 5% wall-time saving on LOCATION dusk in the modern look: it removed 5004.1 of 12750.7 `drawIndexed` calls a frame and saved 0.39 ms of Radeon lamp passes, but Radeon CPU wall saved 1.71% (0.77 ms, stock spread 1.59 ms) and GPU wall saved 1.94% (1.15 ms), RTX 4070 GPU wall saved 2.77% (0.39 ms, prototype spread 1.81 ms), and RTX 4070 CPU wall saved 6.82% (0.58 ms) against a 0.63 ms stock spread; film-sun un-timestamped wall savings were lower on each adapter and mode, and the eight checked still pairs matched ([journal](../../work/2026-12/3881_lamp-draw-list/journal.md#2026-12-31-dedicated-lamp-draw-list-prototype)).

## Open questions

The later Radeon pass grid puts most of the measured POLICE film-sun GPU span in the main pass and identifies soft shadows as the largest separate pass group for POLICE at Standard.
Draw skips identify ground and instanced outlines as substantial main-pass costs on Radeon in POLICE and LOCATION 1300.
These results bound daytime costs at the later revision. [GPU pass grid](modern-gpu-frame.md#gpu-pass-grid) · [Main-pass draw groups](modern-gpu-frame.md#main-pass-draw-groups).

The later LOCATION study saw peak p95 of 160.2 ms unthrottled, 112.2 ms with serial waits and 165.7 ms with Chrome throttling.
The earlier 390–700 ms p95 remains unexplained. [LOCATION frame pacing on Radeon](modern-gpu-frame.md#location-frame-pacing-on-radeon).

The Radeon 610M lamp-light pass still takes 3.55 ms after the lamp draw list; the prototype does not separate its fragment work from the remaining slice overhead.
