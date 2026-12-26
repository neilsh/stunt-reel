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

Bake-or-fit: fit at run time (superseded by the wasm entry below).
The plan bakes only if the browser load stays over 1 s after cheap fixes; at 0.4 s natively, wasm's usual 1.5 to 2x puts it near 0.6 to 0.8 s.
The browser figure itself waits for the loader to move into `stunt-scene`, since the open-model loader still reads files in `stunt-cli`.

## Phase 1: the open-model load in wasm (#2135)

Measured with [`load-bench/`](load-bench/), which calls `stunt_scene::island_features::load_open_models` on a `MemSource` read from one stored (uncompressed) zip of `data/open` and `assets/packs` (75 MB), natively (`cargo build --release`, LTO, one codegen unit) and as a bare `wasm32-unknown-unknown` module under Node 22.23 (V8, the engine Chrome runs).
Tree: `main` at `2edd16d`, in a 4-core cloud container.
Each run times three loads in one process; the first wasm load includes V8's tier-up, so it is what a page sees once.
`DIGEST=1` prints an FNV-1a digest of the loaded models' `Debug` text (features, props, shapes, hills, palette and cels sorted by id); every row below gave `6e4b3dea382af479` over 531,193,036 bytes, so no change moved the output.

| Tree | Native loads (s) | Wasm loads (s) |
|---|---|---|
| `main` | 3.28, 2.90, 2.87 | 14.4, 8.6, 8.7 |
| + each model's extent once per split | 1.08, 1.04, 1.02 | 2.20, 1.82, 1.80 |
| + decoded textures and recolours memoised | 0.91, 0.92, 0.88 | 1.71, 1.25, 1.22 |

The load has grown since the entry above measured about 0.4 s natively.
Callgrind on `main` (one native load, 48.6 G instructions) put 92.7% in `apply_prop_assets`, most of it in `stretch_ratio`: `compose_masses` scores every model against each of a mass's lot grids (up to 16) and then each lot, and `stretch_ratio` walked the model's triangles for its bounds on every call.
Taking each model's extent once cut the load to 12.3 G instructions.
Of the 9.2 G left after the memos: generator meshes (`props_of`) 31%, `load_glb` 27% (PNG decode about 5% of the whole), the snap 12.7%, cloning cached meshes into each prop 9%, and `OpenModelMesh::fitted` 9%; none is a cheap fix on its own.
Comparing the snap's cached palette as bytes rather than tuple by tuple was tried and dropped: 0.88, 0.89, 0.85 s natively and 1.73, 1.34, 1.32 s as wasm, no gain over the row before.

Bake-or-fit, by the plan's rule (bake when the browser load stays over 1 s after the cheap fixes): bake.
The first wasm load is 1.7 s and the warm ones about 1.2 s.
They were taken under Node, whose V8 differs in version from a browser's; a margin of 0.7 s over the 1 s budget is wider than that is likely to close, but no browser was measured.

## Phase 1: what a bake of the fitted models costs (#2369)

Tree: `main` at `a20f587` with serde derives on the open-model types and a `postcard` encoding of `OpenModels` (its cels sorted by id), in a 4-core cloud container.
The fit has grown since `2edd16d`: 1.36 s natively here against about 0.9 s there.
The bake round-trips: the decoded models equal the fitted ones (`PartialEq`), once `PlaneSpec`'s three `skip_serializing_if` fields were written unconditionally, since `postcard` cannot read a field that was left out.

| Measure | Figure |
|---|---|
| Baked size | 176,141,651 bytes (props 173.3 MB, features 2.7 MB, the 16 cels 66 KB) |
| Compressed | 25.7 MB with `gzip -9`; 10.2 MB with `xz -6`, which a browser cannot decode |
| Meshes in the props | 2,380 meshes, 2.17 M triangles; 904 distinct meshes holding 1.70 M triangles and 138 MB, so sharing equal meshes saves about a fifth |
| Inputs before fitting | the 241 cached pack models 23.2 MB (283 k triangles); the generator meshes 10.0 MB distinct (148 k triangles) |
| Decode, natively | 0.10 s, against 1.36 s for the fit in the same test run (release, from the disk) |
| Decode, wasm under Node | 107-118 ms; the same module's fit took 2.39, 1.63 and 1.98 s, and fit plus bake 2.49 s |

The fitted geometry is mostly unique: a city mass merges many lot models into one mesh, so the props hold four to five times the triangles of their inputs (five counting every prop, four counting distinct meshes).
A bake that ships the fitted models therefore trades a 1.6-2.4 s fit for a download of about 26 MB gzipped, against about 1.3 MB for the glTF files and tables the fit reads.
The wasm figures came from [`load-bench/`](load-bench/) with `bake` and `decode` exports added, which land with the encoding's code; its path to `stunt-scene` was fixed here (it pointed one folder short).

## Phase 1: the worker's handoff measured (#2369)

The owner chose ADR 0068's worker on 2026-12-10.
`stunt_scene::handoff` encodes the fitted models with `postcard` by reference (no clone) and decodes them; a test checks the committed models decode equal to the fit.
[`load-bench/`](load-bench/) gained `fit`, `encode` and `decode` exports; under Node 22.23, on `main` at `32f8bdf` plus this change, in a 4-core cloud container:

| Step | Where ADR 0068 runs it | Times as wasm under Node (ms) |
|---|---|---|
| Fit | worker | 1,975, 1,366, 1,403 (load loop); 1,429 (`fit`) |
| Encode, 176,141,847 bytes | worker | 310, 220, 113 |
| Decode | page | 109, 100, 87 |

The player's release wasm (`cargo build --release -p stunt-player-wasm`) grows from 3,926,533 bytes on `32f8bdf` to 5,778,584 with this change (1,114,098 to 1,548,826 with `gzip -9`).
The same build with `fit_open_models` returning a byte instead of encoding is 5,731,890 (1,537,918 gzipped), so the open-model loader it links in is 1,805,357 bytes (423,820 gzipped) and the encode path 46,694 (10,908 gzipped), which is `postcard`'s encoder together with the `Serialize` code derived for every open-model type; the decoder and the `Deserialize` code join when the page links them.

## Firefox (#2176)

