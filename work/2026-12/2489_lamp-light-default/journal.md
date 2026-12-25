# Journal: lamp light as the night default

## 2026-12-25: lamp light costs on a laptop's two GPUs

- **Question**: what does lamp light add to a frame, against the soft pools, natively and in Chrome, at night and by day?
- **Method**: a Claude Remote Control session on the owner's Windows laptop (on AC), branch `claude/project-thread-mfavct-2489` at `0e04263`, open models (`--force-open-models`).
  Native: the release `stuntreel` on the RTX 4070 Laptop GPU, `--headless --look modern --width 1280 --height 960 --report-timing --at-ticks <300 ticks> --out-dir <dir>`, LAND ticks 800 to 1099 and LOCATION 2550 to 2849; night adds `--sun dusk`, low adds `--no-antialias --no-bloom --no-cel` (the web player's Low quality also turns detail off, which these kept on), off adds `--no-lamp-lights`; each figure is the median of five rounds, on and off alternating, of the `timing loop` time over 300.
  The build was `mise exec -- cargo build --release -p stunt-cli --bin stuntreel`.
  Chrome: Chrome 159.0.8154.113, headed, a fresh profile, the web player built from the same tree (`mise run open-assets`; `python/scripts/wasm_build.py` for `stunt-player-wasm` with `--reproducible` and for `stunt-plane-wasm`, on wasm-bindgen 0.2.130; `python/scripts/site_prep.py`; `bun install --frozen-lockfile` and `bun run build` in `site/`; the kit from `python/scripts/public_assets.py build`), WebGPU, canvas 1280×960, frame-rate limit and vsync off, the film loaded as an own file and paused, one seek per animation frame over ticks T+1 to T+100 (LAND T=1000, LOCATION T=2700), one warm-up pass and then one round of 3 measured passes; dusk is `?look=modern&sun=dusk` and day has no `sun=`.
  The flags were `--disable-gpu-vsync --disable-frame-rate-limit --force-device-scale-factor=1 --disable-backgrounding-occluded-windows --disable-renderer-backgrounding --window-size=1400,1150`.
  Chrome ran once on its default GPU there (adapter `amd / rdna-2`, the Radeon 610M) and once with `--force_high_performance_gpu` added (`nvidia / lovelace`, the RTX 4070).
  A mean includes the final `onSubmittedWorkDone` wait; a 95th percentile is of frame intervals, the three passes pooled.
  Per-run figures: [`speed.csv`](speed.csv), as the session reported them.
- **Result**: Chrome, mean ms per frame, lamp light on / off:

  | Film, time, setting | RTX 4070 | Radeon 610M |
  |---|---|---|
  | LAND night, Modern, Standard | 6.2 / 5.2 | 116 / 112 |
  | LAND night, Modern, no cel shading, Low | 3.0 / 2.6 | 105 / 88 |
  | LOCATION night, Modern, Standard | 6.5 / 5.9 | 168 / 165 |
  | LOCATION night, Modern, no cel shading, Low | 6.4 / 5.7 | 134 / 127 |
  | LAND day, Modern, Standard | 2.8 / 2.7 | 96 / 95 |
  | LAND day, Modern, no cel shading, Low | 2.6 / 2.5 | 65 / 67 |
  | LOCATION day, Modern, Standard | 6.3 / 6.7 | 142 / 141 |
  | LOCATION day, Modern, no cel shading, Low | 6.4 / 6.3 | 115 / 113 |

  95th percentile frame intervals were 4 to 10 ms on the 4070, and on the 610M mostly 390 to 700 ms (83 and 237 ms in two cells).
  Native on the 4070, median ms per frame including the PNG write, lamp light on / off:

  | Film | Night full | Night low | Day full | Day low |
  |---|---|---|---|---|
  | LAND | 26.2 / 27.0 | 26.7 / 26.9 | 25.8 / 26.0 | 26.5 / 25.9 |
  | LOCATION | 31.2 / 30.9 | 32.5 / 30.9 | 30.0 / 31.0 | 31.6 / 30.4 |

  A cell's two native medians differ by at most 1.6 ms, while its five rounds spread by 11.8 ms or more: rounds 1 and 2 ran much slower than rounds 3 to 5, cause unknown.
  Chrome showed no WebGPU errors.
  Chrome's console said it ignores `powerPreference` on Windows ([crbug 369219127](https://crbug.com/369219127)), so the player's request for the high-performance GPU did nothing.
- **Verdict**: keep lamp light as the default at the Standard and Low qualities measured, and at High, which was not measured.
  The owner chose the default on the condition that speed was measured before the merge; it adds about 1 ms or less on the 4070.
  On the 610M, single readings (one round a cell, spread unknown) put it up to 4 ms higher at Standard and 7 to 17 ms higher at Low at night.
- **Lives in**: [lamp light frame time](../../../research/render-perf/lamp-light-frame-time.md).
