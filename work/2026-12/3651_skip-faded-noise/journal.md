# Journal: skip the modern look's surface noise where it has faded out

## 2026-12-26: noise layers behind an `if` on their fade (#3651)

- **Question**: is the picture unchanged, and does pixel-shader time fall, when the ground and ripple noise is computed only where its fade is not zero?
- **Method**: cloud session (4 vCPUs, Intel Xeon @ 2.30 GHz), canonical lavapipe (`mesa-vulkan-drivers` 25.2.8-0ubuntu0.24.04.5), release `stuntreel` at `55dfbbe` against the same tree with the change.
  Films are `builds/patch3/VAULT` and `POLICE.FLM` from the community corpus.
  Pictures: 130 stills at 640x480 by `--at-ticks` (121 `--look modern`, and 9 `--look diagnostic` of `CTRY`; the seven reference films and `POLICE`, plus `CTRY` with `--clouds --sun dusk`, `LOCATION` with `--sun dawn --sun-shadows --ambient-occlusion`, `INTRO` with `--no-cel`), compared pixel by pixel.
  Mode 13h: `--tick-range 1..=300 --out-dir` stores of the seven reference films from both binaries, `frames.zst`, `layers.zst` and `palettes.zst` compared byte by byte.
  Timing: `perf record -e cpu-clock -F 999` of one process drawing 20 ticks, 10 apart, at 1280x960 (`POLICE` and `LAND` from tick 100, `LOCATION` from 3000), 5 rounds, base then new within each round.
  Pixel-shader time is the samples in the JIT map on `llvmpipe-*` threads.
- **Result** ([`skip-faded-noise-timing.csv`](skip-faded-noise-timing.csv)): 0 of 130 stills differ, and the 21 Mode 13h store files are identical.

  | Film | Pixel-shader CPU, median s, base to new | Median of paired changes | Rounds faster | Whole-process CPU, median of paired changes (rounds faster) |
  |---|---|---|---|---|
  | `POLICE` | 14.45 to 13.79 | -5.3% | 5 of 5 | -2.1% (5 of 5) |
  | `LAND` | 12.39 to 11.51 | -7.0% | 5 of 5 | +0.8% (2 of 5) |
  | `LOCATION` | 14.06 to 13.62 | -1.8% | 5 of 5 | -0.8% (4 of 5) |

- **Verdict**: pixel-shader time falls on lavapipe with identical stills; whole-process CPU barely moves. No GPU timing or GPU picture was taken.
- **Lives in**: [`research/render-perf/lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md).

## 2026-12-26: leaving the noise loop early (#3651)

- **Question**: since finer octaves fade first, does leaving `ground_fbm`'s loop at the first faded octave save more than an `if`?
- **Method**: the planning session's probe on 20 `POLICE` frames, 5 rounds, recorded in [the plan on #3651](https://github.com/neilsh/stunt-reel/issues/3651) and not re-run here.
- **Result**: no saving (+3%); the `if` saved 4 to 7% over three films.
- **Verdict**: `break` is ruled out.
- **Lives in**: [`research/render-perf/lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md).
