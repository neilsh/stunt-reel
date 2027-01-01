# Journal

## 2026-12-31: Dedicated lamp draw list prototype

- **Question** — Does a dedicated list of lamp draws, instead of walking every ground, base and decal slice through the modern look's lamp passes, save over 5% of wall time on the LOCATION dusk sample on both laptop adapters, with lamp coverage and compositing unchanged?
- **Method** — Base `02e24ac98`.
  The stock build is that tree; the [prototype patch](prototype.patch) adds a `lamps` flag to each mesh slice, computed from its vertices' flags, zero normal and own apex (`is_lamp` in `mode13h.wgsl`), carries it through clipping, cutting and the ground cache, and rebuilds a per-frame `LampDraw` list in `SceneRenderer::prepare` from only lamp-bearing ground, base and decal slices.
  `SceneRenderer::draw_lamp_glow` iterates that list instead of `prepared`, `painted` and each walk step's props and actors.
  The shaders and the summed-light scene copy are unchanged.
  Both builds were made with `mise run site` (wasm-bindgen CLI 0.2.131), served as static copies of `site/dist` under `/stunt-reel/` on ports 4322 (stock) and 4323 (prototype) by a local Node static server, and driven by `prof.cjs` with `instrument.js` copied from [`work/2026-12/3739_modern-cpu-frame-prep`](../3739_modern-cpu-frame-prep/) plus [`work/2026-12/3738_modern-gpu-frame/harness.patch`](../3738_modern-gpu-frame/harness.patch) (`playwright` 1.60.0, Node 24.22.1, installed Chrome 159.0.8154.113).
  The film was the data root's `builds/patch3/VAULT/LOCATION.FLM`, ticks `2350:2450:1`, Standard quality, open models, Modern look, `--sun dusk` and the `--sun film` control.
  Each run warmed with the same 100 ticks it then measured.
  GPU runs used `--mode gpu --passes 1` (100 measured frames with per-pass timestamps); untimestamped runs used `--mode cpu --passes 5` (500 measured frames per run).
  Stock and prototype ran in interleaved pairs, order stock-first on odd rounds and prototype-first on even rounds: six dusk CPU rounds per adapter, five dusk GPU rounds per adapter, four film-sun CPU rounds per adapter, four film-sun GPU rounds on the RTX 4070 and two on the Radeon 610M.
  The Radeon 610M is `amd rdna-2 0x164e`; the RTX 4070 Laptop GPU is `nvidia lovelace 0x2860`.
  Rounds where unrelated host load raised the unchanged main pass or callback are kept in [`runs.csv`](runs.csv); the clean rounds quoted below exclude them: Radeon GPU dusk 1, 4, 5 (rounds 2 and 3 had callbacks 6.29 and 9.51 ms against 3.4–3.5 ms); RTX GPU dusk 1, 2, 4, 5 (round 3 had main pass 5.39/4.49 ms against 2.90–2.92 ms); Radeon CPU dusk 2, 4, 5, 6 (rounds 1 and 3 had wall 48.10/46.31 ms and callbacks above the steady runs); RTX CPU dusk 2–6 (round 1 had stock wall 10.27 ms against 8.00–8.71 ms); film-sun controls excluded Radeon CPU round 2 (stock wall 45.89 ms), RTX CPU round 2 (prototype wall 10.68 ms) and RTX GPU round 2 (prototype main 6.26 ms against 2.74–2.76 ms).
  The `--calls` counts came from two extra `--mode cpu --passes 1 --calls` runs on the same film and sun over ticks `2350:2370:1` on the Radeon 610M.
  Stills were captured from both builds on the same adapter with Playwright, then compared by PNG SHA-256.
