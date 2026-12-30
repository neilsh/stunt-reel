---
summary: "Lamp light against the soft pools on a laptop (#2489): about 1 ms or less a frame in Chrome on an RTX 4070; single readings of up to 17 ms more on a Radeon 610M at night."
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

## Ruled out

1. Lamp light as the cause of the player's low frame rate on the Radeon 610M: with it off the same scenes still took 67 to 165 ms a frame (§ 1; [journal](../../work/2026-12/2489_lamp-light-default/journal.md#2026-12-25-lamp-light-costs-on-a-laptops-two-gpus)).

## Open questions

The later Radeon pass grid puts most of the measured POLICE film-sun GPU span in the main pass and identifies soft shadows as the largest separate pass group for POLICE at Standard.
Draw skips identify ground and instanced outlines as substantial main-pass costs on Radeon in POLICE and LOCATION 1300.
These results bound daytime costs at the later revision. [GPU pass grid](modern-gpu-frame.md#gpu-pass-grid) · [Main-pass draw groups](modern-gpu-frame.md#main-pass-draw-groups).

The later LOCATION study saw peak p95 of 160.2 ms unthrottled, 112.2 ms with serial waits and 165.7 ms with Chrome throttling.
The earlier 390–700 ms p95 remains unexplained. [LOCATION frame pacing on Radeon](modern-gpu-frame.md#location-frame-pacing-on-radeon).
