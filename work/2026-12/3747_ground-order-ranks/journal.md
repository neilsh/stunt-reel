# Journal

## 2026-12-27: ground ranks from the steps they use

- **Question**: how much of `scene_frame` is `GroundOrder::ranks`, and does keeping only the steps the ground patches use at least halve it with the same ranks (#3747).
- **Method**: `599809e` (the first commit of this issue's pull request) with [`probe.patch`](probe.patch), release build, 4-vCPU cloud container, modern look, open models, 320x240 on the software renderer.
  The probe build holds the old `GroundOrder` of `6e3e3ec` beside the new one, calls both from `scene_frame` with the same eye, and stops if their ranks differ; no frame is drawn.
  [`ranks.py`](ranks.py) ran five rounds, the old one first in rounds 1 and 3, over POLICE `0:500:10`, LOCATION `1300:1400:4`, SZ3 `5500:5600:1` and `6180:6280:4`.
  The first tick of each run fills caches and is left out of the table.
  `mise run icount -- --suite` counted `6e3e3ec` against `599809e`.
- **Result**: [`ranks-rounds.csv`](ranks-rounds.csv), ms a frame, median of the rounds' means (lowest-highest).
  `scene_frame` here is less the ranks the probe adds, so "before" holds the old ranks only.

  | Part | POLICE 0-499 | LOCATION 1300-1399 | SZ3 5501-5547 | SZ3 5548 | SZ3 5549-5599 | SZ3 6180-6279 |
  |---|--:|--:|--:|--:|--:|--:|
  | `ranks` before | 0.759 (0.748-0.769) | 1.111 (1.101-1.137) | 1.104 (1.103-1.127) | 1.088 (1.083-1.101) | 1.158 (1.134-1.278) | 1.106 (1.102-1.130) |
  | `ranks` after | 0.008 (0.007-0.009) | 0.010 (0.008-0.011) | 0.013 (0.011-0.014) | 0.011 (0.010-0.012) | 0.026 (0.023-0.030) | 0.009 (0.008-0.011) |
  | `scene_frame` before | 0.787 (0.771-0.801) | 1.132 (1.121-1.161) | 1.151 (1.140-1.178) | 16.499 (15.023-17.312) | 5.225 (4.780-6.642) | 1.171 (1.164-1.191) |
  | `scene_frame` after | 0.039 (0.030-0.042) | 0.032 (0.028-0.034) | 0.058 (0.048-0.064) | 15.423 (13.947-16.231) | 4.096 (3.648-5.395) | 0.072 (0.067-0.075) |
  | `impact_draws` | 0.000 (0.000-0.000) | 0.000 (0.000-0.000) | 0.000 (0.000-0.000) | 15.368 (13.887-16.162) | 4.023 (3.557-5.309) | 0.000 (0.000-0.000) |

  The ranks were equal on all 200 ticks in every round, and the least gain on any tick of any round was 15 times.
  The walk holds 83,501 steps on POLICE, 124,461 on LOCATION and 124,109 on SZ3; the 158 matched patches use 159 of them, with 52 distinct splits that depend on the eye (the probe's `SIZES` line, which `ranks.py` does not save).
  From SZ3 5548 most of `scene_frame` is `impact_draws`: on 5549-5599, 2.71 ms finding the ground's colour and 1.27 ms the solids near the impact.
  Outside the allocator the instruction counts fell by 0.58% on [LOCATION 3680-3709](location-3680-summary.md), which the suite reads as `moved down`, and by 0.05% on [INTRO 2500-2529](intro-2500-summary.md) and 0.07% on [INTRO 1350-1379](intro-1350-summary.md), both `inside the threshold`; the four store hashes matched on each.
  A first suite run is discarded: two `mise run build-at` runs at once share one target directory and wrote the same binary twice, so it compared a build with itself.
- **Verdict**: adopted, by the issue's bar of half the time and the same ranks.
  The impact dust is filed as #3759.
  The web player was not timed again.
- **Lives in**: [`modern-cpu-frame.md`](../../../research/render-perf/modern-cpu-frame.md).
