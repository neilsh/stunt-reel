# Journal

## 2026-12-31: Dedicated lamp draw list prototype

- **Question** — Does a dedicated list of lamp draws, instead of walking every ground, base and decal slice through the modern look's lamp light and glow passes, save over 5% of wall time on the LOCATION dusk sample on both laptop adapters, with lamp coverage and compositing unchanged?
- **Method** — Base `02e24ac98`.
  The stock build is that tree; the [prototype patch](prototype.patch) adds a `lamps` flag to each mesh slice, computed from its vertices' flags, zero normal and own apex (`is_lamp` in `mode13h.wgsl`), carries it through clipping, cutting and the ground cache, and rebuilds a per-frame `LampDraw` list in `SceneRenderer::prepare` from only lamp-bearing ground, base and decal slices.
  The lamp light and glow passes call `SceneRenderer::draw_lamp_glow` over that list instead of `prepared`, `painted` and each walk step's props and actors; the apply pass still draws its fullscreen triangle, and the shaders and summed-light scene copy are unchanged.
  Both builds were made with `mise run site` (wasm-bindgen CLI 0.2.131), served as static copies of `site/dist` under `/stunt-reel/` on ports 4322 (stock) and 4323 (prototype) by a local Node static server, and driven by `prof.cjs` with `instrument.js` copied from [`work/2026-12/3739_modern-cpu-frame-prep`](../3739_modern-cpu-frame-prep/) plus [`work/2026-12/3738_modern-gpu-frame/harness.patch`](../3738_modern-gpu-frame/harness.patch) (`playwright` 1.60.0, Node 24.22.1, installed Chrome 159.0.8154.113).
  The film was the data root's `builds/patch3/VAULT/LOCATION.FLM`, ticks `2350:2450:1`, Standard quality, open models, Modern look, `--sun dusk` and the `--sun film` control.
  Each run warmed with the same 100 ticks it then measured.
  GPU runs used `--mode gpu --passes 1` (100 measured frames with per-pass timestamps); untimestamped runs used `--mode cpu --passes 5` (500 measured frames per run).
  Stock and prototype ran in interleaved pairs, order stock-first on odd rounds and prototype-first on even rounds: six dusk CPU rounds per adapter, five dusk GPU rounds per adapter, four film-sun CPU rounds per adapter, four film-sun GPU rounds on the RTX 4070 and two on the Radeon 610M.
  The Radeon 610M is `amd rdna-2 0x164e`; the RTX 4070 Laptop GPU is `nvidia lovelace 0x2860`.
  The first matrix's 72 JSON reports had local modification times 20:05–20:49 on 2026-12-31, inside the owner's 19:30–20:55 warning window; its rows remain in [`runs.csv`](runs.csv) unprefixed and are not used for the verdict.
  A second, independent quiet comparison re-ran the same matrix on both adapters after the warning window, with JSON reports stamped 21:24–22:02 local on 2026-12-31; its rows are in [`runs.csv`](runs.csv) prefixed `quiet-`.
  No rounds are excluded from the quiet comparison.
  The `--calls` counts came from two extra `--mode cpu --passes 1 --calls` runs on the same film and sun over ticks `2350:2370:1` on the Radeon 610M.
  Stills were captured from both builds on the same adapter with Playwright, then compared by PNG SHA-256.
