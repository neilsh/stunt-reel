# Journal: draw the sky after the flat ground

## 2026-12-26: the sky where the ground left the depth clear (#3650)

- **Question**: is the picture unchanged, and does pixel-shader time fall, when the sky is drawn after the flat ground at depth 0 with an `Equal` test?
- **Method**: cloud session (4 vCPUs, Intel Xeon @ 2.30 GHz), canonical lavapipe (`mesa-vulkan-drivers` 25.2.8-0ubuntu0.24.04.5), release `stuntreel` at `49af275` against the same tree with the change.
  Films are `builds/patch3/VAULT` and `POLICE.FLM` from the community corpus.
  Pictures: 130 stills at 640x480 by `--at-ticks` (121 `--look modern`, and 9 `--look diagnostic` of `CTRY`; the seven reference films and `POLICE`, plus `CTRY` with `--clouds --sun dusk`, `LOCATION` with `--sun dawn --sun-shadows --ambient-occlusion`, `INTRO` with `--no-cel`), compared pixel by pixel.
  Mode 13h: `--tick-range 1..=300 --out-dir` stores of the seven reference films, `frames.zst`, `layers.zst` and `palettes.zst` compared byte by byte.
  Timing: `perf record -e cpu-clock -F 999` of one process drawing 20 ticks, 10 apart, at 1280x960 (`POLICE` and `LAND` from tick 100, `LOCATION` from 3000), 5 rounds, base then new within each round.
  Pixel-shader time is the samples in the JIT map on `llvmpipe-*` threads.
- **Result** ([`sky-after-ground-timing.csv`](sky-after-ground-timing.csv)): 0 of 130 stills differ, and the 21 Mode 13h store files are identical.

  | Film | Pixel-shader CPU, median s, base to new | Median of paired changes | Rounds faster | Whole-process CPU, median of paired changes |
  |---|---|---|---|---|
  | `POLICE` | 15.34 to 14.89 | -2.9% | 3 of 5 | +1.4% |
  | `LAND` | 12.98 to 12.57 | -4.7% | 4 of 5 | -1.7% |
  | `LOCATION` | 15.19 to 14.74 | -6.6% | 5 of 5 | -3.1% |

- **Verdict**: pixel-shader time falls on `LAND` and `LOCATION`; `POLICE` is within the rounds' spread. No GPU timing or GPU picture was taken.
- **Lives in**: [`research/render-perf/lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md).

## 2026-12-26: the change on an RTX 4070 (#3650)

- **Question**: is the change no slower on a real GPU, and what does it move in the picture there?
- **Method**: `55dfbbe7` (base) against `d64151f6` (head), median loop ms.
  Not `mise run ab`, which cannot render the modern look: an alternating script on `modern-bench`'s code, `stuntreel --headless --at-ticks ... --report-timing`, 300 frames, 6 rounds, on `CTRY`, `LAND` and `LOCATION`, base and head alternating, run by another session on the owner's RTX 4070.
  The raw figures are on that machine under `<data root>/bench/job1-20261226`; the medians below are as that session reported them.
  Each modern frame saves a PNG inside the timed loop, so a small shader change can be hidden in it.
- **Result**: The GPU's frame hashes match between base and head.

  | Look and size | `CTRY` | `LAND` | `LOCATION` |
  |---|---|---|---|
  | modern 320x200 | 915 to 912 | 863 to 872 | 3354 to 3371 |
  | modern 1280x960 | 7519 to 7587 | 6872 to 6855 | 10545 to 10609 |
  | Mode 13h 320x200 | 438 to 429 | 328 to 331 | 438 to 435 |
  | Mode 13h 1280x960 | 4606 to 4609 | 4428 to 4398 | 4548 to 4574 |

- **Verdict**: medians moved -2.1% to +1.0%; the spread between rounds is not recorded here, and the session that ran it judged no case measurably slower and saw no speed-up.
- **Lives in**: [`research/render-perf/lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md).
