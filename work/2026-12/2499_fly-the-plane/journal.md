# Fly a film's plane: journal

## 2026-12-24: A minute's flight on the RTX 4070

- **Question**: do the takeover (bar 1.5 s) and the flight's frame rate (bar: 95th-percentile frame within 16.7 ms) hold for CTRY on the owner's GPU (#3380)?
- **Method**: the site built at `cf5286a3c` and served from the same machine to Chrome 159.0.8154.113, headed and launched by Playwright with `--force_high_performance_gpu`, by [`measure.cjs`](measure.cjs).
  The machine is a laptop on AC in its balanced power mode, with an RTX 4070 (driver 621.40; the page's adapter read `nvidia|lovelace`) and a 2560x1600 panel at 165 Hz driven by the integrated GPU.
  The window was maximised with no viewport override, so the canvas had the site's own size: 1526x1145 pixels (1017x763 CSS at a device pixel ratio of 1.5).
  Vsync was on, so a frame lasts a whole number of 6.06 ms refreshes.
  Each run used a new browser, chose CTRY, Standard quality and the look, and timed every animation frame for 60 s of the film from tick 300 (CTRY is 1342 ticks and loops), then sought back to 300, pressed `t` and timed 60 s of flight.
  The flight was 1.5 s of `E`, 0.6 s of `S`, then a 0.25 s tap of `A` every 3.25 s; it stayed airborne (state 2) in every run.
  Takeover is the page's `playerStats.flight.takeOverMs`; "first frame" is the longest frame gap in the 0.5 s after the key press.
  Round 1's flights leave out about 0.4 to 0.5 s around a screenshot.
  Three rounds on open models, where a takeover builds a world, and one on the film's own `.ALL` (the page's default for CTRY), where the flight uses the film's world.
- **Result**: every run, from [`flight-frames.csv`](flight-frames.csv); ranges are over the three open-model rounds.

  | Shapes, look | Takeover | First frame | What | Mean ms | p95 ms | Worst ms | Frames over 16.7 ms, a run |
  |---|---|---|---|---|---|---|---|
  | open, Classic | 363 to 454 ms | 364 to 449 ms | film | 6.07 | 6.2 | 6.6 to 12.0 | 0 |
  | | | | flight | 6.07 | 6.2 | 6.5 to 6.7 | 0 |
  | open, Modern | 507 to 661 ms | 516 to 668 ms | film | 6.37 to 6.40 | 6.3 to 12.1 | 18.2 to 23.9 | 1 to 5 |
  | | | | flight | 6.07 | 6.2 | 6.4 to 10.4 | 0 |
  | own, Classic | 0.2 ms | 6.2 ms | film | 6.07 | 6.2 | 6.5 | 0 |
  | | | | flight | 6.07 | 6.2 | 6.4 | 0 |
  | own, Modern | 0.3 ms | 6.4 ms | film | 6.07 | 6.2 | 10.1 | 0 |
  | | | | flight | 6.07 | 6.2 | 8.0 | 0 |

  A mean of 6.07 ms is the panel's refresh rate, so these figures do not show how much GPU time is to spare.
- **Verdict**: adopted: both bars are met in both looks, so the world stays built on the page's thread and the grid stays as it is.
- **Lives in**: this entry; the folder's `outcome`.
