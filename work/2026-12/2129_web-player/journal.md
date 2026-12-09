---
title: "Web player phase 0 spike: CTRY in a browser"
date: 2026-12-09
issue: 2134
---

# Web player phase 0 spike: CTRY in a browser

Phase 0 of [`plan.md`](plan.md) (#2134).
The spike's code is [`spike.patch`](spike.patch), against `09302c7`; it is not merged, and phase 1 lands its `stunt-render` changes properly.

## What the spike did

- `stunt-render`: wgpu's `fragile-send-sync-non-atomic-wasm` on wasm32; `Renderer::on_surface`, which opens a renderer on a surface, adapter and device the caller acquired; `acquire_async`, the acquisition policy without `pollster`; pipelines built serially on wasm (the `thread::scope` jobs run inline there).
- `stunt-core`: a `clock::Instant` that never advances on wasm, so `std::time::Instant` (which panics on `wasm32-unknown-unknown`) is compiled out (D11).
- A `stunt-web-spike` cdylib: builds `CTRY.FLM`'s scene from bytes (its own `CTRY.ALL`, the island read from the kit's `PLAYONE.EXE`, `PFONT.BIN`) with `FilmScene::load_with_timeline`, opens the renderer on a canvas, draws on `requestAnimationFrame`, and rebuilds the renderer over the loaded scene to switch looks (classic, modern, diagnostic), keeping the device.
- A bare page that fetches the four kit files and logs each timing.

Open models were not drawn in the browser: their loading (`data/open`, glTF fitting, cels) lives in `stunt-cli`, which phase 1 moves.
Their cost was measured natively instead (below).

## Pictures

All three looks draw in one browser, headless Chromium on a CPU WebGPU adapter, at 960x540.

![CTRY classic look in the browser](images/spike-ctry-classic.png)
![CTRY modern look in the browser](images/spike-ctry-modern.png)
![CTRY diagnostic look in the browser](images/spike-ctry-diagnostic.png)

## Measurements

Chromium 1243 headless in the cloud container, WebGPU on its CPU (Vulkan software) adapter; no GPU.
Load times below exclude network latency: the page was served from disk.

| Item | Budget | Measured |
|---|---|---|
| wasm, gzipped (`-9`), release, no `wasm-opt` | at most 4 MB | 596 KB (2.04 MB raw); JS glue 73 KB raw |
| Kit files for CTRY (FLM, ALL, EXE, font) | — | 181 KB raw |
| Open-model assets, deflated | at most 3 MB | not re-measured; `data/open` tables are 59 KB gzipped, the packs the plan counts are about 2.3 MB |
| First frame, page start to first drawn frame | at most 5 s | 0.18–0.24 s (wasm fetch and compile about 0.1 s, scene build about 50 ms, adapter and device about 20 ms, renderer open about 15 ms) |
| World build per film (own `.ALL`) | at most 1 s | about 50 ms in wasm (scene build); natively 9 ms scene, 5 ms world |
| World build per film (open models forced) | at most 1 s | not in wasm; natively the scene build is 86 ms but the whole run takes 4.1 s against 0.41 s with the `.ALL`, so loading the open models costs about 3.7 s natively |
| Look switch (renderer rebuild) | — | 6–18 ms synchronous; the next few frames ran slower (up to about 0.3 s CPU per frame) while the browser compiled the new pipelines |
| Frame rate | 60 fps classic, 30 fps modern on an integrated GPU | not measurable here: a CPU adapter ran 10–40 fps and says nothing about a GPU; needs the owner's machines |
| Memory | at most 512 MB | not measured |

## On the owner's GPU

Chrome 158 on Windows, NVIDIA GeForce RTX 4070 Laptop GPU, 960x540, about 15 s per look (2026-12-09).

- `clip-distances` offered, so every look draws.
- 60 fps in classic, modern and diagnostic once warm; the first 2 s window ran at 1.5–43 fps while pipelines compiled.
- Scene build about 20 ms, first adapter and device 182 ms (cold), renderer open 8–10 ms; look switch 2.5–7.8 ms, then a 2 s window at 11–44 fps.
- CPU per frame 1.5–3.3 ms, but it rose by 0.2–0.4 ms every 2 s in every look without levelling off: something grows per frame, for phase 1 to find.
- Firefox is not installed there, and Safari does not run on Windows; both remain untested.

