---
summary: "Instanced props in the modern look (#3139): dense SZ3 frames 36 to 95% faster in Chrome WebGPU on an RTX 4070 laptop; peak memory and page differences on lavapipe."
---
# Render Perf: Instanced Props in the Modern Look

* **Scope**: the modern look's instanced draws of repeated props (`crates/stunt-render/src/world_instances.rs`, [ADR 0060](../../docs/adr/0060-the-static-world-is-streamed-each-frame-not-uploaded.md)) against streaming every prop: timed on `SZ3` with open models, with Mode 13h stores also compared on `CTRY` and `LOCATION` without them.
* **Evidence tier**: `[Bounded Observation]`: one timed film, one laptop GPU and one cloud container.

## 1. Frame time in Chrome on the GPU

Chrome 159, WebGPU, RTX 4070 Laptop GPU, vsync off, modern look, quality Standard; mean ms a frame over ticks T+1 to T+100, median of 3 rounds, main `084cb9a42` → instanced `5079240cc`.

| Tick T | 1280x960 | 569x427 |
|---|---|---|
| 100 | 30.86 → 19.86 | 30.56 → 8.29 |
| 3500 | 130.13 → 12.35 | 128.12 → 6.46 |
| 8600 | 152.73 → 26.98 | 150.45 → 16.35 |
| 4300 (nothing instanced) | 1.77 → 1.73 | 1.81 → 1.60 |

Main `084cb9a42` has open-model commits the instanced build lacks; the merge base `acdf4c942` timed within 2% of main on the dense spans, and 0.15 ms apart on tick 4300.
_Source: [the timing method and p95 figures](https://github.com/neilsh/stunt-reel/pull/3144#issuecomment-7985173217)._

## 2. Memory and pages on lavapipe

Headless `stuntreel` on canonical lavapipe, main `acdf4c94` against `f4ec8f55`, one run of each row.
The table is `SZ3` in the modern look at detail 32 with `--force-open-models`.

| Tick, size (pages) | Peak RSS MiB | Pages that differ |
|---|---|---|
| 100, 320x200 (10) | 1602 → 1450 | 2 (8 pixels) |
| 3500, 320x200 (10) | 2176 → 1434 | 0 |
| 8600, 320x200 (6) | 2798 → 1497 | 6 (108 pixels) |
| 4300, 320x200 (10) | 1260 → 1293 | 0 |
| 100, 1280x720 (3) | 1833 → 1653 | 3 (29 pixels) |
| 3500, 1280x720 (3) | 2917 → 1531 | 0 |

The differing pixels are inferred to be equal-depth ties; they were not traced.
Mode 13h render stores were byte-identical on `SZ3` ticks 100 and 8600 (10 each) and on `CTRY` and `LOCATION` ticks 100 to 400 without open models.
_Source: [PR 3144](https://github.com/neilsh/stunt-reel/pull/3144)._

## Ruled out

None yet.

## Open questions

* Why peak RSS read 33 MiB higher on tick 4300, where nothing is instanced.
