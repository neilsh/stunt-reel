# Journal

## 2026-12-31: Instanced outline early exit timing and stills

- **Question**: Does leaving a back-facing instanced outline segment before reading its second end or lighting its corner save enough main-pass time on the Radeon 610M to build, and does the picture stay identical?
- **Method**: The web player was built from `origin/main` `ac4b76ace` and served at `http://localhost:4322/stunt-reel/player/` with the manifest-pinned kit repacked from the data root.
  Chrome `159.0.8154.113` ran under Node `24.22.1` with Playwright `1.60.0`, the `#3739` `prof.cjs` and `instrument.js` with the `#3738` `harness.patch` applied.
  The adapter reported `amd rdna-2 0x164e` (Radeon 610M); every run had 1280×960, Standard, film sun, open models on the game's island, 100 warm and 100 measured frames, and zero WebGPU errors.
  [`run.py`](run.py) `outlines --rounds 5 --only-gpu 610m --only-scene police` and the same with `--only-scene loc1300` ran POLICE `0:500:5` and LOCATION `1300:1400:1`; each round had six controls bracketing the five variants, reversed in even rounds.
  Each variant's saving is the mean of its two bracketing controls minus its main pass (`stunt_renderer_render_pass`), in ms/frame. The [rewrites](rewrites/) hold the shader text swaps; `skipped` uses `--skip stunt_instanced_edge_pipeline`, `point` returns a point without reading, `work-point` does all the work then takes a point through `select`, A tests the first end's face alone before reading the second end, and B reads both ends' positions the same way at all four corners and works out only its own end in full.
  The 110 validated runs are reduced to the 50 paired rows in [`runs.csv`](runs.csv).
  Stills were release builds of `origin/main` `ac4b76ace` and the branch with the change, on local Mesa 25.2.8 lavapipe (`llvmpipe (LLVM 21.1.7, 256 bits)`, `VK_DRIVER_FILES` naming `lvp_icd.x86_64.json`, `--software-only`), modern look, 1280×960.
  Each set is 13 LOCATION ticks (`700,1300,1350,1900,2350,2450,3680,3700,3750,3810,3850,3880,3950`), 9 POLICE ticks (`0` to `480` every 60) and 6 SZ3 ticks (`400,450,500,5500,6180,6280`): 28 stills under the film's sun with open models on the patch 3 island (`--force-open-models --player` its `PLAYONE.EXE`), the same 28 with `--sun dusk`, and the same 28 with the game's shapes (`--game` the patch 3 build and `--sidata` FreeFlight's `SIDATA`).
  [`stills.csv`](stills.csv) holds all 84 per-build comparisons.
- **Result**: Median main-pass savings against the bracketing controls over five rounds, with each round's saving in order:

  | Variant | POLICE median (ms) | POLICE rounds (ms) | LOCATION 1300 median (ms) | LOCATION 1300 rounds (ms) |
  | --- | ---: | --- | ---: | --- |
  | Instanced outlines skipped | +4.507 | +4.507, +4.490, +4.600, +4.570, +4.493 | +21.737 | +21.737, +21.568, +21.788, +21.626, +21.948 |
  | Point at once, reading nothing | +4.388 | +4.492, +3.946, +4.434, +4.388, +4.332 | +20.722 | +20.722, +20.740, +20.794, +20.600, +20.341 |
  | All work, then a point | +1.248 | +1.158, +1.341, +1.323, +1.186, +1.248 | +5.194 | +5.217, +5.063, +5.194, +5.119, +5.372 |
  | A, early exit | +0.325 | +0.325, +0.331, +0.359, +0.240, +0.271 | +1.715 | +1.715, +1.484, +1.768, +1.825, +1.559 |
  | B, A plus both ends' positions | +0.365 | +0.376, +0.365, +0.243, +0.294, +0.388 | +1.264 | +1.264, +1.252, +1.312, +1.336, +1.206 |

  The two controls bracketing any variant differed by at most 0.342 ms on POLICE and 0.331 ms on LOCATION 1300 (0.247 and 0.161 ms for A's controls).
  On LOCATION 1300 the mean main pass was 51.66 ms unmodified, 29.93 ms with the draw skipped, 31.02 ms returning a point without reads, and 46.46 ms doing all the work then taking a point: launching cost 1.09 ms, the vertex work 15.44 ms and the pixels 5.20 ms; A recovered 1.72 ms of the vertex work.
  Variant A met the bar on all five LOCATION rounds and on POLICE its median was faster, not slower; B also saved on all five LOCATION rounds but A's saving was larger in every one of them, so A is chosen.
  All 84 stills (28 film sun, 28 dusk, 28 game-shape) were byte-identical to `ac4b76ace` in every pixel; both builds wrote the same SHA-256 for every still.
- **Verdict**: Adopt variant A: a boolean in an `InstancedEdge` wrapper returns the gone segment before the second end is read or the corner lit, and the vertex entry skips lighting it. The margin `-1e-3` keeps an almost edge-on face on `segment_quad`'s exact test. [#3887](https://github.com/neilsh/stunt-reel/issues/3887)'s go/no-go bar was a LOCATION 1300 median saving of at least 1 ms, above the paired-control spread, in all five rounds, with POLICE median at most 0.5 ms slower; B only if it beat A in every round. A met it: median 1.715 ms against a 0.161 ms control spread, saved in all five LOCATION rounds, POLICE median 0.325 ms faster, and A beat B in every LOCATION round.
- **Lives in** [GPU time of a modern-look frame](../../../research/render-perf/modern-gpu-frame.md#instanced-outline-early-exit).