- **Result** — On the Radeon 610M `--calls` run, total `drawIndexed` calls per frame fell from 12750.7 to 7746.6 (a drop of 5004.1) while `setPipeline` stayed 5005.1 and `draw` stayed 10.0 on both builds.
  The GPU timestamped lamp passes on LOCATION dusk, means in ms per frame (stock / prototype) with max-minus-min spread in parentheses, all five rounds:

  | Adapter | Lamp light | Apply | Glow | Lamp passes total | Main pass | GPU span |
  |---|---:|---:|---:|---:|---:|---:|
  | Radeon 610M | 3.84 (0.32) / 3.61 (0.33) | 0.49 (0.10) / 0.49 (0.11) | 0.28 (0.05) / 0.08 (0.01) | 4.61 / 4.18 | 39.83 (4.36) / 39.49 (4.18) | 46.51 (5.08) / 45.76 (4.88) |
  | RTX 4070 | 0.52 (0.33) / 0.47 (0.22) | 0.04 (0.11) / 0.02 (0.01) | 0.11 (0.26) / 0.01 (0.01) | 0.67 / 0.50 | 3.41 (2.48) / 3.23 (1.59) | 4.24 (3.29) / 3.90 (1.91) |

  On the clean rounds the lamp-pass savings were the same: Radeon 610M light 3.75 to 3.55, apply 0.48 to 0.47, glow 0.26 to 0.08, total 4.49 to 4.10 ms (0.40 ms saved a frame); RTX 4070 light 0.45 to 0.43, apply 0.02 to 0.02, glow 0.05 to 0.01, total 0.52 to 0.46 ms (0.06 ms saved).
  The GPU-mode wall means on dusk (all rounds) were 64.05 ms stock against 60.40 ms prototype on Radeon 610M (spread 22.27 and 18.96; paired savings +0.97, +11.31, +4.27, +1.57, +0.16) and 18.60 against 17.75 ms on RTX 4070 (spread 12.34 and 8.27; paired savings -0.56, +1.36, +4.32, -1.14, +0.25).
  On clean Radeon GPU rounds the wall was 57.64 against 56.74 ms (0.90 ms, 1.56%), and on clean RTX GPU rounds it was 16.70 against 16.73 ms (-0.02 ms).
  The un-timestamped CPU wall means over six dusk rounds were:

  | Adapter | Stock wall (spread) | Prototype wall (spread) | Paired saving, rounds 1–6 |
  |---|---:|---:|---:|
  | Radeon 610M | 44.22 (4.96) | 44.35 (4.35) | +0.95, +0.35, -3.09, +0.42, +0.22, +0.34 |
  | RTX 4070 | 8.65 (2.27) | 8.02 (0.69) | +1.85, +0.47, +0.57, +0.50, +0.14, +0.27 |

  On the clean CPU rounds the Radeon 610M wall was 43.50 against 43.17 ms (0.33 ms, 0.76%, paired +0.35, +0.42, +0.22, +0.34), and the RTX 4070 wall was 8.33 against 7.93 ms (0.39 ms, 4.70%, paired +0.47, +0.57, +0.50, +0.14, +0.27; stock spread 0.71, prototype spread 0.41).
  The page callback fell by 4.84 ms on the clean Radeon CPU rounds (30.43 to 25.59 ms, 15.90%) and 0.74 ms on the clean RTX CPU rounds (6.79 to 6.04 ms, 10.95%), while the tail queue wait rose 1.09 ms on Radeon; on Radeon the wall stayed GPU-bound.
  On the film-sun control the list saved the glow pass alone: Radeon 610M GPU glow 0.23 to 0.03 ms (two rounds) with main pass 35.00 to 34.73 and wall 49.25 to 47.78 ms (2.97%, paired +2.47 and +0.46); RTX 4070 GPU glow 0.07 to 0.02 ms with main pass 2.75 to 2.76 and wall 16.03 against 16.03 ms (difference -0.01 ms) on clean rounds.
  Film-sun CPU wall was 35.29 against 35.19 ms on clean Radeon rounds (0.29%; paired -0.32, +0.21, +0.41) and 8.00 against 7.79 ms on clean RTX rounds (2.62%; paired +0.08, +0.29, +0.26).
  Lamp coverage and compositing matched: the eight stock/prototype still pairs were byte-identical PNGs: LOCATION dusk ticks 2350, 2380 and 2420, LOCATION film sun tick 2380 and POLICE dusk ticks 100, 250 and 400 on the Radeon 610M, and LOCATION dusk tick 2380 on the RTX 4070.
- **Verdict** — Drop the prototype; do not land the renderer patch.
  None of the four adapter/mode dusk results meets #3881's bar of a saving over 5% of wall time in two rounds and above the run spread: Radeon 610M CPU clean wall saved 0.76% (0.33 ms) and GPU clean wall saved 1.56% (0.90 ms), RTX 4070 GPU wall saved 0.06 ms of timestamped lamp passes and had no wall change, and RTX 4070 CPU's clean saving averaged 4.70% with 0.71 ms stock spread (single-round savings 1.7–6.5%), while its six-round mean was 7.34% but its 2.27 ms stock spread exceeded the 0.63 ms mean saving.
  The list did cut the timestamped Radeon lamp passes by 0.40–0.43 ms (glow 71%, light 5–6%) and 5004.1 draw calls a frame, and the page callback by 4.84 ms on Radeon and 0.74 ms on RTX, but the Radeon lamp-light pass still takes 3.6 ms because its fragment work, not walking non-lamp slices, dominates.
- **Lives in** — [Lamp Light Frame Time § 3](../../../research/render-perf/lamp-light-frame-time.md#3-dedicated-lamp-draw-list).
