# Journal

## 2026-12-02: an on-disk wgpu pipeline cache on lavapipe and the RTX 4070

- **Question**: does a wgpu `PipelineCache` kept on disk cut a one-tick render's start-up on lavapipe and on the GPU, with byte-identical output?
  #1629 measured `RenderPipelines::build` at about 1.68 G main-thread instructions on every run, and no crate used a pipeline cache.
- **Method**: the draft in [`pipeline-cache.patch`](pipeline-cache.patch) (commit `668284b`, on `main` at `33c2e1d`) opens a `PipelineCache` after the device, when the adapter offers `Features::PIPELINE_CACHE` (Vulkan), seeded from one file per adapter key (`wgpu::util::pipeline_cache_key`), driver and shader-source hash; passes it to every render pipeline; and writes the data back when it differs from what was loaded.
  `STUNT_PIPELINE_CACHE` names the directory (default `pipeline-cache/` beside the executable) or turns it off with `off`.
  Variants: `before` (`33c2e1d`), `off`, `cold` (an empty directory each run, so the run loads nothing and writes the file) and `warm` (a directory primed by one untimed run per film).
  Every run is `stuntreel corpus/stisldem/VAULT/<FILM>.FLM --all corpus/stisldem/VAULT/<FILM>.ALL --sidata corpus/siarchive/Developer/FreeFlight/SIDATA --headless --at-ticks 0 --out-dir <fresh>` for CTRY and INTRO, seven interleaved rounds, wall time around the process; a store's hash is the first 16 hex digits of the SHA-256 of the `sha256sum` listing of `frames.zst`, `layers.zst`, `palettes.zst` and `shapes.zst`.
  - Lavapipe: a cloud container (4 vCPUs, load average near 0.5 at the start), Ubuntu's `mesa-vulkan-drivers` `25.2.8-0ubuntu0.24.04.5` through `VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json`, release builds; a fifth variant, `mesa-cold`, ran `off` with `MESA_SHADER_CACHE_DISABLE=true`.
    Raw times in [`one-tick-lavapipe.csv`](one-tick-lavapipe.csv).
    Main-thread instructions: one `valgrind --tool=callgrind` run per film of `off` and of `warm`, read as the inclusive Ir of `stuntreel::main` and `RenderPipelines::build` from `callgrind_annotate --inclusive=yes`.
  - GPU: the RTX 4070 laptop (NVIDIA GeForce RTX 4070 Laptop GPU, Vulkan; Windows), each commit exported with `git archive` and built with `cargo build --release --locked`, timed with a `Stopwatch` around the process.
    Raw times in [`one-tick-gpu.csv`](one-tick-gpu.csv).
- **Result**: lavapipe keeps nothing in the cache: the saved file is 96 bytes, wgpu's header and Vulkan's, and stays so after warm runs.
  Main-thread Ir is unchanged by it: `RenderPipelines::build` is 1.679 G `off` and 1.679 G `warm` on CTRY, 1.685 G and 1.685 G on INTRO (`stuntreel::main` 1.975 G both on CTRY, 3.845 G both on INTRO).
  Of CTRY's build, 1.51 G is inside lavapipe's pipeline creation, called from `wgpu_hal`'s `create_render_pipeline` (11 pipelines), and 0.11 G is `compile_stage`, naga's SPIR-V output for the 22 stages.
  Lavapipe one-tick wall time, median and range over seven runs:

  | Film | `before` | `off` | `cold` | `warm` | `mesa-cold` |
  |---|---|---|---|---|---|
  | CTRY | 0.506 s (0.482–0.541) | 0.506 s (0.478–0.551) | 0.508 s (0.494–0.593) | 0.500 s (0.470–0.529) | 2.683 s (2.600–2.698) |
  | INTRO | 0.856 s (0.771–1.071) | 0.818 s (0.758–0.896) | 0.821 s (0.786–0.989) | 0.777 s (0.746–0.858) | 2.165 s (2.080–2.384) |

  On the RTX 4070 the driver does fill the cache: one 359,684-byte file, `wgpu_pipeline_cache_vulkan_4318_10336_…`.
  One-tick wall time, median and range over seven runs (`before`'s 0.723 s on CTRY is the session's first run):

  | Film | `before` | `off` | `cold` | `warm` |
  |---|---|---|---|---|
  | CTRY | 0.381 s (0.373–0.723) | 0.373 s (0.367–0.386) | 0.388 s (0.382–0.405) | 0.373 s (0.365–0.388) |
  | INTRO | 0.531 s (0.525–0.533) | 0.535 s (0.526–0.548) | 0.546 s (0.539–0.561) | 0.536 s (0.522–0.546) |

  Every store is byte-identical across variants on each adapter: lavapipe CTRY `5e364f5eb9d72d83` and INTRO `a55ba5a4850fbd65`, RTX 4070 CTRY `beb077181c4b0a12` and INTRO `027458325ac0d06f`.
- **Verdict**: rejected; the code is not merged.
  On lavapipe the cache holds no pipeline data, Callgrind counts the same pipeline build with it, and the warm medians' ranges overlap `off`'s; INTRO's 0.041 s lower warm median is not backed by any change in instructions.
  On the RTX 4070 the warm median equals `off`'s on CTRY and is 0.001 s higher on INTRO, while `cold` costs 0.010 to 0.015 s for writing the file.
  The compile cost a cache could save is already cached by the drivers: Mesa's own shader disk cache (`~/.cache/mesa_shader_cache`) is what separates the 0.5 s CTRY run from the 2.7 s one with it disabled, and with that cache warm lavapipe's pipeline creation still counts 1.51 G on CTRY's main thread, which its Vulkan pipeline cache does not hold.
  NVIDIA's driver keeps a shader cache of its own, which is likely why a warm wgpu cache adds nothing there; that was not tested with the driver's cache off.
- **Lives in**: [`research/render-perf/lavapipe-render-time.md` § Ruled out](../../../research/render-perf/lavapipe-render-time.md#ruled-out).
