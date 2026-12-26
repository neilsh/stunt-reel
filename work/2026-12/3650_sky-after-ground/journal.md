# Journal: draw the modern look's sky after the flat ground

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