## Browser features and limits

- Chromium offers `clip-distances` (also on its CPU adapter), so `mode13h.wgsl`'s `enable clip_distances;` compiles and every look draws.
- Safari and Firefox were not testable in the container.
  WebKit's position on the feature was positive and Mozilla's deferred when Chrome shipped it (Chrome 131); shipping status there is unconfirmed.
  The spike page prints `clip-distances offered: true|false` so the owner can check each browser.
- Requested limits (downlevel defaults raised to the adapter's resolution): 4 storage buffers per stage, 12 uniform buffers per stage, 4 bind groups, 2D textures up to 8192, buffers up to 256 MiB.
  The 4 storage buffers per stage is the downlevel default and fits WebGPU's core minimum (8).

## Findings for phase 1

- The renderer itself needs little for the web: the four changes above, about 135 added lines in `stunt-render` and `stunt-core`.
- Configuring a surface resizes its canvas to the configured size (1x1 at open), so the page must keep its own canvas size and pass it to `resize`.
- Pipeline compilation is lazy in the browser: the rebuild returns in milliseconds but the first frames after it stall; a look switch should show a brief "switching" state, or pre-warm pipelines.
- Open-model loading is the budget risk, not the renderer: about 3.7 s natively before the wasm slowdown.
  Phase 1 should profile it (glTF parse and fit per row) and expect to bake the fitted meshes (D3's fallback) or load lazily.
- Headless Chromium in this container presents WebGPU only with `--enable-unsafe-webgpu --use-angle=vulkan --enable-features=Vulkan --disable-vulkan-surface`; with SwiftShader flags the GPU process cannot create the swap-chain image and destroys the device.
  Screenshots there do not show WebGPU canvases; read the canvas with `toDataURL` in the same task as the draw.
  This recipe can carry a Playwright smoke test (the plan's CI risk).

## Not done

- Safari and Firefox (Chrome on a GPU is measured above).
- CTRY with open models forced in the browser: needs phase 1's loading library; measured natively only.
- The open-asset size (not re-measured) and memory (not measured).
- Whether the deployed site serves the kit and whether Pages gzips a `.zip`: not checked; the kit is not deployed yet (#1918).

## Verdict

Go, conditional on the rows still unmeasured (memory, open-model load) and on Safari and Firefox; Chrome on a GPU holds 60 fps in every look.
The wasm size, first-frame and own-`.ALL` world-build budgets are met by a wide margin, and every look draws in headless Chromium on a CPU adapter.
Change for phase 1: treat open-model loading time as the main risk, and keep the clip-distances shader variant contingent on the owner's Safari and Firefox results.

## Phase 1: the open-model load profiled (#2135)

`CTRY.FLM` with `--force-open-models`, one still at tick 100, release build, in a 4-core cloud container (slower than the spike's: 8.0 s with open models against 0.64 s with the `.ALL`, so about 7.3 s of open-model load).
Callgrind put 79% of the run's instructions in `read_open_models`, and 90% of those in `nearest_index_in`, which converted all 200 palette entries to `OKLab` for every triangle it snapped.
glTF import, PNG decode included, was about 1% of the run; the fitting proper (`load_glb` less the snap) about 4%.

The fix converts the palette once per thread and memoises each snapped colour.
The run then takes 1.04 s, so the open-model load is about 0.4 s, and the frames, layers and palettes it writes are byte-identical to before.
What remains of the load: the snap's memo misses, `generator_mesh` and `crease_normals` (about a fifth each of what is left), `IslandPalette::recolour`, and the glTF import.

Bake-or-fit: fit at run time.
The plan bakes only if the browser load stays over 1 s after cheap fixes; at 0.4 s natively, wasm's usual 1.5 to 2x puts it near 0.6 to 0.8 s.
The browser figure itself waits for the loader to move into `stunt-scene`, since the open-model loader still reads files in `stunt-cli`.