- **Result** — On the Radeon 610M `--calls` run, total `drawIndexed` calls per frame fell from 12750.7 to 7746.6 (a drop of 5004.1) while `setPipeline` stayed 5005.1 and `draw` stayed 10.0 on both builds.
  The GPU timestamped lamp passes on LOCATION dusk, means in ms per frame (stock / prototype) with max-minus-min spread in parentheses, all five quiet rounds:

  | Adapter | Lamp light | Apply | Glow | Lamp passes total | Main pass | GPU span |
  |---|---:|---:|---:|---:|---:|---:|
  | Radeon 610M | 3.736 (0.058) / 3.549 (0.033) | 0.469 (0.057) / 0.463 (0.092) | 0.275 (0.060) / 0.078 (0.003) | 4.481 / 4.090 | 39.747 (0.273) / 39.848 (0.380) | 46.318 (0.404) / 46.026 (0.763) |
  | RTX 4070 | 0.451 (0.002) / 0.427 (0.002) | 0.022 (0.001) / 0.020 (0.001) | 0.054 (0.001) / 0.013 (0.001) | 0.527 / 0.461 | 2.916 (0.017) / 2.914 (0.018) | 3.585 (0.019) / 3.518 (0.019) |

  Summed from the CSV before rounding, the five-round lamp light, apply and glow means were 4.481 ms stock against 4.090 ms prototype on Radeon 610M (0.391 ms, 0.39 ms saved a frame) and 0.527 against 0.461 ms on RTX 4070 (0.066 ms, 0.07 ms saved).
  The GPU-mode wall means on dusk (all five rounds) were 59.18 ms stock against 58.03 ms prototype on Radeon 610M (spread 0.28 and 0.55; paired savings +1.319, +1.364, +1.166, +1.129, +0.775) and 14.17 against 13.78 ms on RTX 4070 (spread 0.29 and 1.81; paired savings +0.751, +0.765, +0.629, +0.899, -1.081).
  The Radeon 610M GPU wall saved 1.15 ms (1.94%) and the RTX 4070 GPU wall saved 0.39 ms (2.77%); the RTX 4070 prototype wall ranged 13.39 to 15.19 ms.
  The un-timestamped CPU wall means over six dusk rounds were:

  | Adapter | Stock wall (spread) | Prototype wall (spread) | Paired saving, rounds 1–6 |
  |---|---:|---:|---:|
  | Radeon 610M | 45.12 (1.59) | 44.35 (0.26) | +2.09, +0.52, +0.51, +0.78, +0.24, +0.49 |
  | RTX 4070 | 8.45 (0.63) | 7.88 (0.69) | +0.99, +0.85, +0.49, +0.40, 0.00, +0.72 |

  Over the six rounds the Radeon 610M CPU wall saved 0.77 ms (1.71%), and the RTX 4070 CPU wall saved 0.58 ms (6.82%) with a 0.63 ms stock spread (0.69 ms prototype).
  The page callback fell by 5.32 ms on the Radeon CPU rounds (31.62 to 26.30 ms, 16.83%) and 0.84 ms on the RTX CPU rounds (6.84 to 6.01 ms, 12.26%), while the tail queue wait rose 0.98 ms on Radeon and 0.11 ms on RTX; on Radeon the wall did not follow the callback (45.12 to 44.35 ms).
  On the film-sun control the timestamped glow pass fell from 0.271 to 0.037 ms on Radeon 610M GPU (two rounds) and 0.069 to 0.016 ms on RTX 4070 GPU (four rounds); the main pass was 35.85 to 35.84 ms on Radeon and 2.750 to 2.758 ms on RTX, and the un-timestamped GPU wall was 49.88 to 49.24 ms on Radeon (1.29%, paired +0.16 and +1.12) and 13.09 to 12.93 ms on RTX (1.22%).
  Film-sun CPU wall was 36.29 against 36.18 ms on Radeon (0.31%; paired +0.15, +0.03, +0.06, +0.21) and 8.30 against 7.88 ms on RTX (5.13%; paired +0.52, +0.57, +0.33, +0.28).
  Lamp coverage and compositing matched on the eight checked still pairs, which were byte-identical PNGs: LOCATION dusk ticks 2350, 2380 and 2420, LOCATION film sun tick 2380 and POLICE dusk ticks 100, 250 and 400 on the Radeon 610M, and LOCATION dusk tick 2380 on the RTX 4070.
- **Verdict** — Drop the prototype; do not land the renderer patch.
  None of the four adapter/mode dusk results meets #3881's bar of a saving over 5% of wall time in two rounds and above the run spread: Radeon 610M CPU wall saved 1.71% (0.77 ms, stock spread 1.59 ms) and GPU wall saved 1.94% (1.15 ms, spreads 0.28 and 0.55 ms); RTX 4070 GPU wall saved 2.77% (0.39 ms, prototype spread 1.81 ms), while its CPU wall saved 6.82% (0.58 ms) on the six-round mean but its 0.63 ms stock spread (0.69 ms prototype) exceeded the 0.58 ms saving (single-round savings -0.005% to 11.79%).
  The list did cut the timestamped Radeon lamp passes by 0.39 ms (glow 72%, light 5.0%) and 5004.1 draw calls a frame, and the page callback by 5.32 ms on Radeon and 0.84 ms on RTX, while the Radeon lamp-light pass still took 3.55 ms; the prototype does not separate that pass's fragment work from the remaining slice overhead.
- **Lives in** — [Lamp Light Frame Time § 3](../../../research/render-perf/lamp-light-frame-time.md#3-dedicated-lamp-draw-list).