The player on `site/player/` (not the spike, which it replaced), timed by [`browser-bench/`](browser-bench/): Puppeteer drives the page, wraps `requestAnimationFrame` to log each frame's time and the JavaScript time inside it, and reads each look's status line (load and look-switch times are the page's own).
Firefox 162.0 headless on Linux, in a 4-core cloud container, WebGPU on its CPU (lavapipe, Vulkan) adapter, canvas about 490x370; `main` at `9bf8ccd`.

WebGPU prefs:

| Prefs | Result |
|---|---|
| none | no `navigator.gpu`: the page says the browser has no WebGPU |
| `gfx.webgpu.ignore-blocklist` only | the same |
| `dom.webgpu.enabled` only | `navigator.gpu` but no adapter (lavapipe is blocklisted) |
| both | adapter offers `clip-distances`, and every look draws |

On lavapipe, then, Firefox needs no shader variant; on the owner's Windows laptop it does (below).

| Measure | Firefox 162, lavapipe |
|---|---|
| First load, page start to the film's status line | 0.59-1.9 s wall; first frame at 0.47-1.8 s; CTRY's own load 31-41 ms |
| INTRO load | 425-457 ms |
| Look switch, CTRY | modern 100-175 ms, diagnostic 19-30 ms |
| Look switch, INTRO | classic 430-435 ms, modern 1.18-1.22 s, diagnostic 434-513 ms |
| Frame rate, classic | 57-60 fps (CTRY and INTRO) |
| Frame rate, modern | CTRY 5-136 frames in 6 s across two runs (1-23 fps), INTRO 30 fps |
| Frame rate, diagnostic | 55-60 fps |
| JavaScript per frame | median 2-5 ms, 95th percentile 3-8 ms; Firefox rounds `performance.now` to 1 ms |
| Growth, 30 s of CTRY classic | median 2-3 ms throughout, 46-59 fps over two runs: no steady rise like Chrome's on the GPU |

The 2 s after a switch to modern often drew no frame at all while Firefox compiled the pipelines, as Chrome did.
A CPU adapter says little about a GPU's frame rate; Chromium 158 on the same container and adapter, run by an earlier draft of the script, managed 0-60 fps (CTRY modern drew nothing for 8 s) with JavaScript medians up to 185 ms, so these figures compare browsers' overhead here, not their speed on a GPU.

### On the owner's laptop

Windows 11, NVIDIA GeForce RTX 4070 Laptop GPU (driver 32.0.16.2140) beside an AMD Radeon integrated GPU; the same script, headed, at `5e00572`, whose player code is that of `9bf8ccd`.

There Firefox 162.0's adapter offers no `clip-distances`, with or without the two prefs (WebGPU is on by default there), so the page stops at "This browser's WebGPU lacks the clip-distances feature the player needs" and nothing draws.
Its other features match the Linux list; its adapter info is blank, so which GPU it picked is unknown.
The player therefore needs the clip-distances shader variant the plan lists under Risks to run in Firefox on this machine, and likely on Windows generally (one machine tested): noted on #2136.

Chrome 158.0.8127.108 picked the integrated GPU by default (`amd`, `rdna-2`) and the RTX (`nvidia`, `lovelace`) with `--force_high_performance_gpu`; both offer `clip-distances`.
On the RTX every look held the display's 164.7 Hz:

| Measure | Chrome 158, RTX 4070 Laptop |
|---|---|
| First frame | 1.14 s from page start (0.97 s on the integrated GPU); CTRY's own load 31 ms |
| INTRO load | 232 ms (integrated GPU) |
| Look switch, CTRY | modern 62 ms, diagnostic 12 ms |
| Look switch, INTRO | classic 221 ms, modern 612 ms, diagnostic 247 ms |
| JavaScript per frame | median 0.9-2.2 ms, 95th percentile at most 3.5 ms |
| Growth, 30 s of CTRY classic | 824-825 frames per 5 s window, median 1.0-1.2 ms: no rise, unlike the spike's 0.2-0.4 ms per 2 s |

The switch to CTRY's modern look drew no frame for 2 s on both GPUs, as in most runs above; shader compilation is the likely cause, not measured.

## Film picker step 1: the catalogue and the load sweep (#2413)

`mise run film-catalogue` wrote [`data/films/catalogue.csv`](../../../data/films/catalogue.csv) from the `corpus-community-films-all` archive: 407 distinct films in 421 files.
Of those, 296 bind only stock shapes, 98 bind custom shapes, two have no actors (`POST`, `YTINTRO`) and one does not read (`SR71FLM`), as the plan counted.
The other ten are the retail game's own `VAULT/` films, matched by hash; two of them (CTRY, INTRO) are the kit's.

Sorting by hand ([`sources.toml`](../../../data/films/sources.toml)): every film's credits text was searched for "Disney".
- **Marked `disney`** (12): the eight 1992 promo reels `SIDEM1D`/`SIDEM1S` (one script), `SIDEM2D`, `SIDEM2S`, `SIDEM3D`, `SIDEM3S`, `SIDM3AD`, `SIDM3BD` and `SIDM3CD`, whose credits read "(C) DISNEY 1992", "DISNEY INTRO REEL" or "WALT DISNEY" or share those reels' lines; and four tutorials by Disney Software staff whose credits read "(C) Disney" (`FLMOnly/REALISM`, `FIND&HIT`, `DRIVING`, `BOMBING`).
- **Marked `unknown`** (1): `FLMOnly/REMOTE`, a lesson film by the Disney BBS sysop with no copyright line.
- **Left `community`**: `BRETT` ("(C)Copyright 1994" by two private authors), `SIFA1`/`SIFA2` (1997 story films with no studio credit) and the films that only name Disney in their story or thanks (`REVENGE`, `ZERO`, `BEARS`, `DAGS09` and others).

So 283 films are hosted: 16.4 MB gzipped, 76.7 MB raw.
Of them, 150 use at least one stock shape the #2272 audit graded `wrong-kind`.

`mise run film-sweep` loaded each stock-only community film headless on the kit island with `--force-open-models` and drew its middle tick.
The first run, before the hand sort, took all 296 in 282 s on four cores (`--jobs 4`); the run recorded in [`loads.csv`](../../../data/films/loads.csv), at `4ffefde`, took the 283 community films in 268 s.
Every film loaded both times, so no failure kind needed a bug issue.
A load took a median 2.6 s and at most 15.1 s (`BACKSTAB`), and peaked at a median 568 MiB and at most 1,034 MiB (`ACCIDENT`, then `MAMMOTH2` and `END3`), one software-drawn frame included.
The ten contact sheets of the first run (30 stills each, 26 on the last) were posted in the project thread; by eye no still shows a missing or broken model.
Four middle ticks drew one flat colour (`SAVAGES`, `PREVW`, `HANGIN`, `STALK`): stills at a quarter and three quarters of each showed the island, actors and credits, so those ticks are black cards or a camera inside a shape, not failures.

The hosted films bind 781 stock ids; ten have no `data/open/props/` row, and each draws (read from `OpenModels::lookup` and `open_model_sprites`, the explosion checked in a render):
- `0x0108` to `0x010C` (`EXP4.BIN` to `EXP8.BIN`, in 116 to 40 films each) and `0x3A80` (`SMOKE.BIN`'s column, 112 films) are sprite-only shapes: they draw the pack's explosion and smoke cels at the game shape's size (`EXPLOSION_SHAPES`, `SMOKE_SHAPES`).
  `MIG` at ticks 745 and 760 shows `0x0108` as a fireball where its `.ALL` draws one, the open one smaller and without the game cel's smoke.
- `0x0102` (`BOMB1.BIN`, 30 films), `0x0103` (`AIM-7.BIN`, 41), `0x3E17` (10) and `0x3F39` (11) draw as their `shapes.csv` catch-all box in their colour family (gray, gray, gray, shadow).

## Film picker step 2: open models in Chrome (#2136)

The player now fits the open models in a worker (ADR 0068) and plays a film with no `.ALL` on them, and the kit films switch between their own shapes and the open models (D12).
Measured on `d2f5f63` plus this change, in headless Chromium 158 with WebGPU on lavapipe (a software GPU, so GPU memory is the GPU process's CPU memory), in a 4-core cloud container, from the built site served by `astro preview`; one run each.

**The open-assets zip**: `mise run open-assets` lists the 241 files the fit reads (`stunt-open-assets`) and adds 19 licence files and `PACK.toml`s and a `CREDITS.md`: 261 files, 6,556,537 bytes deflated, against the plan's 3 MB budget.
The 23 posed people GLBs (`quaternius/posed/`, about 353 kB raw and 177 kB deflated each) are 4.07 MB of it and the smoke PNGs 1.21 MB; resizing the PNGs at build, which the plan proposed, is not done.

**The fit, in the worker**: the zip's fetch took 85 ms (same machine), the fit 1,109 ms and the open models were on the page 4.5 s after it started, the rest being the worker's start and the module's instantiation; the worker's wasm heap reached 252 MiB, freed when it closes.
The encoded models are 49.8 MB and decode on the page in 165 ms.

**Films** (`filmLoadMs` is the load on the page's thread, the heap the page's wasm memory, which grows and never shrinks; RSS sums Chromium's processes by type):

| Step, in order | Load on the page | Page wasm heap | Renderer RSS | GPU process RSS |
| --- | --- | --- | --- | --- |
| CTRY, own `.ALL`, classic | 109 ms | 110 MiB | 301 MiB | 175 MiB |
| CTRY switched to open models | 450 ms | 253 MiB | 378 MiB | 188 MiB |
| INTRO, open models | 1,917 ms | 400 MiB | 527 MiB | 207 MiB |
| `ACCIDENT` (20,998 ticks), script on open models | 12,517 ms | 1,102 MiB | 1,173 MiB | 368 MiB |
| `BACKSTAB` (62,631 ticks), script on open models | 15,712 ms | 1,562 MiB | 1,551 MiB | 413 MiB |
| `BACKSTAB` switched to the modern look | 26,549 ms | 1,562 MiB | 1,821 MiB | 520 MiB |
| CTRY, open models, modern | 3,410 ms | 1,805 MiB | 1,847 MiB | 525 MiB |

So CTRY on open models stays within the plan's 512 MB of wasm heap plus GPU (253 MiB plus 188 MiB), INTRO does not (400 MiB plus 207 MiB), INTRO's load is over the 1 s rule, and the two long community films are far over both: the cost grows with the film, not only with the island and the models, as the plan had assumed.
Natively (`stuntreel --force-open-models --report-timing`, release build) the cause shows: CTRY's world holds 350 static props and builds in 24 ms, `ACCIDENT`'s 112,402 props in 6.4 s and `BACKSTAB`'s 120,284 props (96,172 un-baked nodes on 1,005 shared meshes) in 8.9 s, about 140 million instanced vertices each.
The kit island is the same for all three, so the world's size follows the film; which film data adds the props (most likely the island's level-of-detail cut taken over the film's whole camera path) was not traced.

## 2026-12-11: quality presets (#2137)

The modern look's Quality select (Low, Standard, High) in PR 2432 was timed in headless Chromium 158 with WebGPU.
Chrome's adapter reported `swiftshader` (its software GPU), not lavapipe, so these are relative costs only, not weak-GPU results.
The run was in a 4-core cloud container, from the built site served by `astro preview`, one run each.
The bench is `browser-bench/drive.mjs`, which now times modern CTRY and INTRO at each preset.
Raw results are in `images/2137-quality/result.json`.

| Film, preset | Loaded in | First 2 s fps (JS median) | Next 6 s fps (JS median) |
|---|---|---|---|
| CTRY, Standard | 207 ms | 24.5 (20 ms) | 2.7 (364 ms) |
| CTRY, Low | 411 ms | 21.8 (11 ms) | 3.3 (327 ms) |
| CTRY, High | 402 ms | 26.0 (9 ms) | 2.8 (367 ms) |
| INTRO, Standard | 1305 ms | 30.9 (28 ms) | 30.3 (29 ms) |
| INTRO, Low | 1313 ms | 28.7 (28 ms) | 33.1 (28 ms) |
| INTRO, High | 1156 ms | 30.5 (26 ms) | 34.6 (27 ms) |

Every CTRY run drops to about 3 fps in its second window whatever the preset.
The cause is likely shader compilation, not measured.
INTRO held about 30 fps at all three presets in this one run, so the run shows no frame-rate difference between presets.
The expected saving at Low (detail, bloom and antialiasing) needs a weak GPU to show, and none has been measured yet.

Same-tick pictures: `browser-bench/quality-shots.mjs` pauses CTRY in the modern look, then switches Standard, Low and High in turn.
The time readout is 0.30 s before and after each switch (`images/2137-quality/paused-log.json`), so the three frames in `CTRY-modern-presets-same-tick.png` are at one tick.
Low drops the ground's detail, and High shows the cloud layer.

## Film picker step 5: your own files and the game folder (#2416)

Your files opens a folder (or a drop, folders included) holding the game or films with their `.ALL`s; the game's `RES` files draw any film's stock shapes, ahead of the open models, and Disney's films join the library's Your files once the folder holds them.
Measured on `6b1062d` plus this change, in the same headless Chromium 158 on lavapipe, with the patched retail game's 21 `RES` files (6.1 MB) and 11 scripts: the 10 in `VAULT` and `SIFILMS/VAULT/HIGHWAYD` with its `.ALL`; one run.

- **Opening the folder** read the `RES` files into the player and hashed the scripts; the Film menu listed 10 films (counted with the one-entry-per-script-and-`.ALL` rule), `HIGHWAY` and `HIGHWAYD` as one (the same script), taking `HIGHWAYD.ALL`, and the library's Your files the same 10 by their catalogue names.
- **Loads on the game's shapes**: `BALLOON` 276 ms, `LAND` 73 ms, `TRAINTNL` 288 ms; switching a film between the game's shapes and the open models took 181 to 201 ms one way and 305 ms to 2.4 s the other (the open models' own cost, as in step 2).
- **Memory**: the page's wasm heap was 156 MiB with `BALLOON` playing on the game's shapes, against 115 MiB for CTRY on its own `.ALL`; it reached 377 MiB once `BALLOON` had also been drawn on the open models, since the heap never shrinks.
- **Custom shapes**: `VF-1S.FLM` dropped without its `.ALL` draws its 14 custom shapes (`0x7E02` to `0x7E17`) as 1 m wireframe boxes on the game's shapes, and the status line lists them.
- **Not done**: the game's own sound (`SoundBank` reads only an `.ALL`), so a film on the game's shapes plays silent; and the folder is not remembered between visits.

## The clip-distances shader variant in Firefox (#2136)

The player now opens on an adapter without `clip-distances`: the device goes without the feature and `crates/stunt-render/src/shader.rs` builds `mode13h.wgsl` without its clip distances, so the outline lines lose the band around the view (`EDGE_CLIP_BAND`) and a viewer look drops its terrain outlines by placing them outside the view instead.
`?noclip` in the player's address forces the variant where the adapter has the feature, and `window.playerStats.clipDistances` says which the device has.
Checked in headless Firefox 162 with WebGPU on lavapipe (the adapter offers the feature), on the built site served by `astro preview`, CTRY with its own `.ALL` paused at seek values 300, 700 and 1100 in each look (nine canvases each way):

- The variant draws all nine canvases with no WebGPU errors.
- Against the clip-distances device, the variant differs by 0 to 5 pixels of a 320 by 240 canvas in the classic look and by 5 to 629 in the modern and diagnostic looks; in the one inspected (modern, 300) the differing pixels lie along one long line across the ground.
- With `EDGE_CLIP_BAND` set to 1,000,000 on the clip-distances device, all nine canvases match the variant's pixel for pixel, so on these canvases the variant's only difference is the band, which lavapipe's line rasteriser needs ([`lavapipe-line-clip.md`](../../../research/parity/lavapipe/lavapipe-line-clip.md)); a GPU without the feature, such as Firefox on the owner's Windows laptop, is not yet checked.

## The open models' 3.3 s wait traced (#2445)

The player now marks each load stage in `window.playerStats` as `<stage>At`, in ms since the page's navigation started, and as a performance mark of the same name: the page's `main`, `compiled`, `instantiated`, `playerOpen` and `filmLoaded`, the worker's spawn (`fitSpawn`), the worker's own stages (`workerOrigin`, then `workerScript` to `workerEncoded`, sent with its reply on the epoch clock), and the reply's arrival (`openReply`) and decode (`openOnPage`); `openEncodeMs` splits the encode from the fit, which `fit_open_models` now returns unencoded.
Measured on `e0c7794` plus this change, in headless Chromium 158 with WebGPU on lavapipe, in a 4-core cloud container, from the built site served by `astro preview`, with [`browser-bench/load-stages.cjs`](browser-bench/load-stages.cjs): three fresh contexts, each a cold load then a warm reload.
Raw results are in `images/2445-load-stages/result.json` (taken before `workerOriginAt` was renamed from `workerWorkerOriginAt`); an earlier set of three on the same build, without the timer, is in `result-first.json`.

| Stage, ms | Cold (3) | Warm (3) |
| --- | --- | --- |
| Worker spawned, after navigation | 79-183 | 104-312 |
| Worker's script runs, after spawn | 21-28 | 9-11 |
| Page's request reaches it, after the script | 4-66 | 15-25 |
| Module instantiated, after the request | 3-5 | 2-7 |
| Zip fetched and checked, after the request (alongside) | 59-89 | 43-62 |
| Fit | 963-1,024 | 858-1,318 |
| Encode | 74-82 | 80-103 |
| Worker done (encoded), after navigation | 1,291-1,380 | 1,123-1,832 |
| Reply waits for the page's thread | 700-1,109 | 2,723-3,582 |
| Decode on the page | 60-65 | 73-118 |
| Open models on the page, after navigation | 2,052-2,554 | 4,048-5,532 |

So the worker's start and the module's instantiation take about 30 ms together, not the 3.3 s the step 2 entry put on them: the worker is done 1.1 to 1.8 s after navigation, and the rest is its reply waiting for the page's thread.
In `result-first.json` the wait was 1.0 to 3.6 s, and in one cold load the request itself reached the worker 2.3 s after its script ran (`workerRequestAt` 2,438), so that load waited on the page's thread twice, 2.3 s for its request and 1.5 s for its reply: a message posted to a worker that has not started is forwarded by the page's thread.

**What holds the page's thread**: a 10 ms timer on the page misses 1.9 to 4.3 s at a time.
In each cold load the gap starts at 100 to 214 ms, about the first animation frame, ends when the reply is handled, and is followed by another once it is; in each warm load one gap starts 1.05 to 1.24 s after navigation and ends when the reply is handled and decoded.
The long-task observer sees the cold loads' first gaps as 1.8 to 2.2 s tasks and none of the warm loads' gaps.
Temporary probes, not committed: a small message posted just before the fit arrives within 0 to 94 ms, one posted just before the reply waits as long as the reply, and with the animation-frame loop stubbed out the wait shrinks to 0.9 to 1.3 s but does not go away.
One load traced with Chrome's tracing (`devtools.timeline`, `gpu`, `gpu.dawn` and others; the tracing itself delayed the request to 2.3 s after the script ran) shows both kinds:

- At the first animation frame the page's thread waits 1,971 ms in `GpuChannel::CreateCommandBuffer`, a synchronous call to the GPU process, whose main thread is busy for 1,900 ms in one WebGPU flush, 1,840 ms of it in 13 `DeviceBase::APICreateRenderPipeline` calls (lavapipe compiling the film's render pipelines).
- About 1 s later a delayed page task (`task_delay_us` 1,000,000) runs `LayerTreeHost::~LayerTreeHost`, whose `ProxyMain::Stop` waits 1,818 ms while the compositor thread waits in `RasterImplementation::Finish` for the GPU process, then busy for 1,573 to 1,938 ms in a flush that submits the first frame (`Queue::Submit`).

So the traced load, the only direct evidence, shows the page's thread blocked on the GPU process while lavapipe builds the film's render pipelines and submits the first frame, which the untraced runs' timer gaps are consistent with; which `LayerTreeHost` the delayed task destroys was not traced.
How long the wait is on a hardware GPU, where the pipelines and the first frame should cost far less, is not measured here; were it gone, the open models would be on the page about when the worker is done, 1.1 to 1.8 s after navigation in these runs.

**The island's placed ids**: `scenery_shape_ids` over the tree in the kit's `PLAYONE.EXE` (`PlayerIsland::from_exe`, both level-of-detail branches) places 1,504 ids, matching the island census (`work/2026-12/1928_playone-island-models/island-census.md`: 660 near, 856 far).
Of the 2,286 `data/open/props/*.toml` rows with a `generator` (one id each), 1,357 are placed (614 near, 743 far only), using 430 of the 766 generator names (225 near); the other 929 rows are drawn only when a film creates their shape.
Measured with a scratch test (not committed) and a join of its id list with the props tables and `island-shapes.csv`'s `near` column.

**On a hardware GPU**: the same bench on the owner's Legion laptop (`ddf2efc`, installed Chrome 158 headless with `--enable-unsafe-webgpu` in place of the lavapipe flags; adapter AMD RDNA 2, not a fallback adapter), three cold loads and three warm reloads, raw results in `images/2445-load-stages/result-legion.json`:

| Stage, ms | Cold (3) | Warm (3) |
| --- | --- | --- |
| Worker started and module instantiated, after spawn | 13-14 | 7-8 |
| Fit | 804-812 | 748-774 |
| Worker done (encoded), after navigation | 1,193-1,420 | 884-1,236 |
| Reply waits for the page's thread | 0.8-1,019 | 0.1-0.4 |
| Open models on the page, after navigation | 1,494-2,417 | 955-1,305 |

The wait is gone on every warm reload and one cold load; the other two cold loads waited 1,019 and 326 ms, each inside a timer gap that starts at about 1,007 ms (1,412 and 584 ms long) with no long task until the reply's own 70 ms handling at its end; not traced here.
One warm reload also shows a 272 ms gap after the models were on the page.

## Generators built once and films clone only their models (#2446)

`load_props` builds each generator's mesh once per name and clones it for every further row naming it (2,286 rows naming 792 generators); `crease_normals` welds corners through a hash map and precomputes each triangle's turning flag, smooth normals, face normal and corner angles, adding in the order it did, so every normal is bit-identical; and `assemble` clones only the film's actor models and, on the kit island, the scenery models its tree places, not every prop.
`SceneInputs::open_model_props` became an `Option`, so an actor with no model still draws its 1 m box when the film's own list is empty, as it did when the whole list was passed.
The load bench's digest (`DIGEST=1`) is `57f30b7d595ca8b8` before and after, and CTRY's and INTRO's first frames on the kit island are byte-identical PNGs.
Measured on `main` at `9faf1e9` and on this change, in a 4-core cloud container, with [`load-bench/`](load-bench/) on a deflated zip of `data/open` and `assets/packs` (23 MB), and `stuntreel <film> --force-open-models --headless --software-only --report-timing --report-memory --ticks 1`:

| Measure | `main` | This change |
|---|---|---|
| Open-model load, native (3 loads, ms) | 579, 556, 559 | 338, 316, 344 |
| Open-model load, wasm under Node 22 (3 loads, ms) | 972, 722, 726 | 592, 416, 414 |
| `fit`, wasm under Node 22 (ms) | 729 | 407 |
| CTRY on the kit island: `scene_build` (ms), process wall (s) | 111-124, 1.10-1.13 | 87-91, 0.76-0.84 |
| CTRY: resident after the scene is built, peak (MiB) | 192, 422 | 132, 349 |
| INTRO: `scene_build` (ms); resident after the scene, peak (MiB) | 648; 263, 463 | 622; 203, 411 |

Memoising alone took the native load from about 558 to 370 ms, and the faster `crease_normals` the rest; the film figures are the per-film clone's.
`mise run ab` times a film rendered from its `.ALL`, which takes none of these paths, so it was not run.
The bench now passes `load_open_models` its pack order (`PackOrder::default()`), which it had lacked since that argument was added.

## Long films' prop count bounded (#2447)

**Trace** (plan on issue #2447, measured on `main` 153a71c with a scratch instrumentation patch kept in the project files, not committed): `place_props_among` kept both branches of an `SP_1NODE` whenever the film's camera path passed within `lod_reach(max_lod_shift, min_corner_depth, …)` of it, and two things inflated that union on `ACCIDENT` and `BACKSTAB`.
The film's widest lens (shift 3, on 406 and 28 slices; the rest mostly shift 0) set the reach of every eye, about 17 and 25 times the default lens's, and the path was one polyline through all 3,339 and 6,892 slice eyes, so 104 and 141 camera cuts added straight lines (166 and 117 km, 84% and 62% of its length) where no frame ever is.
Every placement sat behind a gate whose both branches were kept; 112,415 and 120,297 placements against 67,995 for the whole tree with every node near.
Ruled out: dedup failure (112,268 and 120,032 distinct shape and position pairs); `scenery_detail` in the classic look (1); line segments within a shot (identical counts with eyes as points and with breaks at 10 m and 50 m jumps); the default lens for every eye (20,877 and 35,989, but a zoomed shot loses subtrees its gate opens); keeping only placements whose gate nodes some whole tick's frame holds (2,764 and 6,172, but 124 of 420 and 269 of 1,253 one-second chunks differ, as the player draws fractional ticks).

**Change**: `scene/projection.rs` `lod_spans` turns the slice cameras into `LodSpan`s, a segment between consecutive cameras unless the second cuts, with the larger lens shift and the smaller corner depth of the two, and a point for a camera no segment touches; `place_props` keeps both branches where some span comes within its own `lod_reach`.
Spans are pruned in runs of 32 by their bounding box and largest reach slope.
`min_corner_depth` now bounds the frame at a 32:9 display aspect, since the Modern and Diagnostic looks widen the 4:3 frame Hor+ (`letterbox::widening`): about 0.504 for the default lens, against 0.805 for the 1.6:1 raster, which the 17-25× slack had hidden on zoomed films.
Neil's decisions on the plan (2026-12-11): every path, `.ALL` parity included; the web player's camera-N, orbit and free views may show more far stand-ins off the film camera's path; a fixed widest aspect rather than the window's; the Modern look's ×32 detail is #2458.

**Byte-identity**: release builds of `main` 153a71c and this change, `stuntreel <film> --headless --software-only --out-dir D`, `cmp frames.zst layers.zst`; every store identical:

| Run | Frames | Props before → after |
|---|---|---|
| `ACCIDENT` open models, `--frame-step 3` | 7,000 | 112,402 → 47,783 |
| `BACKSTAB` open models, `--frame-step 7` | 8,948 | 120,284 → 26,103 |
| `CTRY` open models, every tick | 1,343 | 350 → 635 |
| `CTRY.FLM CTRY.ALL`, every tick | 1,343 | 310 → 404 |
| `INTRO.FLM INTRO.ALL`, every tick | 3,823 | 26,386 → 8,327 |
| `ACCIDENT --game builds/patched --player …/PLAYONE.EXE` (`ShapeSource::Res`), `--frame-step 7` | 3,000 | 112,415 → 47,796 |
| `BACKSTAB`, the same, `--frame-step 11` | 5,694 | 120,297 → 26,112 |

The `--game` runs take the `RES` path the web player loads through (`stunt-player-wasm/src/film.rs`), where the walk also picks which shapes decode.
Every tick of `ACCIDENT` on open models (20,999 frames, the zoomed shots included) is identical too.

**Viewer looks at wide aspects** (`--look modern|diagnostic --width W --height H --at-ticks …`, PNG `cmp`): `ACCIDENT` every 250 ticks (84 stills) in Modern at 32:9 (960×270) and 16:9 (640×360) and in Diagnostic at 32:9, and `BACKSTAB` every 400 ticks (101 stills) in Modern at 32:9, are identical.
`CTRY` in Modern at 32:9, every 50 ticks: 10 of 27 stills differ, by 1 to 170 pixels each, all outside the central 4:3 frame; `main` drew far stand-ins there where a gate opens, because its corner-depth bound assumed the 1.6:1 raster, and this change draws the finer branch (picture in the project files, `2447-prop-bound/ctry-32x9-margin-before-after.png`).

**Timing and memory**: `stuntreel <film> --force-open-models --headless --software-only --report-timing --report-memory --ticks 1`, three runs each, 4-core cloud container; the table is in [`open-model-load.md`](../../../research/render-perf/open-model-load.md) section 5.
Against the scratch figures at the raster's 1.6:1 bound (35,180 and 20,265 props), the 32:9 bound keeps 47,783 and 26,103.
The browser bench was not rerun.

## The terrain indexed for prop placement (#2460)

**Change**: `TerrainSurface` (`world/terrain.rs`) buckets its triangles once into a 128 m plan-space grid by their xz bounds, padded for `height_over`'s edge slack, and `index_near` and `colours_near` visit only the query cell's triangles, in ascending index order, so `min_by`'s first-of-equals and the colours' area order are kept.
`with_cover` asks `height_near` for each corner of each filled prop triangle in the world mesh, so it had scanned every terrain triangle per corner.
Cells of 32, 64, 128 and 256 m were timed (`world_build`, ms, three runs each); 128 and 256 m were fastest, 256 m by at most 3 ms, and the two overlap on `INTRO.ALL`:

| Cell | `INTRO` open | `INTRO.ALL` | `CTRY` open | `CTRY.ALL` |
|---|---|---|---|---|
| 32 m | 90-92 | 35-38 | 22 | 11.7-12.0 |
| 64 m | 86-94 | 30-32 | 15 | 4.9-5.6 |
| 128 m | 84-85 | 28-29 | 12.6-13.2 | 3.2-3.3 |
| 256 m | 82-83 | 28-30 | 12.5-12.9 | 2.8-2.9 |

**Byte-identity**: release builds of `main` 390d3b5 and this change.
A scratch digest of `with_cover`'s output (the cover triangles and the world mesh's vertices and indices) matched on `INTRO` and `CTRY`, open models and `.ALL`; `--sample-count 6` Mode 13h stores matched on those two and on `ACCIDENT` and `BACKSTAB` (open models), and Modern `--at-ticks 100,600,1200` stills on `INTRO` and `CTRY`.

**Instructions**: `mise run icount-suite` on the same two builds (three repeats; its stores matched the baseline's), outside glibc's allocator: `LOCATION` 3680..=3709 −11.92%, `INTRO` 2500..=2529 −0.52% and `INTRO` 1350..=1379 −0.58%, each against a baseline repeat range of 0.004-0.013%: moved down.

**Timing**: `stuntreel <film> --headless --software-only --ticks 1 --report-timing`, 4-core cloud container, `world_build` over two or three runs:

| Film | Before, ms | After, ms |
|---|---|---|
| `INTRO` open models | 197-224 | 84-85 |
| `INTRO.ALL` | 35-39 | 28-29 |
| `CTRY` open models | 27-30 | 13 |
| `CTRY.ALL` | 5.6-5.8 | 3.2-3.3 |
| `ACCIDENT` open models | 1,334-1,341 | 750-766 |
| `BACKSTAB` open models | 1,230 | 642-648 |

### After #2447 bounded the world

Measured again on `25e4eb0`, the same way, each long film on a fresh page: `BACKSTAB` loads in 3,260 ms with a 428 MiB page heap, `ACCIDENT` in 3,721 ms with 460 MiB, against 15.7 s and 12.5 s before.
Switching either to the modern look still took 17 to 18 s, with the renderer process at 1.7 to 2.0 GiB RSS, so the modern look on a long film stays over budget.
INTRO on open models loads in 616 ms, CTRY switches in 375 ms; the open-assets zip is now 7.4 MB.
The owner then had the film library show on every visit (2026-12-11).

## The scenery detail capped at the fog's end (#2458)

**Change**: at `--scenery-detail` above 1, an `SP_1NODE` only the scaled split distance reaches keeps both branches only if a camera span passes within `MODERN_DETAIL_REACH` (8,000 m, the modern fog's end) plus half its extent; one `PLAYONE`'s own split distance reaches keeps them as before.
Detail 1 is unchanged.

**Figures**: release builds of `main` e57f285 and this change, `stuntreel <film> --force-open-models --player builds/patch3/PLAYONE.EXE --headless --software-only --report-timing --report-memory --ticks 1 --look modern --scenery-detail 32`, 4-core cloud container, three runs each (ranges):

| Film | Props | Un-baked nodes | `world_build`, ms | Resident after the scene, MiB | Peak, MiB |
|---|---|---|---|---|---|
| `CTRY` | 35,571 → 30,828 | 28,862 → 24,373 | 561-588 → 454-469 | 268-272 → 260-261 | 746 → 734-736 |
| `BOMB` | 10,871 → 8,024 | 6,587 → 4,949 | 344-359 → 256-264 | 220-222 → 200 | 698-705 → 679-681 |
| `INTRO` | 116,109 → 101,811 | 98,568 → 84,272 | 1,930-1,968 → 1,711-1,737 | 461-470 → 446-456 | 863-874 → 839-849 |
| `BALLOON` | 116,107 → 73,889 | 98,354 → 57,777 | 1,892-1,895 → 1,150-1,207 | 453-454 → 392-393 | 852-854 → 772-773 |
| `LOCATION` | 138,532 → 138,532 | 98,981 → 98,981 | 4,850-5,024 → 4,904-5,044 | 891-892 → 891 | 1,286-1,287 → 1,275-1,288 |
| `ACCIDENT` | 135,410 → 135,410 | 98,956 → 98,956 | 5,438-5,517 → 5,342-5,427 | 824-899 → 824-899 | 1,459-1,496 → 1,442-1,495 |
| `BACKSTAB` | 128,266 → 128,266 | 98,906 → 98,906 | 5,323-5,697 → 5,558-5,570 | 723-742 → 723-724 | 1,225-1,277 → 1,222-1,224 |

At detail 1 every film placed the same props and nodes before and after:

| Film | Props | Un-baked nodes | `world_build`, ms | Resident, MiB | Peak, MiB |
|---|---|---|---|---|---|
| `CTRY` | 636 | 365 | 17-18 → 17-18 | 144 → 144 | 511 → 508-509 |
| `BOMB` | 1,323 | 932 | 29-30 → 29-30 | 150 → 150 | 570-572 → 571-572 |
| `INTRO` | 9,329 | 7,787 | 114-122 → 112-117 | 168 → 167-168 | 531 → 528-529 |
| `BALLOON` | 14,041 | 12,155 | 163-181 → 162-175 | 173-174 → 172-173 | 526-528 → 526-527 |
| `LOCATION` | 58,281 | 48,720 | 1,122-1,139 → 1,108-1,196 | 340-344 → 338-344 | 710-714 → 710-715 |
| `ACCIDENT` | 47,796 | 41,741 | 1,182-1,211 → 1,156-1,224 | 315-318 → 317-318 | 933-938 → 934-935 |
| `BACKSTAB` | 26,112 | 18,711 | 1,155-1,182 → 1,137-1,160 | 310 → 307-310 | 791-792 → 790-795 |

There `world_build` and resident memory overlap between the two builds; peak memory fell by 2 to 3 MiB on `CTRY` and `INTRO`, not traced.

**Why three films do not move**: a scratch count of the walk's choices showed every `SP_1NODE` it visits within the cap on `LOCATION`, `ACCIDENT` and `BACKSTAB` (nearest path distance at most 2,714, 6,087 and 7,413 m; `BALLOON`'s reaches 11,594 m).
Their camera paths cover the island's scenery, so no reach at or past the fog's end bounds them; natively their props, `world_build` and memory are unchanged, and the web player's switch to the modern look was not measured again.

**Pixels**: Mode 13h stores (`--frame-step 25 --out-dir`) of `CTRY` and `INTRO` on open models and `BOMB` with `BOMB.ALL` compared byte-identical.
Modern stills at 640x480, 20 ticks spread over each film: `CTRY`, `BOMB`, `INTRO`, `BALLOON` and `ACCIDENT` on open models and `BOMB` with `BOMB.ALL`.
112 of 120 were identical; `CTRY` 352, 423, 494 and 564 differed in 158, 249, 346 and 76 pixels, `INTRO` 1206, 2815 and 3016 in 18, 9 and 13, and `BALLOON` 1128 in 15; in the five worst, looked at with a difference mask, they lie on far silhouettes at the horizon ([before, after and mask](images/2458-fog-cap/worst-five-before-after-mask.png)).

**Draw time**: `mise run modern-bench -- --films bomb,balloon,location --variants defaults` (with `BOMB.ALL` and the like): 32.7, 40.6 and 93.3 ms/frame before, 34.8, 42.9 and 93.1 after, no cell past the 20% margin.

## Each placement's mesh built once (#2504)

**Change**: four cuts in `world/mesh.rs`, `world/terrain.rs` and `world/scenery/mod.rs`, each tested against the old behaviour.
The old code is kept as a test oracle for the flatness check, the per-pass placement, the flat-prop scan and the unmemoised `lod_parent`; the walk's chain ids are checked against the old lookup's contract (each chain stored once, the empty one first, ids in first-seen order).
The scenery walk caches each gate chain's id per walk frame, so a placement under a chain already looked up in that frame hashes nothing, and a lookup is a `get` (plus an `insert` for a new chain) in place of `contains_key` then `entry` with a clone; `push_gated_props` memoises `lod_parent` per chain id.
Each distinct model's flatness and plan bounds (`model_flat`) is taken once, keyed by its address, not per placement in `ground_decal_vertices` and `prop_overlay_vertices`.
A `Scratch` reused across placements holds each mesh triangle's placed corners and flatness once per mesh, which the ground pass, `Sharing::share`, `shared_mesh` and the gated pass read; `push_prop_mesh` reuses one `remap` buffer.
`prop_overlay_vertices` finds an earlier flat that holds a later one through a 128 m grid of the flats' plan boxes (looked up at the later's min corner) and scans a holding flat's triangles through a grid of its own, both in ascending index, so the first holder and the first of equal heights are the full scan's.

**Profile first**: on `main` at `0ae3013` (Callgrind over `build_world_placed`, `--look modern --scenery-detail 32 --ticks 1`, open models) `CTRY` took 3,947 M instructions, not the 5,515 M the plan read from an older tree, and `INTRO` 16,960 M; inclusive, `prop_overlay_vertices` 25.1% and 27.5% (its `height_on` 16.5% and 13.2%), `push_prop_mesh` 13.3% and 16.4%, SipHash 12.1% and 6.8%, `ground_decal_vertices` 8.4% and 7.8%, `SodModelIr::extent` 5.4% and 7.6%.

**After**: `CTRY` 3,068 M (−22.3%), `INTRO` 11,618 M (−31.5%).
`INTRO`'s largest costs left, inclusive: `height_on` 2,159 M (18.6%), `place_props_among` 1,429 M (12.3%), `reaches_a_pixel` 1,214 M (10.4%), SipHash 1,032 M (8.9%), `with_cover` 923 M (7.9%), `ground_decal_vertices` 694 M (6.0%).
`height_on` barely moved: a scratch count on `INTRO` gave 1.0 M calls over 16,071 flats, and each call's cell still held 27 triangles at 8 m cells and 10 at 2 m, since the flats stack in plan; neither cell beat 128 m on `world_build`, so the triangle grid stays at 128 m.

**Byte-identity**: release builds of `0ae3013` and this change, each with a scratch env-gated digest (SipHash over `Debug`) of the world mesh, `prop_runs`, `UnbakedProps`, the terrain runs, the covered `TerrainSurface` and the placement records, after `with_cover`.
All six digests matched on `CTRY`, `INTRO`, `LOCATION`, `ACCIDENT` and `BACKSTAB` on open models at detail 32 and on `CTRY.ALL` and `INTRO.ALL` (Mode 13h); two runs of the baseline gave the same digests.
Modern `--at-ticks 100,600,1200` stills of `CTRY` and `INTRO` at detail 32 compared equal with `cmp`.

**Instructions**: `mise run icount-suite` on the same builds (three repeats, stores the same as the baseline's), outside glibc's allocator: `LOCATION` 3680..=3709 −1.61%, `INTRO` 2500..=2529 −0.11%, `INTRO` 1350..=1379 −0.12%, each against a baseline range of 0.008-0.023%: moved down ([summaries](../2504_placement-mesh-cost/)).

**Timing**: `stuntreel <film> --force-open-models --headless --software-only --report-timing --ticks 1 --look modern --scenery-detail 32`, 4-core cloud container, `world_build` over three runs:

| Film | Props | Before, ms | After, ms |
|---|---|---|---|
| `CTRY` | 30,828 | 354-401 | 317-372 |
| `INTRO` | 101,811 | 1,345-1,452 | 1,096-1,181 |
| `BALLOON` | 73,889 | 922-985 | 774-849 |
| `LOCATION` | 138,532 | 4,216-4,676 | 3,015-3,092 |
| `ACCIDENT` | 135,410 | 4,108-4,345 | 3,524-3,679 |
| `BACKSTAB` | 128,266 | 4,211-4,448 | 3,712-3,844 |

**Wall time**: `mise run ab` on its default span (`LOCATION` 3680..=3979, lavapipe, Mode 13h, four rounds) times the render loop, which the world build precedes: loop median 2,098 → 2,051 ms (−2.2%, ranges 1,810-2,193 and 1,850-2,165 overlap, 2 rounds of 4 faster), stores the same: no change the rounds can resolve ([summary](../2504_placement-mesh-cost/ab-default-summary.md)).

## The posed people in their own zip (#2491)

The 23 posed people moved from the `picks` pack to a `people` pack (`data/open/packs/people.toml`, default order `parts, sand3d, people, picks, generated, kenney`), and `mise run open-assets` now writes two zips: the base zip, the files a fit without `people` reads (`stunt-open-assets --without people`), and `open-people-<sha256[:16]>.zip`, the rest of the full fit's files (the table and its 23 GLBs) with their pack's `PACK.toml` and a `CREDITS.md`.
`open-assets.json` lists the people zip under `lazy` with its pin and the 23 ids; the page asks for it as soon as a film chosen on the open models names one of them (`film_actor_shapes`, `Player::kit_film_actor_shapes`), and the worker fits from both zips (`fit_open_models` takes a list), stopping a base fit still running, whose reply would only be dropped.
Measured on `b4cc113` and on `b4cc113` plus this change.

**Zips**: base 1,714,174 bytes (372 files) and people 4,074,612 bytes (26 files), against one zip of 5,786,610 bytes on `b4cc113` as its site serves it (5,786,617 rebuilt here from its file list).
Of the 283 hosted films, 157 name a posed id in `catalogue.csv`'s `shapes` and fetch both; the other 126 and the kit films fetch the base zip alone.

**Same models**: the player's wasm under `bun` fitted `b4cc113`'s zip and the two new zips to byte-identical encodings (39,577,547 bytes); the base zip alone encodes 28,703,800.
Three frames of `TAKELEAD` (ticks 3500, 8000 and 9000, paused) on each site in Chromium compared pixel-identical.
The native CLI's stores of the whole of `TAKELEAD` on open models (`stuntreel TAKELEAD.FLM --force-open-models --headless --software-only --out-dir`, all 9,255 frames) compared byte-identical with `cmp` for `frames.zst`, `layers.zst`, `shapes.zst` and `palettes.zst`.

**In a browser** (headless Chromium 158, lavapipe, 4-core cloud container, `astro preview` of each build, `browser-load.cjs`; `TAKELEAD` names three posed ids, `PITTS` none):

| Film | Zip bytes fetched | Fit in the worker, ms | Worker heap (MiB) | Page heap (MiB) | Film loaded, ms after navigation |
|---|---|---|---|---|---|
| `CTRY` (own `.ALL`), before → after | 5,786,610 → 1,714,174 | 675-946 → 519-674 | 273 → 159 | 85 → 64 | 295-354 → 225-309 |
| `PITTS`, before → after | 5,786,610 → 1,714,174 | 656-701 → 520-638 | 273 → 159 | 139 → 128 | 1,324-1,374 → 1,078-1,260 |
| `TAKELEAD`, before → after | 5,786,610 → 5,788,786 | 628-1,008 → 608-698 | 273 → 273 | 162 → 162-173 | 1,519-6,705 → 4,756-6,946 |

`TAKELEAD`'s worker is done 1.2-1.4 s after navigation either way; its reply then waits 4-5 s for the page's thread in most loads on both builds (§ [The open models' 3.3 s wait traced (#2445)](#the-open-models-33-s-wait-traced-2445)), and two of seven loads on `b4cc113` escaped it (none of five after).
A first cut asked for the people zip only after the base models landed, and its worker then started 4.4 s after it was created, behind the same block; asking as soon as the film is chosen fixed that.

## Shape-pack order and the order zips (#2403)

The player page has a "Shape packs" list (keep box, up/down, reset; saved in `localStorage` as `stunt-reel-player-packs`), and a change refits the open models in the worker with the new order, then `Player::reload_keeping_time` redraws the film at its tick on them.
`mise run open-assets` now divides the fit's files three ways (`python/stunt_reel/open_assets.py` `split`): base 1,714,174 bytes (372 files), `people` 4,074,612 bytes (26 files, as #2491), and one order zip, `kenney` 1,110,000 bytes (70 files), the building, lot and wall models `kenney` covers that the default order never resolves.
The other table packs read nothing the base lacks, so they have no order zip; a default-order visit fetches the base zip alone (plus `people` for a film that needs it), as before.
A reorder to a non-default order fetches the `kenney` zip once the order holds `kenney`; each fit takes the next generation number, so an older fit's reply is dropped whatever zips it had.
In Chromium (lavapipe) the default load fetched the base zip alone; moving `kenney` up four places fetched `open-kenney-order-*.zip` and the status read "The open models follow the new pack order."
The budget gate now measures the base zip; `wasm-fit.mjs` fits from the base and `people` zips, the default order's whole fit, so its figures stay comparable.

## Offline play (#2427)

`player/sw.js` is plain JavaScript, scoped to `player/`, that serves `_astro/`, `open/`, `kit/` and `films/catalogue-<hash>.json` from Cache Storage first, the player page network-first, and every other request from the network.
`site/src/player/offline.ts` holds the same `route` and `prune` for `bun test`; a test loads `sw.js` and checks the two agree on a list of URLs.
After the page loads, `main.ts` sends the worker the URLs this load used, from its resource list plus the kit, catalogue and open-assets zips (the fit worker's fetches are not in the page's list); the worker fetches any it lacks, which is how the first visit fills the cache, and deletes the other hashed entries, which are earlier deploys'.
The lazy and order zips are only retained when cached, never fetched ahead, so #2491's fetch-on-demand stands; the player page is cached without its query.
A kit URL served from the cache is checked in the background with a `HEAD`; a 404 deletes it (decision of 2026-12-11).
The check ran in headless Chromium against `bun run preview` of a local `mise run site` build with the kit staged: one online visit, a reload, then `setOffline(true)` and a reload; CTRY loaded (the status line's load time was 14 ms against 99 ms online) with 9 cache entries.
No library film was replayed offline (requirement 3's second half): films fetched through the library already sit in the film cache of #2415, which the worker does not touch, and this session had no hosted film scripts to stage.
Not checked in a browser: the 404 deletion, which only `revalidateKit` in `sw.js` implements.

## Live camera previews (#2276)

`Player::set_previews` and `Player::clear_previews` in `crates/stunt-player-wasm/src/web.rs` pair the strip's canvases with `FilmTimeline::camera_slots()` in order and open one renderer inset per canvas.
A count mismatch, or a call before a film loads, is an error to the page.
Each frame draws one preview, round-robin over the slots, built with `FilmScene::frame_from` at that slot's `slot_camera`; a slot with no live object at the tick is skipped and the turn passes on.
Closing the strip closes the insets, so a closed strip draws no previews.
A film, look, quality or shapes rebuild closes the old renderer's insets before they are dropped, then reopens them on the new renderer from the stored canvases; the failed-load rollback reopens them on the restored renderer.
A chosen film camera now also draws the main view from `frame_from` at its slot's camera, falling back to the film's frame while that slot holds no live object (decision 3).
The page's transitional `PreviewPlayer` shim in `site/src/player/main.ts` is removed; the strip calls the real wasm methods, and the Previews button is enabled once the player opens.
`browser-bench/drive.mjs` gains paired strip-closed and strip-open timings for CTRY and INTRO in classic and modern at standard quality, one open-model CTRY pair on the open shapes, and a capture of the strip's first canvas per film and look.
Not measured here: the frame-rate check on the owner's AMD laptop in Chrome, which stays with that run from the PR; the bench block above is what that run executes.
A local bench run needs the kit zip staged under the built player page, which a plain `mise run site` build does not do.

### Laptop check and the second pass (2026-12-24)

The strip failed the frame-rate check on the owner's laptop in the modern look ([figures](https://github.com/neilsh/stunt-reel/issues/2276#issuecomment-8021606969)).
Two things were wrong.
The strip sat in the controls above the stage, so opening it shrank the main view and hid part of the cost.
Every frame drew one whole preview, whose scene frame, world walk and world stream cost CPU time however small its canvas: in a CPU profile of INTRO in modern (headless Chromium, lavapipe, 4-core cloud container, 30 s each way, one run), the busy time outside idle and `(program)` went from 8.8 ms a frame closed to 27 ms open.

The strip now lies over the stage: down its left side where the stage is wider than 4:3, along its bottom otherwise.
The picture's drawing size on INTRO in classic stayed 848x636 open and closed at a 1280x800 window.
`stunt_player::preview::PreviewPacer` spaces the previews; an opened strip first draws each camera once, a frame apiece.
Its first setting, at most 3% of the frame time by each preview's measured call time, gave 14 ms a frame open against 8.1 ms closed in the same profile.

#### Laptop rerun at `8f38704`

AMD integrated GPU, headed Chrome 159 capped at 165 Hz, AC power; each timing repeated three times with the film reloaded first, so both of a pair play the same stretch.
The picture's size was the same open and closed (841x631 in a 1280x800 window, 1413x1061 maximized).

| Modern look, fps closed to open | 1280x800 | Maximized |
|---|---|---|
| `CTRY` | 99.6 to 98.2 | 37.7 to 34.9 (−7.4%, fails) |
| `INTRO` | 103.5 to 102.9 | 38.3 to 37.9 |
| `CTRY`, open models | 44.2 to 42.8 (−3%) | 20.5 to 19.3 (−5.9%, fails) |

The classic pairs were within 1%.
`CTRY` in modern drew about 11 previews a second per camera maximized, and `INTRO` in modern 1.3.
In longer `INTRO` runs two cameras stopped updating for 12 s: their slots (3 and 4) hold no live object from 61 s to 72 s of the film, so there is nothing to draw.

The measured call time leaves out the GPU's work, which in the two failing maximized `CTRY` cases was as much again or more.
The pacer now allows at most 2% of the frame time and at most one preview every fourth frame.
The gap bounds the cheap-to-call previews that are drawn often, and the lower share the slow ones.
From the rerun's figures this should put the two failing cases near 3–4% (an estimate, not measured), and lowers `INTRO` in modern to under one update a second per camera.
A preview over 40 ms still comes round every 2 s of frames, past that share.

A low update rate also means an uneven frame: the frames that draw a preview take longer than their neighbours.
Coarser scenery for the previews (the plan's decision 4(c)) would raise the rate and is not built.
`browser-bench/drive.mjs` now records the picture's size with each paired timing, reloads the film before each, times `CTRY` on the open models in modern as well as classic, and `MAXIMIZED=1` with `HEADED=1` draws at the display's own size and scaling.

#### Laptop rerun at `521be84`: passes

The same laptop and browser.
Maximized, the three modern cases that matter (median of three, fps closed to open):

| Modern look, maximized | fps closed to open | Previews a second per camera |
|---|---|---|
| `CTRY` | 37.5 to 36.6 (−2.5%) | 4.3 to 4.7 |
| `INTRO` | 38.1 to 37.9 (−0.5%) | 0.8 to 1.0 |
| `CTRY`, open models | 20.3 to 19.8 (−2.6%) | 1.7 |

At 1280x800, one pass over all six pairs, classic and modern, each lost under 3%.
JavaScript time per frame at 1280x800 (`drive.mjs`, median / p95 ms, closed to open), since the classic pairs start near the 165 Hz cap:

| | classic | modern |
|---|---|---|
| `CTRY` | 1.0 / 1.3 to 1.1 / 1.4 | 1.9 / 2.4 to 2.1 / 3.0 |
| `INTRO` | 0.7 / 0.8 to 0.7 / 1.2 | 1.6 / 1.9 to 1.6 / 2.1 |
| `CTRY`, open models | 1.0 / 1.3 to 1.0 / 1.5 | 4.2 / 8.6 to 4.3 / 10.1 |

One `CTRY` run with the strip closed was an unexplained outlier, which the median drops.
No browser crash was seen.
The frame-rate check the plan set (within 5% with the strip open) is met.

## Release zip (#2428)

`mise run player-release` (`python/stunt_reel/player_release.py`) packs the built player into `site/dist/player/stunt-reel-player-<sha256[:16]>.zip`: the two player pages, the `_astro/` files they need (the static-import closure and the relative `new URL` literals for the wasm and the fit worker; the lazy mermaid chunks a dynamic import names are left out), the three open zips, `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE.md` and a `README.txt`.
No `sw.js`, no kit and no films are in it.
The zip's pages are rewritten relative (`_astro/`, `./credits/`, `../_astro/`, `../`), links to pages the copy does not hold go absolute on our site, and everything else is byte-identical.
That works at any path because `vite.experimental.renderBuiltUrl` returns relative URLs for JS chunks, so the wasm and the worker load by `new URL(<file>, import.meta.url)` from their own chunk.
A copy's body carries `data-remote-base` (empty on our site), and `libraryBase` in `site/src/player/remote.ts` points the film library at it, so a copy fetches the demo kit, the film catalogue and the films from `https://neilsh.github.io/stunt-reel/` and a takedown there reaches every copy.
`enableOffline` returns before registering when the remote base is set, so a copy has no service worker and no offline mode.
The catalogue fetch uses the stable `films/catalogue.json` alias the build now emits beside the hashed file; our page keeps the hashed name, so the service worker's cache-first pattern is unchanged.
Before anything is written the builder checks every member's hash (and a `.gz` member's gunzipped hash) against the kit pin and the raw `.FLM` hashes in `data/films/catalogue.csv`, checks the catalogue alias matches the hashed file, and checks each open zip is valid and holds a `CREDITS.md`.
The zip is deterministic (sorted names, a fixed 1980 timestamp), named by its own sha256, and replaces older zips; the deployed page's hidden "Host your own copy" link is then unhidden and pointed at it, and a second run gives the same zip.
The Pages workflow builds it after `mise run site` and before the SBOM, kit and film staging and `SHA256SUMS`, so the link points at a zip in the same deploy.
GitHub Pages sends `access-control-allow-origin: *` for the kit, the catalogue and the films (checked 2026-12-18 from the cloud), which is what a copy's cross-origin fetches need at that remote base.
Any other remote base must send CORS headers for those fetches, which `README.txt` in the zip says along with how to host the copy.
Checked in headless Chromium (lavapipe WebGPU, 2026-12-18): the unzipped copy, served with `python -m http.server` at `/` and at `/copy/` (the server sends `application/wasm`), plays CTRY from the kit and a library film (`?film=`), with no failed request or console error, no service worker registered, and the wasm, the fit worker and all three open zips loaded from the copy's own folder.
The kit, `films/catalogue.json` and the film script came from a second local server standing in for our site (the live kit file, CORS `*`), with the copy's `data-remote-base` sed-pointed at it.
Our own page, served by that second server at `/stunt-reel/player/`, still registers its service worker, fetches the hashed catalogue and links the release zip.
Not checked: Firefox and Safari, a copy served over https from a real host, or a remote base other than GitHub Pages.

## 2026-12-22: the inspector's open-model row, permalink and film count (#2280)

- **Question**: can the `?debug` inspector name the table row that draws a picked shape's open model, and say how many catalogued films create the shape?
- **Method**: PR 1 of the [implementation plan](https://github.com/neilsh/stunt-reel/issues/2280#issuecomment-7949742720), built on `030664c`.
  `stunt_scene::provenance` records each winner where `apply_prop_assets` picks it and the line of its row's header; the origins ride in `OpenModels` to the page.
  `mise run films-create` writes `shapes.csv`'s `films_create` from the catalogue, and the Pages build passes the head commit as `PUBLIC_COMMIT_SHA`.
- **Result**: 407 catalogue rows give 2,467 ids: 837 created by at least one film, 1,630 by no film that reads (`SR71FLM.FLM` is unreadable); `0x0105` 202, `0x0101` 94, `0x02A7` 0.
  `film-catalogue` rerun to a scratch file in a cloud session on 2026-12-22, over the fetched `corpus-community-films` archive, gave the committed `shapes` and `custom` values in all 407 rows, so no id added since the catalogue was committed, such as #2839's five, reads a stale 0 today.
  The plan missed one reader of `shapes.csv` by position: a `stunt-gen` ramp test read `tris` and `near` by index.
  Not run: the page in a browser, since the container has no `wasm-bindgen`.
- **Verdict**: adopted; the native and `bun` tests pass, and the Chrome/WebGPU pass is left to a person.
- **Lives in**: [`data/films/README.md`](../../../data/films/README.md) and [`NOTICE.md`](../../../NOTICE.md) for the count; the code for the rest.

## 2026-12-22: Detail windows proved natively (#2494)

**Question**: does a Modern world built for one cut-bounded window of a film, swapped in between frames, draw what the film-wide world draws, and what does a window cost?

**Method**: release builds of `main` 5f73941 and the branch, 4-core cloud container, lavapipe, Modern look at scenery detail 32, open models (`--force-open-models`) for `CTRY`, `INTRO`, `ACCIDENT` and `BACKSTAB` and the captured archives for `CTRY.ALL` and `INTRO.ALL`.
`stuntreel <film> --headless --software-only --look modern --width W --height H --at-ticks <ticks> --out-dir D`, with and without `--detail-window 500`, each still compared by bytes and its differing pixels counted.
The ticks are every 1/120th of the film, its last tick, and each window's first tick and the one after.
Cost: `--width 64 --height 48 --report-timing --report-memory --at-ticks` at half-window steps with `--detail-window` 250, 500 and 1000; the film-wide figures are three runs of `--ticks 1` without the flag.
The branch was then merged with `main` a63d85c (894b77e), and the frame proof, the parity render, the stores, the instruction counts and `mise run test-gpu` were run on that merge; the cost figures were not remeasured.
Per-window figures: [`detail-windows.csv`](detail-windows.csv); per-still-set figures: [`detail-window-frames.csv`](detail-window-frames.csv), whose `build` column says which run each row is from.

**Result: three differences in the window world as first built, each fixed.**

1. A node past `MODERN_DETAIL_REACH` from every camera of a window, but not of the film, drew its stand-in: on `CTRY` 640x480, 8 stills at ticks 331-408 (14 to 71 pixels) from four nodes 8,021 to 8,310 m from the window's path; forcing those four nodes made all 8 identical.
   The fog's reach is now decided over the whole film.
2. A node the film-wide walk keeps by its own split distance under a zoomed shot of another window drew its stand-in: on `INTRO` 640x480, tick 1148 (172 pixels) and tick 2450 (15 pixels); forcing the lost nodes made tick 1148 identical, and two nodes (extents 987 and 419, split distances 1000 and 750) are the smallest set that does.
   A window now keeps what the film-wide walk keeps, where its own cameras reach the scaled split distance.
3. The sub-pixel cull (`reaches_a_pixel`, a 0.5-pixel radius on the 320x200 raster) taken against the window's own cameras, the class the plan expected to be under a pixel.
   Each culled prop was, but together they were not: on `ACCIDENT` 640x480 tick 6692, the far forest disappeared (8,322 pixels, 9,031 with sun shadows); `ACCIDENT` differed on 33 stills of 184 at 640x480 and 41 at 960x270, `BACKSTAB` on 64 of 266 at 640x480 (up to 1,792 pixels) and 86 at 960x270 (up to 889), `CTRY` on 9 and 39 of 125 (up to 9 and 56 pixels).
   Every such still was identical to the film-wide one when the same window was culled against the film's cameras and largest zoom, which is what a window now does.

**After the three fixes**, on the merged build, every still compared identical to the film-wide one: 24 sets (`CTRY`, `INTRO`, `ACCIDENT` and `BACKSTAB` on open models, `CTRY.ALL` and `INTRO.ALL`, each at 640x480 and 960x270, with and without sun shadows), 3,880 stills, 0 differing.

The stand-in a window world may draw for a node behind the camera (the gate tests view depth, placement tests distance to the path) did not reach the screen in any sampled still: every difference left after fixes 1 and 2 went away when only the sub-pixel cull changed, sun shadows included (`CTRY`, `INTRO`, `ACCIDENT`).

**Cost** at a 500-tick target, p50 / p95 / max in ms (nearest rank), planned-world bytes p50 / max in MiB:

| Film | Windows | Longest shot, ticks | Build | Plan | Build + plan | Install | Impacts | Install + impacts | MiB | Retained source, MiB |
|---|---|---|---|---|---|---|---|---|---|---|
| `CTRY` | 2 | 765 | 386 / 392 / 392 | 146 / 147 / 147 | 533 / 538 / 538 | 1 / 11 / 11 | 1 / 1 / 1 | 1 / 11 / 11 | 72.9 / 74.1 | 31.7 |
| `CTRY.ALL` | 2 | 765 | 37 / 58 / 58 | 2 / 2 / 2 | 39 / 61 / 61 | 1 / 1 / 1 | 1 / 1 / 1 | 1 / 2 / 2 | 1.5 / 1.5 | 0.6 |
| `INTRO` | 6 | 760 | 1068 / 1711 / 1711 | 353 / 681 / 681 | 1421 / 2393 / 2393 | 27 / 54 / 54 | 15 / 27 / 27 | 47 / 80 / 80 | 138.5 / 193.2 | 32.1 |
| `INTRO.ALL` | 6 | 760 | 376 / 474 / 474 | 144 / 216 / 216 | 520 / 690 / 690 | 34 / 48 / 48 | 9 / 16 / 16 | 43 / 63 / 63 | 50.2 / 68.7 | 2.1 |
| `ACCIDENT` | 32 | 1472 | 1253 / 2246 / 4904 | 312 / 500 / 1144 | 1541 / 2746 / 6048 | 25 / 43 / 75 | 74 / 106 / 112 | 105 / 137 / 180 | 102.7 / 400.3 | 48.2 |
| `BACKSTAB` | 73 | 4524 | 1455 / 3060 / 3433 | 248 / 520 / 689 | 1755 / 3552 / 4121 | 18 / 46 / 61 | 106 / 162 / 204 | 127 / 201 / 234 | 84.7 / 206.6 | 37.7 |

At 250 and 1000 ticks:

| Film | Ticks | Windows | Build + plan | Install + impacts | MiB |
|---|---|---|---|---|---|
| `CTRY` | 250 | 2 | 677 / 689 / 689 | 3 / 13 / 13 | 72.9 / 74.1 |
| `CTRY` | 1000 | 1 | 604 / 604 / 604 | 1 / 1 / 1 | 74.5 / 74.5 |
| `CTRY.ALL` | 250 | 2 | 46 / 55 / 55 | 1 / 2 / 2 | 1.5 / 1.5 |
| `CTRY.ALL` | 1000 | 1 | 80 / 80 / 80 | 2 / 2 / 2 | 1.5 / 1.5 |
| `INTRO` | 250 | 9 | 1025 / 2031 / 2031 | 41 / 60 / 60 | 89.6 / 193.2 |
| `INTRO` | 1000 | 4 | 902 / 1912 / 1912 | 43 / 55 / 55 | 106.1 / 193.2 |
| `INTRO.ALL` | 250 | 9 | 422 / 764 / 764 | 46 / 66 / 66 | 37.2 / 68.7 |
| `INTRO.ALL` | 1000 | 4 | 386 / 688 / 688 | 27 / 55 / 55 | 37.2 / 68.7 |
| `ACCIDENT` | 250 | 47 | 1591 / 2795 / 4130 | 98 / 168 / 224 | 100.7 / 400.3 |
| `ACCIDENT` | 1000 | 17 | 2124 / 5057 / 5057 | 135 / 184 / 184 | 125.7 / 400.8 |
| `BACKSTAB` | 250 | 101 | 1756 / 2724 / 4223 | 134 / 192 / 229 | 84.5 / 170.5 |
| `BACKSTAB` | 1000 | 43 | 1888 / 3001 / 4712 | 146 / 223 / 242 | 90.5 / 216.4 |

`install` is the scene and renderer swap; `impacts` is computing the film's ground impacts again, which a swap drops and the next Modern frame needs.
Film-wide, one frame: `CTRY` 344-545 ms `world_build` (peak 720-724 MiB); `CTRY.ALL` 51-56 ms `world_build` (peak 392-392 MiB); `INTRO` 1220-1483 ms `world_build` (peak 842-847 MiB); `INTRO.ALL` 360-437 ms `world_build` (peak 582-582 MiB); `ACCIDENT` 3534-3916 ms `world_build` (peak 1483-1499 MiB); `BACKSTAB` 4558-4765 ms `world_build` (peak 1246-1247 MiB).

Culling against the film's cameras rather than the window's (the fix to 3) grew the windows, 500-tick target, bytes summed over a film's windows: `CTRY` +0.5% (largest window 73.7 to 74.1 MiB), `CTRY.ALL` +0.0% (largest window 1.5 to 1.5 MiB), `INTRO` +4.1% (largest window 193.0 to 193.2 MiB), `INTRO.ALL` +1.8% (largest window 68.7 to 68.7 MiB), `ACCIDENT` +11.7% (largest window 400.2 to 400.3 MiB), `BACKSTAB` +25.6% (largest window 201.6 to 206.6 MiB).
The first run, before fixes 2 and 3, had median builds of 495 ms (`ACCIDENT`) and 433 ms (`BACKSTAB`); the cull now measures each prop against every camera of the film with no index, the likely cause of the difference, not profiled.

**Native stores unchanged**, merged build against `main` a63d85c: `mise run parity-residue` between their `mise run parity -- --no-build --software-only` roots, 0 differing pixels on all seven reference films; `cmp` identical for `frames.zst` and `layers.zst` on `ACCIDENT` (`--frame-step 3`) and `BACKSTAB` (`--frame-step 7`) open-model stores.
`mise run check` passed, and `mise run test-gpu` ran 266 tests with 0 failures and 1 ignored.

**Instruction counts**: `mise run icount-suite`, three repeats, stores the same as the baseline's ([rows](detail-windows-icount/)); outside glibc's allocator, change of the medians:

| Span | Change | Baseline repeat range | Suite's verdict |
|---|---|---|---|
| `LOCATION` 3680..=3709 | +9,047,303 (+0.0249%) | 0.0094% | inside the threshold |
| `INTRO` 2500..=2529 | −4,684,208 (−0.0153%) | 0.0039% | inside the threshold |
| `INTRO` 1350..=1379 | −2,018,662 (−0.0074%) | 0.0199% | inside the threshold |

`LOCATION`'s rise is real although inside the threshold: its three counts on the branch all lie above its three baseline counts.
It is paid at load, not per tick: Cachegrind on tick 3680 alone already differed by 4.7 M instructions on the branch binary as linked and 8.1 M on it relinked (whole run), against 9.2 M over the 30 ticks.
Callgrind on that tick put 5.8 M of a 7.0 M difference on the main thread, 4.4 M of it in scene assembly (`build_world_placed` 4.5 M).
The work looks the same (`SpanChunks::any_within` 51,502 calls on both, `malloc` 4,602,293 on `main` and 4,602,124 on the branch), and the functions whose counts moved include ones in `world/terrain.rs`, `world/mesh.rs`, `world/placed.rs` and `world/tap_props.rs`, which the branch does not edit, inlined differently on the two builds.
So the rise is taken to be the compiler's code generation for the changed crate, which our source does not control `[Hypothesis]`.
The one piece of added work found is that `place_props_within` builds the same `SpanChunks` twice on a load's walk, about 86,000 instructions, left as is.
Valgrind 3.22 read no symbols from the branch binary as linked, so the Callgrind run and one of the Cachegrind runs used it relinked with `-C relro-level=off`.

**Verdict**: adopted for P0; no sampled still on the merged build differs from the film-wide one.
Against the long-task cap of 100 ms, build plus plan is far over it on the long films, so the build belongs in a worker, and install plus impacts is over it too, so P1 must keep the ground impacts across a swap or compute them off the page's thread.

**Lives in**: [`open-model-load.md`](../../../research/render-perf/open-model-load.md) section 5.

## 2026-12-22: Detail windows in the browser: baseline and one prototype swap (#2494)

**Question**: what does a Modern switch cost in the browser today on two long films, what does the classic-detail-first prototype change, and which of the approved bars do they meet?

**Bars** (approved on #2494, 2026-12-20): Modern moving within the classic load plus 10%; no task over 100 ms after that; page wasm heap high-water at most twice the classic load's; the build in a dedicated worker unless the page's thread holds its 95th percentile of build plus plan under the cap.

**Method**: [`browser-bench/detail-stream.cjs`](browser-bench/detail-stream.cjs) on the site built from 2e34d1e plus this change, served by `astro preview`, 4-core cloud container, headless Chromium 159.0.8154.112.
The adapter reported `swiftshader` (a fallback adapter), not lavapipe, under the same flags as the earlier runs, so the GPU-side figures are a software GPU's.
`ACCIDENT` and `BACKSTAB`, each alone in a folder given to "Your files", play as scripts on the open models; both fetch the people zip before their classic load, which the load figures leave out.
"Moving" is the first drawn frame whose tick advanced, timed from the load call for classic and from the Look change for Modern.
Three fresh contexts a film, each a cold load then a warm reload.
"Today" is the page as it is; "prototype" is `?detail=dev`, where Modern loads its world at classic detail, keeps what builds each window's, and installs a window when the bench asks.
Raw results: [`images/2494-detail-stream/`](images/2494-detail-stream/); their `commit` is the parent of this change.

**Time to a moving picture**, ms, median (min to max) of three, with the range of the per-run ratios:

| Film, run | Today: classic | Today: Modern | Ratio | Prototype: classic | Prototype: Modern | Ratio |
|---|---|---|---|---|---|---|
| `ACCIDENT`, cold | 2,451 (2,409-2,780) | 12,730 (12,111-13,275) | 4.4-5.5 | 2,303 (2,293-2,703) | 8,187 (7,269-8,208) | 3.0-3.6 |
| `ACCIDENT`, warm | 2,279 (2,255-2,416) | 13,523 (11,945-13,913) | 5.3-5.9 | 2,292 (2,271-2,610) | 8,651 (7,827-9,522) | 3.4-3.8 |
| `BACKSTAB`, cold | 2,223 (2,125-2,268) | 14,045 (13,123-14,876) | 5.9-7.0 | 2,187 (2,055-2,291) | 8,047 (7,496-9,107) | 3.5-4.2 |
| `BACKSTAB`, warm | 2,090 (2,040-2,108) | 14,967 (14,634-16,122) | 7.0-7.6 | 3,092 (2,049-3,306) | 8,422 (8,283-9,108) | 2.5-4.4 |

The switch is one task on the page's thread in both.

**Where the prototype's switch goes**: temporary `console.log` probes in `Player::load`, not committed, one run a film.
The scene, world included, took 2.0-2.9 s against the classic load's 1.8 s, and opening the Modern renderer 5.7-6.4 s against classic's 0.3-0.5 s.
A CDP CPU profile of one `ACCIDENT` switch (8.8 s under the profiler) put 6.4 s in `writeBuffer`, under `GpuModel::upload` of the scene's shapes in `SceneRenderer::new`, and 1.75 s in `Kit`'s scene build.
The likely reading is that the page's thread waits there while the software GPU compiles the Modern pipelines just created, as #2445's trace showed on lavapipe `[Hypothesis]`: the GPU process was not traced, and no hardware GPU was available.
The kit's `CTRY` opened its Modern renderer in 12 ms in the same build, so the wait is not a fixed cost of the look's open.

**Page wasm heap high-water**, MiB, six runs a film (the Classic column is the "today" runs' classic loads; the prototype's own reach 407 and 429 MiB):

| Film | Classic | Today: Modern | Ratio | Prototype: Modern, no window installed | Ratio | Prototype after installing each window on the page |
|---|---|---|---|---|---|---|
| `ACCIDENT` | 389-403 | 1,784-1,794 | 4.4-4.6 | 627-637 | 1.55-1.64 | 2,811 (about 7 times classic) |
| `BACKSTAB` | 415-428 | 1,581 | 3.7-3.8 | 642 | 1.5 | 3,062 (about 7 times classic) |

The fit worker's heap was 249 MiB in each run.
Renderer / GPU process RSS after 10 s of Modern, MiB: `ACCIDENT` 1,830-1,839 / 546-553 today and 831-840 / 496-504 in the prototype; `BACKSTAB` 1,586-1,588 / 313-315 and 792-796 / 313-316.
A warm reload's renderer peaked at 2,511 MiB (`ACCIDENT`) and 2,285 MiB (`BACKSTAB`) today.
Detail bytes held in the prototype: the retained source 48.3 and 37.4 MiB, the classic world's plan 91.0 and 96.9 MiB, and a window's plan at the median 99 and 81 MiB and at most 393 and 200 MiB.

**10 s of Modern play**, frame interval p50 / p95 in ms: `ACCIDENT` 133-150 / 183-200 today and 133-150 / 167-233 in the prototype; `BACKSTAB` 300-333 / 333-450 and 300-367 / 350-450.
Long tasks: today `ACCIDENT`'s longest were 62-102 ms, one run of six over 100 ms, and `BACKSTAB` had none; the prototype had none on either film.
Five of `ACCIDENT`'s six runs today also had a 101-143 ms gap in a 10 ms timer, the page's thread held across tasks; no gap over 100 ms was recorded in `BACKSTAB`'s runs or the prototype's.

**Each window on the page's thread** (`Player::dev_install_window`, one run a film, paused, ms as p50 / p95 / max, nearest rank):

| | `ACCIDENT`, 32 windows | `BACKSTAB`, 73 windows |
|---|---|---|
| Build | 2,252 / 4,126 / 5,301 | 3,331 / 5,782 / 7,171 |
| Plan | 355 / 788 / 931 | 304 / 540 / 898 |
| Build plus plan | 2,597 / 4,825 / 6,232 | 3,666 / 6,325 / 8,005 |
| Install plus ground impacts | 94 / 141 / 150 | 149 / 218 / 275 |
| The next frame's JavaScript | 109 / 388 / 543 | 127 / 518 / 624 |

The page keeps drawing while paused, so these builds shared the 4 cores with the software GPU.

**The worker estimate** (`measure_window_build` in a fresh worker; the windows of median, 95th-percentile and largest build plus plan above):

| Film, window | Load, ms | Build + plan, ms | Worker heap, MiB | Plan, MiB | Vertex and index arrays, MiB (share) | Copy into the page, ms |
|---|---|---|---|---|---|---|
| `ACCIDENT` 3 | 2,769 | 2,462 | 645 | 105 | 75 (71%) | 39 |
| `ACCIDENT` 26 | 2,019 | 4,506 | 1,043 | 196 | 141 (72%) | 87 |
| `ACCIDENT` 6 | 2,588 | 6,612 | 1,846 | 393 | 299 (76%) | 186 |
| `BACKSTAB` 34 | 2,476 | 4,415 | 453 | 82 | 50 (62%) | 14 |
| `BACKSTAB` 4 | 2,190 | 6,221 | 674 | 149 | 96 (64%) | 36 |
| `BACKSTAB` 71 | 2,917 | 6,993 | 932 | 200 | 140 (70%) | 96 |

The worker loads its own copy of the inputs, classic-detail world included, and drops the scene before the build; its heap is the high-water mark.
The transfer of the two buffers read 0 to 5 ms between the two threads' clocks, at the limit of what those resolve.
The arrays are a lower bound on the hand-over: no wire format for the rest of the world exists yet.

**Bars**:

| Bar | Today | Prototype, or a worker design |
|---|---|---|
| Modern moving at most classic load + 10% | Not met: 4.4 to 7.6 times | Not met on this software GPU: 2.5 to 4.4 times, the renderer's open being most of the excess |
| No task over 100 ms after that | 11 of 12 runs of 10 s play had no long task over 100 ms (one had a 102 ms task; `ACCIDENT`'s runs had timer gaps to 143 ms); no window is installed | Not met: on the page's thread a window's build and plan is seconds; a worker still leaves the page a copy (up to 186 ms measured), the ground impacts and the new world's first frame |
| Page heap at most twice classic | Not met: 3.7 to 4.6 times | Met before any window (1.5 to 1.6 times); not met after building windows on the page (about 7 times). With a worker: not measured; adding `ACCIDENT`'s largest arrays (299 MiB) to the prototype's 630 MiB would pass twice classic, an estimate |

**Verdict**: build in a dedicated worker; the page-thread 95th percentile of build plus plan is 4.8 s and 6.3 s against the 100 ms cap.
P1 has three more costs to remove before the bars can hold: the Modern renderer's open on a look switch, the ground impacts after a swap, and the new world's first frame; a hardware GPU run of this bench would say how much of the first and last is the software GPU's.

**One cut-boundary swap, before and after**: `ACCIDENT` window 10 (from tick 6691), our render, 320x240, 67 frames 4 ticks apart from tick 6591 to 6855, the classic world kept on the left and the window swapped in at the cut on the right.
The same tick read twice on the same world differed by 0 pixels, and at the five ticks compared from the cut on, the two sides differ by 3,680 to 15,864 of 76,800 pixels: the far forest and town appear.
The run that wrote the frames hit its 25-minute limit at 67 of 75 pairs; software-GPU frames of a window world took the bench many seconds each.
The clip is in the project's files, `2494-detail-stream/accident-cut-6691-before-after.mp4`, not in the repository.

**Deviations from the plan**: `PlannedWorld::geometry_bytes` in `stunt-render` gives the worker its arrays; `Kit::detail_scene` and `Kit::window_world` hold the windowed load, so `stunt-scene`'s callers are unchanged; the bench also has `windows`, `worker` and `clip` modes.

**Native stores** with and without this change (the build from its tree against 2e34d1e's), since it also removes the duplicate `SpanChunks` build the entry above left in `place_props_within`: `mise run parity-residue` between their `mise run parity -- --no-build --software-only` roots, 0 differing pixels on each of the seven reference films; `cmp` identical for `frames.zst` and `layers.zst` on the `ACCIDENT` (`--frame-step 3`) and `BACKSTAB` (`--frame-step 7`) open-model stores, rendered with `--player` naming the patch3 `PLAYONE.EXE`.
`mise run icount-suite` was not rerun, so the instructions that removal saves were not measured.

**Lives in**: [`open-model-load.md`](../../../research/render-perf/open-model-load.md) section 5.

## 2026-12-22: swapping the picked occurrence between game and open model (#2280)

- **Question**: can the `?debug` inspector draw the one picked occurrence in the other version of its shape, and restore it, leaving every other occurrence, the clock and the camera alone?
- **Method**: PR 2 of the [implementation plan](https://github.com/neilsh/stunt-reel/issues/2280#issuecomment-7949742720).
  The scene draws the other version under a spare shape id, so the renderer's upload, relight and pose need no change.
  A placement leaves the world's draw by the cut that already moves props after a sprite, and one extra draw stands in for it.
  The page's own build was driven in headless Chromium with WebGPU on lavapipe, on `CTRY` with its `.ALL`: pick, swap, revert, comparing canvas pixels.
- **Result**: the plan's "flat faces draw as decals" was wrong.
  The world paints flat ground in walk order with no depth test, so a decal drawn afterwards covered a flat strip lying on a swapped field.
  The replacement's flat faces are instead painted in the ground walk: a placement's where the original's were, a view-facing prop's after all the world's ground.
  Their corners go exactly onto the plane, as the world build puts its own: left a few centimetres up, the ground's depth hid what stood on the original.
  A placement's replacement takes the world build's vertex class and drops true colour, smooth normal and Gouraud shading.
  On the synthetic tile, swapped for itself, the modern look's page is then unchanged in colour, layer and shape.
  New open models (a new pack order, a later fit) drop the swap, since a film on the game's shapes is not redrawn for them.
  In Chromium, one field placement and one actor swapped in both directions; each revert left 0 differing pixels, the tick and pause state were unchanged, the page made no request and logged no error.
  `CTRY` refused `OP_TAP` shapes, and on open models one shape its `.ALL` lacks.
  After review, the same page in the classic look swapped 21 picked occurrences: 18 changed pixels and 3 changed none, and a pack reorder dropped the swap.
  Those 3 are picks of a level of detail the walk was not drawing (`0x0604` where its stand-in `0x0605` draws; a native GPU probe found that removing the picked record changed 0 pixels and removing its partner did not): the pick lists every placement the world mesh holds, and this entry's change leaves that as it was.
  Limits left: a replacement is outlined as a shape is, not as the world outlines its props; a view-facing replacement's flat faces show where the film's own draw of such a face at ground height loses to the ground; a sprite the walk places draws over a replaced placement in front of it; the replacement draws only while the walk keeps some slice of the original, so a larger one can vanish at the screen's edge; a ground-snapped decal's replacement is not snapped; the lamps and collision of the original stay; an inset's lamp glow skips the replacement, as it does every shape.
- **Verdict**: adopted; library scripts and a game folder were not tried in a browser, and the Chrome/WebGPU pass is left to a person.
- **Lives in**: `crates/stunt-core/src/scene/shape_override.rs`, `crates/stunt-render/src/scene_renderer.rs`, `crates/stunt-player-wasm/src/alternate.rs`.

## 2026-12-22: the inspector picks only the level of detail drawn (#3019)

- **Question**: can the pick, and the diagnostic labels that share its list, leave out the world placements the scenery walk does not draw?
- **Method**: `WorldPlacements::drawn` marks, once per view prepared and only while candidates are collected or a placement is swapped, each record the walk kept a slice of; `prepare_view` lists those alone.
  An uncommitted native probe on `CTRY` in the classic look (lavapipe, 320x240, every 33rd tick, a pick every 4 pixels) swapped each picked placement for a 6 m square and compared the index plane, before and after.
- **Result**: before, 86 placements were picked over 311 placement-frame pairs, and 48 of them changed no pixel on some frame (116 pairs), `0x0604`, `0x03DD` and `0x0263` among them.
  After, 62 placements were picked over 210 pairs, and 1 changed no pixel on 1 frame: record 134 (shape `0x0395`) at tick 858.
  There an empty replacement changed no pixel either, while a square 20 times as large changed 1381, so the walk keeps the record and its own geometry shows on no pixel; what hides it was not established.
  `CTRY` mode 13h stores and unlabelled diagnostic stills at ticks 298, 694 and 1091 are byte-identical before and after; the labelled stills differ.
- **Verdict**: adopted.
  A swap stays on its own record: while the other level draws, the highlight hides and the other level draws as the film has it.
- **Lives in**: `crates/stunt-render/src/scene_renderer.rs`.

## 2026-12-23: The switch profiled, and the scene kept (#3158)

- **Question**: where do the `?detail=dev` prototype's 5 s go on a hardware GPU, and how much of it can go without changing a pixel?
- **Method**: `browser-bench/detail-stream.cjs profile` at 868cba1a0 (a CDP CPU profile and a Chrome trace of one switch, after one unprofiled switch), headed Chrome 159 on an RTX 4070 laptop with `--force_high_performance_gpu`, the player built locally.
  The change was then checked with [`browser-bench/switch-frames.cjs`](browser-bench/switch-frames.cjs) in headless Chromium on SwiftShader, the build before it against the build with it, on `ACCIDENT`: Modern, Classic and Modern again, paused at ticks 100, 1500 and 4000.
  In [`images/2494-switch-profile/`](images/2494-switch-profile/): the raw SwiftShader results, and an extract of the hardware runs' printed rows; their full JSON and traces are on the maintainer's machine, in `stunt-reel.data\bench\2494-switch-profile-rtx4070-20261223`.
- **Result**: hardware, profiled (plain) switch: `ACCIDENT` 6.0 (6.6) s, `BACKSTAB` 5.1 (4.9) s; renderer open 3.1 and 2.9 s, scene build 2.8 and 2.1 s; 33 pipelines took 2.8 and 2.7 s in `APICreateRenderPipeline`, inside which fell 2,741 of 2,776 ms and 2,650 of 2,653 ms of the page's `WaitForToken`.
  Software GPU: all 9 frames identical; first Modern switch over three runs 8.9-10.7 s before and 7.1-7.9 s after, the other switches too noisy to quote.
- **Verdict**: keep the resident world on a look or quality change.
  Pipeline compiles alone take 2.7-2.8 s, more than a classic load: the [hardware baseline](https://github.com/neilsh/stunt-reel/issues/2494#issuecomment-7983079678) puts 5.2-5.7 s at 2.8-3.0 times it, about 1.9 s; where to move them is the maintainer's call.
- **Lives in**: [`open-model-load.md`](../../../research/render-perf/open-model-load.md) section 5, `crates/stunt-player-wasm/src/web/detail.rs`.

## 2026-12-23: A window built in a worker and installed on the page (#3158)

- **Question**: can a detail window be built and planned off the page's thread and still draw what a page-thread build draws, and what does the page then pay?
- **Method**: `browser-bench/detail-stream.cjs same` at 9bb2a1f, `?detail=dev` on a local build, headless Chromium 159 on SwiftShader, `ACCIDENT`, window 1, paused at ticks 664, 826, 957, 1087 and 1249: canvas shots at classic detail, after `playerDetail.install(1)` (page thread), and, after installing window 2, after `playerDetail.build(1)` (worker), which then builds it once more.
  Raw results, with each shot's SHA-256: [`ACCIDENT-same.json`](images/3158-worker-window/ACCIDENT-same.json).
- **Result**: the worker-built and page-built shots are byte-identical at all five ticks, and differ from the classic ones at four.
  The window crosses as 72.3 MB of vertex, index and outline words plus 43.8 MB of `postcard` tables.
  Worker, two builds of the window: build 1.51-1.67 s, plan 0.28-0.33 s, encode 62-87 ms, worker wasm heap 530 MiB; the first load of the film in the worker took 2.2 s.
  Page: decode (with the facing shapes and extents) 69-85 ms, install 2 ms, impacts 89-132 ms.
- **Verdict**: the hand-over works.
  Decode, install and impacts run in one call, at least 176 and 203 ms in the two builds, over the 100 ms task bar on this software GPU, so the cut-boundary swap has to measure them on a hardware GPU and may have to split or shrink them.
- **Lives in**: [`open-model-load.md`](../../../research/render-perf/open-model-load.md) section 5, `crates/stunt-render/src/window_wire.rs`, `crates/stunt-player-wasm/src/web/detail.rs`, `site/src/player/detail-worker.ts`.

## 2026-12-23: Windows swapped in as the film plays (#3158)

- **Question**: under `?detail=stream`, do built windows install at cuts during play, and not while paused?
- **Method**: [`browser-bench/stream-swaps.cjs`](browser-bench/stream-swaps.cjs) on the branch of this entry, a local build, headless Chromium on SwiftShader, `ACCIDENT` on the open models in Modern: seek to tick 1200 and play, pause, seek to 100, resume and seek to 1700.
  Raw output: [`ACCIDENT-run.txt`](images/3158-stream/ACCIDENT-run.txt).
- **Result**: window 2 installed once the clock passed its cut at 1282, and window 3 past 1792; the paused seek to tick 100 put the classic world back and installed nothing.
  A window's planned bytes were 109 and 116 MB; the 688 MiB wasm heap the script prints was recorded at the switch to Modern, before any window was built.
  This software GPU took seconds a frame with a window drawing, and in places with the classic world while a window built.
- **Verdict**: the swaps work.
  The acceptance bars (time to a moving picture, the 100 ms task cap, the heap cap) are not measured here.
- **Lives in**: [ADR 0077](../../../docs/adr/0077-the-web-players-modern-world-streams-by-shot.md), [`open-model-load.md`](../../../research/render-perf/open-model-load.md) section 5, `crates/stunt-player/src/detail.rs`.

## 2026-12-23: Impact motions kept across a swap, and the swap frame profiled (#3158)

- **Question**: can the ground impacts survive a world swap, and what else does the frame that swaps spend its time on?
- **Change**: the part of the impacts no terrain enters (each tick's motions, sampled off the timeline and the actors' shape extents) is now kept across `FilmScene::swap_world`; the swap only asks the new ground under each motion.
  `Impacts::new` is that part followed by that question, so a world's impacts are what they were.
- **Method**: [`browser-bench/detail-stream.cjs swaps`](browser-bench/detail-stream.cjs) on the branch of this entry before its first commit (the JSON's `commit` is therefore the parent's), `mise run site`, headless Chromium 159 on SwiftShader, `ACCIDENT` on the open models, 150 s of play under `?detail=stream` with a CDP CPU profile, its samples cut to the frames that swapped.
  Times, and the profile's totals cut to the rows about the swap frame: [`ACCIDENT-swaps.json`](images/3158-swaps/ACCIDENT-swaps.json).
- **Result**: two swapping frames, 207 ms and 4,403 ms of JavaScript, 4,569 ms under the profiler between them.
  4,473 ms of that is in `WorldInstances::partition`, the new world's first instanced frame, nearly all of it inside `writeBuffer`; `FilmScene::blast_cache` is 40 ms; no function of the impact build shows above 3 ms.
- **Verdict**: the impacts no longer cost the swap frame a film-wide pass.
  The arena upload is what is left on this software GPU, where a `writeBuffer` also waits for the frames in flight (`[Hypothesis]`), so the figure says little about a hardware GPU.
- **Lives in**: [`open-model-load.md`](../../../research/render-perf/open-model-load.md) section 5, `crates/stunt-core/src/scene/impact.rs`.

## 2026-12-23: The bars measured on an RTX 4070, and a window read over three tasks (#3158)

- **Question**: how does `?detail=stream` stand against #3158's bars on a hardware GPU?
- **Method**: [`browser-bench/detail-stream.cjs`](browser-bench/detail-stream.cjs) `stream` (120 s of play), `baseline` (no `?detail`, 10 s of play) and `swaps` on an RTX 4070 laptop, headed Chrome 159 with `--force_high_performance_gpu`, `ACCIDENT` and `BACKSTAB` on the open models, three contexts each run cold then warm.
  First round at `91e8fcd` and `cd991cf`, the second, after the fix below, at `196adb6` on `ACCIDENT` alone.
  An extract of every run's figures: [`results.json`](images/3158-rtx4070/results.json); the full JSON and logs are on the maintainer's machine, under `stunt-reel.data\bench\3158-stream-20261223`.
- **Result, first round** (ranges over the six runs of a film):

  | | `ACCIDENT` stream | `ACCIDENT` default | `BACKSTAB` stream | `BACKSTAB` default |
  |---|---|---|---|---|
  | Classic moving, s | 1.74-1.90 | 1.66-1.82 | 1.70-1.81 | 1.66-1.77 |
  | Modern moving, s | 4.72-7.24 | 14.73-16.30 | 4.22-4.58 | 12.19-13.19 |
  | Classic page heap, MiB | 528-529 | 528-546 | 427-456 | 429-446 |
  | Modern page heap, MiB | 1492-1649 | 2028-2043 | 945-1051 | 1590-1654 |
  | Frame p95 in play, ms | 22.2-25.4 | 6.2 | 12.2-18.1 | 6.2 |
  | Longest frame, ms | 166-291 | 36-43 | 85-97 | 11-43 |

  The JavaScript of frames that swapped the world took 36 ms at the median, 69 at p95 and 70 at most on `ACCIDENT` (54 frames), and 23, 85 and 88 on `BACKSTAB` (42).
  `ACCIDENT`'s every run had one task over 100 ms, 151-271 ms about 64 s into play; `BACKSTAB` and the default had none.
  In the `swaps` run that task was 202 ms in `Player::detail_built`: 119 ms decoding the window's `postcard` tables, the rest mostly in the page's JavaScript copying the arrays in.
  The renderer process's peak working set, one `stream` run a film, was 3587 MiB on `ACCIDENT` (default 2879-2883) and 2304 MiB on `BACKSTAB` (default 1949-3235).
- **Change**: the copy, the world and the plan's tables are each a task of their own (`WindowDecode`, `Player::detail_decode`).
- **Result, second round** (`ACCIDENT`): no task over 100 ms in the `swaps` run or the six `stream` runs; Modern moving 5.37-5.76 s; page heap 1564-1660 MiB; 54 swapping frames' JavaScript at 33 ms median, 65 p95, 67 most; frame p95 18.3 ms, longest 79-109.
- **Verdict**: against the bars, the 100 ms task cap held in these runs (`BACKSTAB` before the split, `ACCIDENT` after it); Modern moving is 2.3 times classic's time or more, not within 10%; the page heap is 2.1 to 3.1 times classic's, not within twice.
  The default stays off.
  Why play under the stream has a longer p95 frame than the default is not known; the default's play is 10 s and the stream's 120 s, so their frame, task and heap figures cover different stretches of film.
- **Lives in**: [`open-model-load.md`](../../../research/render-perf/open-model-load.md) section 5, `crates/stunt-render/src/window_wire.rs`, `crates/stunt-player-wasm/src/web/detail.rs`.

## 2026-12-23: Modern's pipelines compiled while Classic plays (#3158)

- **Question**: does making Modern's pipelines under Classic shorten the switch?
- **Change**: while Classic plays the player makes one of them a frame (`Renderer::prewarm`, `Prewarm::step`), sun depth passes included at High; the renderer the switch opens asks for equal descriptors.
- **Method**: [`warm.cjs`](images/3158-prewarm/warm.cjs), `mise run site` on the branch of this entry, headless Chromium 159 on SwiftShader, the page's kit film: switch to Modern as soon as the film loads, or 90 s later, each twice, timing from the change to two animation frames and `onSubmittedWorkDone`.
  The control is the same build with the player's `prewarm_modern` call commented out.
  Raw output: [`run.txt`](images/3158-prewarm/run.txt), [`control.txt`](images/3158-prewarm/control.txt).
- **Result**: 90 s after the load, the switch took 7.0 and 6.6 s with the preparation and 10.5 and 13.0 s without it.
  At once it took 14.5 and 16.8 s with and 16.5 and 18.0 s without.
  `createRenderPipeline` calls before the late switch: 49 with, 14 without (Classic's own).
  A run of the build before the credits overlay's pipeline joined the preparation gave 6.7 and 5.6 s late and 18.5 and 20.5 s at once ([`run-without-credits.txt`](images/3158-prewarm/run-without-credits.txt)).
- **Verdict**: on this software GPU the preparation shortens a switch made after it has finished; waiting alone shortens it too.
  The calls do not show what the browser reuses.
  A switch made at once was slower than the control in one of the two builds and faster in the other, so these runs do not say what the preparation does to it.
  The switch time on a hardware GPU is not measured, and Classic's stutter while compiling is not recorded anywhere yet.
  Each step rebuilds the shader modules and layouts to make its one pipeline; that cost is not measured.
- **Lives in**: [`open-model-load.md`](../../../research/render-perf/open-model-load.md) section 5, `crates/stunt-render/src/prewarm.rs`.

## 2026-12-23: The window worker loaded without a world, and bounded (#3191)

- **Question**: what does the window worker save by not building the classic world it throws away?
- **Change**: the worker loads with `WorldFrom::Nothing` (`Kit::window_source`).
  The page ends a worker whose reply says its heap is over 768 MiB, and ends it when the film or look playing streams no windows.
- **Method**: a copy of [`browser-bench/detail-stream.cjs`](browser-bench/detail-stream.cjs) `worker` that also hashes each reply's four arrays (SHA-256), on `main` `5ecc879` and the branch, windows 1, 6 and 9 of `ACCIDENT` and `BACKSTAB` on the open models, headless Chromium on SwiftShader in one cloud container, one run each.
- **Result**: all six windows' `meta`, `vertices`, `indices` and `edges` match `main`'s.
  Figures: [`results.json`](images/3191-worker/results.json).

  | | `ACCIDENT` `main` | `ACCIDENT` branch | `BACKSTAB` `main` | `BACKSTAB` branch |
  |---|---|---|---|---|
  | First load, ms | 2524 | 464 | 2662 | 666 |
  | Worker heap after window 1, MiB | 532 | 428 | 656 | 695 |
  | After window 6, MiB | 1564 | 1265, then ended | 656 | 695 |
  | Load after that restart, ms | | 383 | | |

- **Not measured**: the RTX 4070 figures of #3191 (worker heap over a whole stream, load time, tasks over 100 ms).
- **Lives in**: [`open-model-load.md`](../../../research/render-perf/open-model-load.md) section 5, `site/src/player/detail-dev.ts`, `crates/stunt-player-wasm/src/web/detail.rs`.

## 2026-12-23: A detail window capped at 125 MiB (#3192)

- **Question**: does capping each window's planned bytes bring the page's wasm heap within twice classic's?
- **Change**: a window over 125 MiB (`WINDOW_MAX_BYTES`) is built again at scenery detail 16, 8, 4 or 2 (`stunt_player::detail::fit_window`), and the page asks for that detail the next time.
- **Method**: `browser-bench/detail-stream.cjs seeks`, 20 seeks a film, twice each of ten large windows the plan chose, seven of them over the cap, headless Chromium on SwiftShader in one 4-core cloud container, one run a film on the open models, built from the branch of this entry (the raw output names its parent commit).
  Raw output: [`ACCIDENT`](images/3192-cap/ACCIDENT-seeks.json), [`BACKSTAB`](images/3192-cap/BACKSTAB-seeks.json).
- **Result**:

  | | `ACCIDENT` | `BACKSTAB` |
  |---|---|---|
  | Page wasm heap after the classic load, MiB | 470 | 442 |
  | Most after any seek, MiB | 915 (1.95 times) | 748 (1.69 times) |
  | Growth from seek 11 to seek 20, MiB | 114 | 0 |
  | Seeks whose window was in within 25 s | 6 of 20 | 10 of 20 |
  | Worker starts | 2 | 1 |
  | `ACCIDENT` window 6 | built at detail 2 | |

- **Stills**: native `stuntreel --look modern --open-models` on the kit's island at 640x480, the whole film at detail 32 against the detail the run picked, three ticks each of `ACCIDENT` windows 6 (2) and 26 (8) and `BACKSTAB` window 71 (8): 0 to 0.5% of pixels differ.
  These are whole-film builds at the lower detail, not the window worlds.
- **Verdict**: on this software GPU the heap is within twice classic's on both films, by little on `ACCIDENT`, and its growth over the second round of seeks is over the plan's 64 MiB there; why is not known.
  A seek's window was often not in within 25 s, on a software GPU that takes seconds a frame; no run without the cap was made to compare.
- **Not measured**: the RTX 4070 figures of #3192 (heap after 120 s of play, long tasks, Modern's moving time, late windows, GPU process memory).
- **Lives in**: [`open-model-load.md`](../../../research/render-perf/open-model-load.md) section 5, `crates/stunt-player/src/detail.rs`, `crates/stunt-player-wasm/src/web/detail.rs`, `site/src/player/detail-dev.ts`.

## 2026-12-23: The preparation, the bounded worker and the window cap on an RTX 4070 (#3158, #3191, #3192)

- **Question**: what do #3193, #3196 and #3200 do on a hardware GPU?
- **Method**: [`detail-stream.cjs`](browser-bench/detail-stream.cjs) from build A against three builds on one RTX 4070 laptop, headed Chrome 159, `ACCIDENT` and `BACKSTAB` on the open models: A = `main` 20d42ce1, B = 5ecc8791 (before all three changes), C = f9e52bfc (before #3200).
  `baseline` on A and B; `worker` (windows 1, 6, 10 of `ACCIDENT`; 1, 2, 4 of `BACKSTAB`) on A and B, one run each; `same` window 1 of `ACCIDENT` on A; `stream` with 120 s of play on A and C; `seeks` on A.
  Figures per run, extracted from the result files: [`results.json`](images/3158-rtx4070-2/results.json).
  B and C also lack whatever else merged after them.
- **Preparation** (A against B, six runs a film): median switch 11.7 against 15.3 s (`ACCIDENT`) and 9.3 against 13.3 s (`BACKSTAB`).
  A made 35 pipelines, the last 5.2 to 7.0 s after the kit film loaded; Classic's frames over 50 ms summed to 5.0 to 6.8 s against 1.2 to 1.3 s, 15 to 16 such frames against 1 or 2, the worst 1.25 to 1.36 s against 1.22 to 1.34 s.
  The script waits until 8 s pass with no new pipeline, so A's window before the switch was 13.3 to 15.5 s and B's 8.2 to 8.4 s: the sums cover unequal windows, and A had about 5 s longer before switching.
- **Worker** (#3191): after the last reply of `stream`, 666 and 435 MiB (bar 768; `ACCIDENT`'s peak was 1205 MiB, so it holds there by the restart); `loadMs` 752 against 1882 ms and 691 against 2009 ms, one load each; `ACCIDENT`'s `same` matched at 5 of 5 shots.
- **Cap** (#3192): page heap 2.11 to 2.43 times classic's on `ACCIDENT` (C: 3.34 to 3.47) and 1.73 to 1.88 on `BACKSTAB` in `stream`; 888 of 416 MiB and 810 of 437 MiB in `seeks`, the same from the 11th seek to the 20th.
  Median Modern moving, A against C: 2.08 against 2.50 s (`ACCIDENT`), 1.56 against 1.46 s (`BACKSTAB`, A later in 5 of 6).
  `seeks` on `ACCIDENT` had seven tasks of 104 to 135 ms.
  In `stream`, each switch to Modern had a task of 1.3 to 2.3 s on A and 1.3 to 2.6 s on C; `BACKSTAB`'s had a second of 120 to 125 ms on A and 113 to 117 ms on C.
  During play A had none over 100 ms and C one of 168 ms (`BACKSTAB`).
  One first visit a film was not in after 25 s.
- **Verdict**: the worker's heap and `loadMs` bars are met, and `same` on `ACCIDENT`; the page heap bar is met on `BACKSTAB` and not on `ACCIDENT`; the preparation shortens the switch and stalls Classic for longer.
- **Lives in**: [`open-model-load.md`](../../../research/render-perf/open-model-load.md) section 5.

## 2026-12-23: Reopening the game folder, in a headed Chromium (#3235)

- **Question**: what does a real Chromium do with the folder picker, the kept handle and a game in a folder it will not hand over?
- **Method**: the branch at 1d3fb92c, Chrome for Testing 159.0.8154.112 on Linux, headed under Xvfb, the built page on `localhost` with a patched copy of the game; the GTK picker and the browser's prompts were clicked with `xdotool`, and drops were sent with CDP `Input.dispatchDragEvent` carrying real folders, not dragged by hand.
  Branded Chrome and Edge, and Windows, were not tried.
- **Result**: see the items below.
- **Picker**: it opens; picking asks "Allow this site to view and copy files?"; after a browser restart Reopen NAME is offered.
  Reopen reported the same 11 films, game shapes and 5 sound files as the pick.
- **Reopen**: the prompt offers "Allow this time", "Allow on every visit" and "Don't allow".
  "Don't allow" shows the page's message and keeps the button; the next press asked again.
  After "Allow on every visit" and another restart, Reopen opened with no prompt.
- **Refused folders**: the picker answers "Can't open this folder" for the home folder's `Downloads`, and Cancel there does nothing on the page.
  Dropping that folder shows the same message, and `getAsFileSystemHandle()` did not settle, even after OK.
  So the drop opens the files without waiting for the handle; no Reopen is offered for that folder.
- **Incognito**: offered within the window after a reload, and nothing once its windows were closed.
- **Verdict**: adopted, with one change from the plan's trial patch, the drop not waiting for the handle, because the wait stopped a drop of `Downloads` from opening anything.
- **Lives in**: `site/src/player/own/folder.ts`, `site/src/player/own/pick.ts`, `site/src/player/main.ts`.

## 2026-12-24: The switch's wait was the wasm heap growing (#3158)

- **Question**: what is the 1.3 to 5 s task of each switch to Modern under `?detail=stream`, and what are the tasks over 100 ms in `ACCIDENT`'s `seeks`?
- **Method**: one RTX 4070 laptop, headed Chrome 159, open models, `main` af925444f against the same tree with the change below.
  A CPU profile of one switch a build; then `detail-stream.cjs stream` with 20 s of play, six runs a film and build, each film's `main` runs before its fix runs ([`results.json`](images/3158-heap/results.json)).
  The seeks were profiled on PR #3292's build (8353fa32) and its base (379710bf), two rounds each of windows 10, 13, 25 and 27 of `ACCIDENT`, visited twice.
- **Cause**: of the 2352 ms profiled switch on `main`, 1829 ms was the allocator's own `memory.grow`; it grows the heap 64 KiB at a time, and in one unprofiled run the heap went from 470 to 682 MiB over the switch.
- **Change**: before the first switch the player allocates and frees one block of half the heap's size (`reserve_heap`), so most of that growth is one step.
  The same profile then takes 378 ms with no growth among its rows.
- **Result**, medians and ranges:

  | | `ACCIDENT` `main` | `ACCIDENT` fix | `BACKSTAB` `main` | `BACKSTAB` fix |
  |---|---|---|---|---|
  | Classic load, ms | 878 | 911 | 951 | 924 |
  | Modern moving, ms | 2283 (1681-2545) | 424 (400-730) | 1299 (1023-1372) | 326 (306-345) |
  | Runs within classic's load plus 10% | 0 of 6 | 6 of 6 | 1 of 6 | 6 of 6 |
  | Longest task of the switch, ms | 1627-2490 | 348-678 | 954-1314 | 248-280 |
  | Page heap over classic's | 1.95-2.10 | 1.88-2.12 | 1.44-1.51 | 1.50 |

  No task was over 100 ms in the 20 s of play in any run.
  One `seeks` run of the fix on `ACCIDENT` had none either, with all 20 windows in and the page heap at most 879 MiB, 2.16 times classic's 408; `main`'s one run, also with all 20 in, had 18, of 101 to 204 ms, and reached 917 MiB, 2.25 times.
- **Seeks**: the base had no task over 100 ms in either round and the PR's build had eight in each, of 101 to 113 ms.
  Six of each eight had no swap in them: they are frames of an explosion, whose particles take most of the time.
  The PR's mesh copy took 4 to 5 ms, on swaps back to the classic world alone, all of them under 90 ms.
  On those explosion frames the PR's build spends 22 ms in `BlastSolid::entry` against 7 ms on the base, from source the PR does not change; `Keep::place` is a function of its own in its profile and not in the base's, so the compiler laying the code out differently is the likely cause `[Hypothesis]`.
- **Verdict**: Modern moving within the classic load plus 10% is met in these runs; the switch is still one task over 100 ms, now spread over building the scene (147 ms) and opening the renderer (163 ms).
- **Not covered**: the reservation runs once a page, so a small film switched first leaves less for a larger one; the default player, without `?detail`, is unchanged.
- **Lives in**: [`open-model-load.md`](../../../research/render-perf/open-model-load.md) section 5, `crates/stunt-player-wasm/src/web/detail.rs`.

## 2026-12-25: The streaming bars re-measured on an RTX 4070, and ACCIDENT's heap accepted (#3158, #3192)

- **Question**: does `?detail=stream` meet #3158's and #3192's bars on current `main`, and does a tighter window cap meet the heap bar?
- **Method**: one RTX 4070 laptop, headed Chrome 159.0.8154.113, open models, `main` 2d25ee6df, `ACCIDENT` and `BACKSTAB`: [`detail-stream.cjs`](browser-bench/detail-stream.cjs) `stream` with 120 s of play and `seeks` twice a film.
  `ACCIDENT` was run again with `WINDOW_MAX_BYTES` at 100 MiB in place of 125.
  The laptop slept during one of the six 100 MiB `stream` runs, and that run is left out.
  Raw results are on the maintainer's machine, under `stunt-reel.data\bench\3192-stream-20261225`.
- **Page wasm heap** over the same run's classic load, bar at most 2:

  | | `ACCIDENT` 125 MiB | `ACCIDENT` 100 MiB | `BACKSTAB` 125 MiB |
  |---|---|---|---|
  | `stream` | 1.85-2.16, over in 5 of 6 (836-958 of 411-451 MiB) | up to 2.16 | 1.54-1.74 |
  | `seeks` | 1.98, 2.08 (816 and 858 of 412 MiB) | 1.85 | 1.83, 1.76 |
  | Growth from seek 11 to 20, MiB (bar 64) | 0, 42 | 0 | 0 |

- **Speed**: Modern moving, median, 514 ms (428-1064) against a 1057 ms classic load on `ACCIDENT` and 348 ms (337-466) against 992 on `BACKSTAB`, every run within the load plus 10%.
  No task was over 100 ms once Modern was moving; the switch was one task of 367-975 ms (`ACCIDENT`) and 263-364 ms (`BACKSTAB`).
- **Windows**, at 125 MiB: none late in the 120 s of play, and all 20 seeks were in within 25 s in every run.
  At 100 MiB `ACCIDENT` window 6 did not fit at any detail and stayed classic.
  Detail picked for the windows over 125 MiB, as window:detail: `ACCIDENT` 6:2, 9:8, 13:16, 25:16, 26:8, 27:16, 30:8; `BACKSTAB` 1:8, 4:8, 8:8, 63:16, 64:16, 71:8, 72:16.
- **Memory outside the page's heap**: GPU process dedicated memory, start/peak/end MiB, `ACCIDENT` 202/686/664 (`stream`), 201/671/640 and 174/660/637 (`seeks`); `BACKSTAB` 174/488/434, 176/396/372 and 176/396/350.
  Worker heap after the last reply: 497 MiB (`stream`) and 673 MiB (`seeks`, with a peak of 1256 and two worker starts) on `ACCIDENT`, and 485 and 693 MiB (one start in `seeks`) on `BACKSTAB`, against #3191's bar of 768, which `ACCIDENT` holds only by the restart.
- **Verdict**: at 125 MiB, Modern's moving time, the 100 ms cap once it moves, late windows, seeks, seek-to-seek growth and the page heap on `BACKSTAB` met their bars in these runs; the page heap on `ACCIDENT` did not, and the tighter cap does not meet it in `stream`.
  The maintainer accepted up to 2.2 times classic's on `ACCIDENT` (2026-12-25, decision card); the cap stays at 125 MiB and the stream stays opt-in.
- **Lives in**: [`open-model-load.md`](../../../research/render-perf/open-model-load.md) section 5.
