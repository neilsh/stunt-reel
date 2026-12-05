# Plan: build the renderer's pipelines in parallel

**Issue:** [#1787](https://github.com/neilsh/stunt-reel/issues/1787).
**Goal:** cut `renderer_open` on lavapipe by creating the render pipelines on several threads at once, with the render stores byte-identical.

## What the spike measured

A cloud session (4 vCPUs, Ubuntu `mesa-vulkan-drivers` `25.2.8-0ubuntu0.24.04.5`), `main` at `046c7dc`, `INTRO 12..=20`, `--software-only --video`, warm Mesa shader cache, temporary `eprintln!` timers in `Renderer::offscreen` and `create_pipeline`, one run each:

| Look | Adapter + device | `RenderPipelines::build` | Rest | `renderer_open` |
|---|---|---|---|---|
| modern | 43 ms | 990 ms (22 pipelines) | 6 ms | 1,040 ms |
| mode13h | 41 ms | 476 ms (13 pipelines) | 0 ms | 518 ms |

Each `mode13h.wgsl` scene pipeline costs 40 to 110 ms alone, though most share one vertex and fragment entry and differ only in depth, cull or write-mask state: lavapipe compiles each pipeline's shaders whole.
The shader module parse is 12 ms; the bars, sky and particle pipelines are under 10 ms each.

Spawning five of the modern look's scene pipelines (ground, base, terrain, sprite, decal) on `std::thread::scope` threads built all five in 118 ms against 431 ms in series (one run; step 2 repeats it).

## Options weighed

- **wgpu `PipelineCache`:** ruled out by #1658: lavapipe stores nothing in it, and on the RTX 4070 a warm run is no faster ([`lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md)).
- **Lazy creation:** saves only pipelines a film never draws, which most films do draw (sky, ground, base, decal, edges, shadows); it adds a `&Device` and a once-cell to each draw path for a gain the spike cannot bound. Not taken.
- **Fewer pipelines:** most scene pipelines differ only in depth compare, depth write, bias, cull or write mask, and wgpu has no dynamic state for any of these, so they cannot be merged into one.
- **Parallel creation:** taken. Pipelines should be identical whatever thread builds them, so the stores are expected not to change; step 3 checks.

## Steps

1. **Parallel build.**
   In `RenderPipelines::build` (`crates/stunt-render/src/pipeline.rs`), create the pipelines inside one `std::thread::scope`: spawn each scene pipeline, and each look-only group (`ShadowPipelines`, `SpritePipelines`, `ParticlePipelines`, `LampGlowPipeline`, `ActorPaintPipelines`) as one job, then join.
   The shared layouts and the scene shader module stay on the calling thread; the shadow, sprite, particle and lamp-glow groups build their own layouts on their workers.
   A join that panics re-raises the worker's panic (`std::panic::resume_unwind`), so a validation error still fails as today.
   `Renderer::offscreen` and `Renderer::surface` both build through `build`, so the window path changes too; only the offscreen path is measured.
   `sun_depth_pipeline`, labels and the post chain are built in `Renderer::offscreen`/`surface`, outside `build`; leave them unless the timing shows them above 20 ms.
2. **Measure.**
   `--report-timing` on `INTRO` and `CTRY`, modern (default extras and `--sun-shadows`) and mode13h, before and after, three runs each in interleaved order on lavapipe, with peak RSS; acceptance as the issue: `renderer_open` down by about 0.5 s modern and 0.2 s mode13h.
3. **Stores.**
   `--out-dir` renders of `INTRO` and `CTRY` short spans before and after, `diff -r` byte-identical; no lavapipe repin should be needed, and a changed pin is a bug.
4. **Record.**
   A row in [`lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md) § 1 with the measured cut, and the per-pipeline costs above as its evidence; journal in this folder.
5. **Ship.**
   `mise run check`, fresh review, PR, merge when CI is green and the review is clean.

## Risks

- The renderer builds for native targets only (no wasm in `stunt-render`), where `std::thread` and wgpu's `Send + Sync` handles hold.
- wgpu error scopes are per thread: nothing pushes one around `build` today, but one added later would miss errors raised on the workers. A worker's panic re-raises only after the scope has joined the others.
- Many concurrent lavapipe compiles raise peak memory; step 2 records it.

- wgpu's Vulkan, DX12 and Metal backends allow concurrent pipeline creation on one device; if a GPU driver serializes it, the change costs only the thread spawns there.
- A 4-vCPU machine runs 13 to 22 compile threads over 4 cores; they finish in about the slowest pipeline's time times the oversubscription, so a pool is not worth its code unless step 2 shows otherwise.
