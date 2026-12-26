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

## 2026-12-26: the change on an RTX 4070 (#3651)

- **Question**: is the change no slower on a real GPU, and what does it move in the picture there?
- **Method**: `55dfbbe7` (base) against `6666cfcf` (head), median loop ms.
  Not `mise run ab`, which cannot render the modern look: an alternating script on `modern-bench`'s code, `stuntreel --headless --at-ticks ... --report-timing`, 300 frames, 6 rounds, on `CTRY`, `LAND` and `LOCATION`, base and head alternating, run by another session on the owner's RTX 4070.
  The raw figures are on that machine under `<data root>/bench/job1-20261226`; the medians below are as that session reported them.
  Each modern frame saves a PNG inside the timed loop, so a small shader change can be hidden in it.
- **Result**: The GPU's frames differ in one `LOCATION` frame by 1 level at 320x200, and at 1280x960 in one `CTRY` frame by 1 level and 60 `LOCATION` frames by up to 5.
  No base-against-base comparison is recorded, so these differences are not shown to come from the change.

  | Look and size | `CTRY` | `LAND` | `LOCATION` |
  |---|---|---|---|
  | modern 320x200 | 954 to 951 | 899 to 919, ranges overlapping | 3487 to 3488 |
  | modern 1280x960 | 7497 to 7475 | 6942 to 6992 | 10664 to 10641 |

- **Verdict**: medians moved -0.3% to +2.2%; the spread between rounds is not recorded here, and the session that ran it judged no case measurably slower and saw no speed-up.
- **Lives in**: [`research/render-perf/lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md).
