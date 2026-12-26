# Journal: cut modern-look pixel-shader time on lavapipe

## 2026-12-26: the palette from a uniform buffer (#3649)

- **Question**: does the modern look's picture stay the same, and pixel-shader time fall, when `modern_palette` reads a uniform array in place of `textureLoad` on the palette LUT?
- **Method**: cloud session (4 vCPUs, Intel Xeon @ 2.30 GHz), canonical lavapipe (`mesa-vulkan-drivers` 25.2.8-0ubuntu0.24.04.5), release `stuntreel` at `49af275` against the same tree with the change.
  Films are `builds/patch3/VAULT` and `POLICE.FLM` from the community corpus.
  Pictures: 130 stills (121 `--look modern`, and 9 `--look diagnostic` of `CTRY`) at 640x480 by `--at-ticks` (the seven reference films and `POLICE`, plus `CTRY` with `--clouds --sun dusk`, `LOCATION` with `--sun dawn --sun-shadows --ambient-occlusion`, `INTRO` with `--no-cel`), compared pixel by pixel.
  Mode 13h: `--tick-range 100..=400 --out-dir` stores of `CTRY`, `INTRO` and `LOCATION` from both binaries, `frames.zst`, `layers.zst` and `palettes.zst` compared byte by byte.
  Timing: `perf record -e cpu-clock -F 999` of one process drawing 20 ticks, 10 apart, at 1280x960 (`POLICE` and `LAND` from tick 100, `LOCATION` from 3000), 5 rounds, base then new within each round.
  Pixel-shader time is the samples in the JIT map on `llvmpipe-*` threads.
- **Result** ([`palette-buffer-timing.csv`](palette-buffer-timing.csv)): 0 of 130 stills differ, and the nine Mode 13h store files are identical.

  | Film | Pixel-shader CPU, median s, base to new | Median of paired changes | Rounds faster | Whole-process CPU, median of paired changes |
  |---|---|---|---|---|
  | `POLICE` | 13.68 to 12.39 | -10.9% | 5 of 5 | -3.4% |
  | `LAND` | 11.83 to 10.65 | -13.3% | 5 of 5 | -5.0% |
  | `LOCATION` | 13.79 to 11.50 | -16.1% | 5 of 5 | -6.8% |

- **Verdict**: pixel-shader time falls on lavapipe with identical stills; no GPU timing or GPU picture was taken.
- **Lives in**: [`research/render-perf/lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md).

## 2026-12-26: how the uniform's channels are decoded (#3649)

- **Question**: which decode of a palette byte gives the bits lavapipe's `textureLoad` gives for the `Rgba8Unorm` LUT?
- **Method**: the planning session's probes, recorded in [the plan on #3649](https://github.com/neilsh/stunt-reel/issues/3649) and not re-run here: a 256x256 tile of random `R8Unorm` bytes compared bit by bit on lavapipe, and a prototype with a packed `u32` buffer decoded in the shader, on 20 `POLICE` frames.
- **Result**: `f32::from(byte) * (1.0 / 255.0)` matched at every texel; `unpack4x8unorm` missed at 49%; the packed buffer was as fast as the `vec4` array and changed 1 pixel by 1.
- **Verdict**: decode on the CPU by multiplication; both shader decodes are ruled out.
- **Lives in**: [`research/render-perf/lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md).

## 2026-12-26: the change on an RTX 4070 (#3649)

- **Question**: is the change no slower on a real GPU, and what does it move in the picture there?
- **Method**: `49af2752` (base) against `a7767645` (head), median loop ms.
  Not `mise run ab`, which cannot render the modern look: an alternating script on `modern-bench`'s code, `stuntreel --headless --at-ticks ... --report-timing`, 300 frames, 6 rounds, on `CTRY`, `LAND` and `LOCATION`, base and head alternating, run by another session on the owner's RTX 4070.
  The raw figures are on that machine under `<data root>/bench/job1-20261226`; the medians below are as that session reported them.
  Each modern frame saves a PNG inside the timed loop, so a small shader change can be hidden in it.
- **Result**: The GPU's frames are not byte-identical: in each timed case 139 to 300 of the 300 differ, each in at most 0.008% of its pixels, channel differences up to 21, and 5 pixels in all above 16.
  No base-against-base comparison is recorded, so these differences are not shown to come from the change.

  | Look and size | `CTRY` | `LAND` | `LOCATION` |
  |---|---|---|---|
  | modern 320x200 | 923 to 912 | 882 to 887 | 3399 to 3430 |
  | modern 1280x960 | 7323 to 7301 | 6807 to 6814 | 10248 to 10198 |

- **Verdict**: medians moved -1.2% to +0.9%; the spread between rounds is not recorded here, and the session that ran it judged no case measurably slower and saw no speed-up.
- **Lives in**: [`research/render-perf/lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md).
