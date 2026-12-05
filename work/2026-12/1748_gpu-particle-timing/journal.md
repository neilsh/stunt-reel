# Journal: the modern look's particle explosions on a GPU

## 2026-12-05: Explosions against cels on the RTX 4070

- **Question**: what do #1741's particle explosions cost the render loop on a GPU, where the cloud session's lavapipe wall clock did not resolve them?
- **Method**: one release build of `main` `811daa1a` (`mise run build-at -- HEAD build/scratch/stuntreel.exe`), on the RTX 4070 Laptop (NVIDIA 621.40, Windows, default adapter, no `--software-only`).
  The issue's command, `INTRO.FLM` with its capture's `INTRO.ALL`, `--headless --look modern --bloom --width 1280 --height 960 --tick-range 2700..=2760 --fps 50 --video out.mp4 --report-timing`, with `--explosions textured-facets` (the default) or `--explosions cels`.
  `mise run ab` was not used: its command is fixed to the parity flags and takes no `--look` or `--explosions`.
  A shell loop ran one untimed warm-up of each, then 4 rounds alternating which variant ran first (`build/scratch/time.sh`, not committed); the figure is the `timing loop` line.
  The two videos differ (422,358 and 381,171 bytes), so the span draws the blasts.
- **Result**: loop times in ms.

  | Round | textured-facets | cels | difference |
  |---|---|---|---|
  | 1 | 752.4 | 738.4 | +14.0 |
  | 2 | 743.8 | 747.2 | −3.4 |
  | 3 | 736.7 | 718.6 | +18.2 |
  | 4 | 776.9 | 724.8 | +52.0 |
  | median | 748.1 | 731.6 | +16.5 (+2.3%) |

  `textured-facets` was slower in 3 of 4 rounds; the medians differ by 16.5 ms over 61 frames, about 0.27 ms a frame.
  Each variant's rounds spread more than that (`textured-facets` 736.7 to 776.9 ms, `cels` 718.6 to 747.2 ms), and the ranges overlap, so 4 rounds do not separate the cost from the spread between rounds.
  The issue set no bar, so this entry gives no verdict.
