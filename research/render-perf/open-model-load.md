---
summary: "Open-model load time natively, in wasm, in a browser: cheap fixes (#2190, #2135), a bake (#2369), the page's wait (#2445), people zip (#2491), built trees (#2449), window worlds (#2494)."
---
# Open-Model Load Time

* **Scope**: the time `stunt_scene::island_features::load_open_models` takes to read `data/open` and the asset packs into `OpenModels`, natively and as wasm, which the web player pays before its first frame; the renderer's own world build is in [`lavapipe-render-time.md`](lavapipe-render-time.md).
* **Sources**: Callgrind profiles and timed loads in a 4-core cloud container, natively and under Node 22.23's V8, journaled in the web player's work folder (#2129); `mise run open-model-budget -- --wasm` times the native and wasm fit today ([budget](../../docs/open-models/budget.md)).
  * **Evidence tier**: `[Bounded Observation]` throughout; each figure holds for the tree and machine its entry names.

## 1. What the load costs

On `main` at `2edd16d` the load took about 2.9 s natively and 8.6 s as wasm (14.4 s for the first load, which includes V8's tier-up).
With the cheap fixes of § 2 it takes about 0.9 s natively and, as wasm under Node, 1.7 s for the first load and about 1.2 s after.
The web player's plan bakes the fitted models when the browser load stays over 1 s after the cheap fixes; no browser was measured, but the margin is 0.7 s, and § 4 shows what such a bake costs.
_Source: [Phase 1: the open-model load in wasm (#2135)](../../work/2026-12/2129_web-player/journal.md#phase-1-the-open-model-load-in-wasm-2135)._

On `main` at `290c564` (2026-12-12), after the later fixes of #2446 and #2461, `mise run open-model-budget -- --wasm` measured the fit at about 300 ms natively and 370-380 ms as wasm, each the best of three, with a wasm heap of 176,160,768 bytes after them.
That wasm figure ran under `bun`, whose engine is JavaScriptCore, not the Node V8 of the figures above, so the two are not comparable.
_Source: [PR 2539](https://github.com/neilsh/stunt-reel/pull/2539), measured twice in 4-core cloud containers._

## 2. Cheap fixes

Each left the loaded models identical (the same `Debug` digest, or byte-identical render stores for #2190).

| Change | What it does | Measured cut |
|---|---|---|
| #2190 | Converts the snap palette to `OKLab` once per thread and memoises each snapped colour | Load about 7.3 s → 0.4 s natively on that tree |
| #2135 | Takes each pack model's extent once per split prop instead of in every lot-fit test | 2.9 s → 1.0 s natively, 8.6 s → 1.8 s as wasm |
| #2135 | Memoises decoded textures (a kit's models share one colormap) and each model's recoloured texels | 1.0 s → 0.9 s natively, 1.8 s → 1.2 s as wasm |

_Source: [Phase 1: the open-model load profiled (#2135)](../../work/2026-12/2129_web-player/journal.md#phase-1-the-open-model-load-profiled-2135), [Phase 1: the open-model load in wasm (#2135)](../../work/2026-12/2129_web-player/journal.md#phase-1-the-open-model-load-in-wasm-2135)._

## 3. Where the rest goes

After § 2, generator meshes take about 31% of the load's instructions, `load_glb` 27%, the colour snap 13%, cloning cached meshes into each prop 9% and fitting meshes into their boxes 9%; no one of them is a cheap fix.
_Source: [Phase 1: the open-model load in wasm (#2135)](../../work/2026-12/2129_web-player/journal.md#phase-1-the-open-model-load-in-wasm-2135)._

## 4. What a bake costs

Encoded with `postcard`, the fitted models take 176 MB (25.7 MB gzipped) and decode in about 0.1 s natively and in wasm, against a fit of 1.6-2.4 s as wasm on the same tree (`a20f587`, where the native fit has grown to 1.36 s from § 1's 0.9 s).
The fit multiplies its inputs: the props hold 2.17 M triangles, 1.70 M of them in distinct meshes, while the pack models and generator meshes they are fitted from hold about 0.43 M.
So shipping the fitted models trades the fit for a download many times the zip of glTF files and tables the fit reads: at `a20f587` 11 times the 2.3 MB that zip was put at then (20 times the 1.3 MB with the smoke PNGs resized), and 15 times the 1.7 MB base zip a film without posed people fetches now (§ 5); [ADR 0068](../../docs/adr/0068-the-web-player-fits-open-models-in-a-worker.md) fits them in a worker instead, which hands them to the page encoded: as wasm under Node, encoding takes 0.1-0.3 s and decoding about 0.1 s.
_Source: [Phase 1: what a bake of the fitted models costs (#2369)](../../work/2026-12/2129_web-player/journal.md#phase-1-what-a-bake-of-the-fitted-models-costs-2369), [Phase 1: the worker's handoff measured (#2369)](../../work/2026-12/2129_web-player/journal.md#phase-1-the-workers-handoff-measured-2369)._

## 5. In a browser

In headless Chromium 158 the worker fits the models in about 1.1 s and the page decodes them in about 0.17 s, so the page's thread never pays the fit.
The zip it fitted from had grown to 5.8 MB, over the plan's 3 MB, 4.1 MB of it the 23 posed people GLBs; they now ship in their own zip, which the page fetches only for a film on the open models that names a posed id (157 of the 283 hosted films), so the other films fetch a 1.7 MB base zip and their fit worker's wasm heap reaches 159 MiB rather than 273 MiB (`CTRY`, `PITTS`), while a film that needs the people gets the same fitted models as before (their encodings compared byte-identical).
_Source: [The posed people in their own zip (#2491)](../../work/2026-12/2129_web-player/journal.md#the-posed-people-in-their-own-zip-2491)._

A film's own load on open models is another matter: the static world it builds grows with the film, and the two long community films measured (`ACCIDENT`, `BACKSTAB`) placed 112,000 and 120,000 props, which took 12 to 16 s and 1.1 to 1.5 GiB of wasm heap.
_Source: [Film picker step 2: open models in Chrome (#2136)](../../work/2026-12/2129_web-player/journal.md#film-picker-step-2-open-models-in-chrome-2136)._

Most of those props were both levels of detail of `SP_1NODE`s outside every frame (only 2.4% and 5.0% of placements ever sit in a tick's frame cone): the scenery walk kept a node's subtree within one reach of the whole camera path, under the film's widest lens (shift 3 on 406 and 28 slices, stretching every eye's reach 17 and 25 times) and along a path joined across camera cuts (62 to 84% of its length).
Each stretch between slices now uses its own lens and a cut breaks the path ([`lod.md`](../playone-exe/lod.md) section 4.1), with every Mode 13h frame compared (the runs in the journal) byte-identical; natively, with open models (`--ticks 1`, 4-core cloud container, three runs each):

| Film | Props | `world_build`, s | Resident after the scene, peak (MiB) |
|---|---|---|---|
| `ACCIDENT` | 112,402 → 47,783 | 4.26-4.47 → 1.40-1.45 | 463, 916-918 → 294-297, 755-758 |
| `BACKSTAB` | 120,284 → 26,103 | 5.93-6.32 → 1.38-1.53 | 475, 785 → 253, 578-580 |
| `INTRO` | 29,452 → 9,328 | 0.55-0.60 → 0.19 | 201-204, 410-414 → 158, 373 |
| `CTRY` | 350 → 635 | 0.019-0.021 → 0.033-0.034 | 131-132, 347-348 → 135, 351-352 |

CTRY gains props because the frame bound now allows for a 32:9 window rather than the 1.6:1 raster.
Indexing the terrain in a 128 m plan grid (#2460) then cut `world_build` again, the cover test on each prop triangle's corners having scanned every terrain triangle: `INTRO` 0.20-0.22 → 0.084-0.085 s, `CTRY` 0.027-0.030 → 0.013 s, `ACCIDENT` 1.33-1.34 → 0.75-0.77 s and `BACKSTAB` 1.23 → 0.64-0.65 s on open models; the world mesh compared identical on `INTRO` and `CTRY`, and six sampled frames of each of the four.
The browser load was not measured again.
The modern look's factor 32 then still placed 116,000 props on `INTRO` and `BALLOON` and 128,000 to 139,000 on `LOCATION`, `ACCIDENT` and `BACKSTAB`; capping it at the fog's end ([`lod.md`](../playone-exe/lod.md) section 4.6) cut `BALLOON` to 73,889 (`world_build` 1.89 → 1.15-1.21 s, peak 853 → 773 MiB) and `INTRO` to 101,811, but left the other three unchanged, since every `SP_1NODE` their walk visits is within 7.4 km of their camera paths.
Building each placement's mesh once (#2504: gate chains hashed once, each model's flatness taken once, each mesh's triangles placed and classified once, flat props found through plan grids) then cut `world_build` at that detail, the world build's digests matching on `CTRY`, `INTRO`, `LOCATION`, `ACCIDENT` and `BACKSTAB`: `LOCATION` 4.22-4.68 → 3.02-3.09 s, `ACCIDENT` 4.11-4.35 → 3.52-3.68 s, `BACKSTAB` 4.21-4.45 → 3.71-3.84 s, `INTRO` 1.35-1.45 → 1.10-1.18 s, while `CTRY`'s ranges overlap (0.35-0.40 → 0.32-0.37 s) (Callgrind: `CTRY` −22%, `INTRO` −31% of the build's instructions); what was left on `INTRO`, before #3253, was led by `height_on` over stacked flat props (19%), the scenery walk (12%), `reaches_a_pixel` (10%), hashing (9%) and `with_cover` (8%).
_Source: [Long films' prop count bounded (#2447)](../../work/2026-12/2129_web-player/journal.md#long-films-prop-count-bounded-2447); [The terrain indexed for prop placement (#2460)](../../work/2026-12/2129_web-player/journal.md#the-terrain-indexed-for-prop-placement-2460); [The scenery detail capped at the fog's end (#2458)](../../work/2026-12/2129_web-player/journal.md#the-scenery-detail-capped-at-the-fogs-end-2458); [Each placement's mesh built once (#2504)](../../work/2026-12/2129_web-player/journal.md#each-placements-mesh-built-once-2504)._

Cutting the camera path into boxed runs (#3253) for the sub-pixel cull, which had measured each prop against every segment of it, and for the distance-cut test, which had measured it against every eye, then cut the median `world_build` on `ACCIDENT` from 795 to 474 ms and on `BACKSTAB` from 870 to 463 ms (five runs each, classic detail, natively in one 4-core cloud container), with equal vertex and index counts and an identical first frame.
_Source: [The sub-pixel cull skips far stretches of the path (#3253)](../../work/2026-12/3252_load-times/journal.md#2026-12-23-the-sub-pixel-cull-skips-far-stretches-of-the-path-3253)._

With every file and shader cached, the published player on one AMD RDNA 2 laptop GPU showed a moving frame of `747` 0.85 s after navigation and of `ACCIDENT` 2.6 s after (two loads each, before #3253): the fit, encode and decode of the open models took 0.6 and 0.8 s of that and the film's own load 0.17 and 1.6 s.
`[Bounded Observation]`, one laptop, Chromium 156.
_Source: [Where a cached load goes (#3252)](../../work/2026-12/3252_load-times/journal.md#2026-12-23-where-a-cached-load-goes)._

The player now keeps the fitted models between visits ([ADR 0078](../../docs/adr/0078-the-web-player-keeps-the-fitted-open-models-between-visits.md)): on a return visit to `747` they are on the page a median 169 ms after its script starts, against 777 ms fitted again, and the film is loaded after 361 ms, against 962 ms.
`[Bounded Observation]`, one film, four runs a build, headless Chromium on a software GPU in one cloud container.
_Source: [The fitted models kept between visits (#3254)](../../work/2026-12/3252_load-times/journal.md#2026-12-23-the-fitted-models-kept-between-visits-3254)._

On one AMD RDNA 2 laptop GPU, everything cached, the kept models brought the first moving frame of `747` from a median 1.66 to 1.20 s after navigation and of `ACCIDENT` from 3.47 to 2.42 s (four and three visits each way); `ACCIDENT`'s own load was 1.3 to 2.6 s, its WebGPU calls under 0.1 s in the three loads where they were timed (1.3 to 2.0 s).
The laptop ran slower than for the 0.85 and 2.6 s above (one fit of `747` took 676 to 916 ms, against 446), so the two sets do not compare.
`[Bounded Observation]`, one laptop, two films.
_Source: [A return visit on the laptop, and what is left](../../work/2026-12/3252_load-times/journal.md#2026-12-23-a-return-visit-on-the-laptop-and-what-is-left)._

A long film's own load repeated work for each placed prop that depends only on its shared mesh, and for each actor pose it had already seen (#3294).
The world's extent and each node's bounds now take one box per shared mesh (the extent's radius still reads a node's vertices where its box reaches past the radius so far), a gated, unsnapped prop of the shared decode is no longer classified again at a height where its mesh laid no triangle flat, the outline's edge map and the scenery walk's path set no longer hash with SipHash, and an actor's lowest point poses its vertices once per distinct matrix row.
Together these took the median first scene load plus outline plan from 1.96 to 1.16 s on `ACCIDENT` and from 1.73 to 1.27 s on `BACKSTAB` (five rounds each, release wasm under Node on one 4-core cloud container, with no graphics work; an earlier run on an older `main` gave 1.79 to 1.14 s and 1.64 to 1.22 s), and the 30 whole-film worlds compared natively were identical.
`[Bounded Observation]`, two films timed; not measured in a browser or on a hardware GPU.
_Source: [2026-12-24: A long film's own load cut (#3294)](../../work/2026-12/3294_long-film-load/journal.md#2026-12-24-a-long-films-own-load-cut-3294)._

A film named in the address (`?film=`) downloads beside the player, with the wasm and the open models, and no other film plays before it: on a first visit at 20 Mbit/s `747` moved a median 3.3 s after navigation, against 6.9 s when it waited for the player and the demo film.
`[Bounded Observation]`, one film, four runs a build, headless Chromium on a software GPU in one cloud container, which spends seconds on the demo film's first frame.
_Source: [A film link downloads its film beside the player (#3255)](../../work/2026-12/3252_load-times/journal.md#2026-12-23-a-film-link-downloads-its-film-beside-the-player-3255)._

On lavapipe the open models reach the page 2.1 to 5.5 s after navigation, though the worker is done after 1.1 to 1.8 s in all but one load: its start, the module's instantiation and the zip's fetch take under 0.1 s, the fit 0.86 to 1.32 s and the encode about 0.08 s, and its reply then waits 0.7 to 3.6 s for the page's thread.
A trace of one load shows that thread blocked in synchronous calls to the GPU process (`GpuChannel::CreateCommandBuffer` at the first animation frame, and a `LayerTreeHost` teardown's `Finish`) while the GPU process builds the film's 13 render pipelines (about 1.9 s on lavapipe) and then submits its first frame (1.6 to 1.9 s).
A message posted to the worker before it starts is forwarded by the page's thread, so the same block can also hold the worker's request, by 2.3 s in one load.
Each stage is in `window.playerStats` as `<stage>At`, ms since navigation.
On one AMD RDNA 2 laptop GPU (three cold loads, three warm) the wait is gone in four loads of six and 0.3 to 1.0 s in the other two (cold), so the open models reach the page 0.96 to 2.4 s after navigation, the worker's 0.75 to 0.81 s fit being most of it except in the two cold loads that waited.
`[Bounded Observation]`, headless Chromium 158 on lavapipe and Chrome 158 on that one laptop.
_Source: [The open models' 3.3 s wait traced (#2445)](../../work/2026-12/2129_web-player/journal.md#the-open-models-33-s-wait-traced-2445)._

The kit island places 1,504 shape ids (660 near, 856 far); 1,357 of the 2,286 generator rows are among them (614 near), using 430 of the 766 generator names, so a fit of the island's rows first would fit about 60% of the generator rows before the first film.
_Source: [The open models' 3.3 s wait traced (#2445)](../../work/2026-12/2129_web-player/journal.md#the-open-models-33-s-wait-traced-2445)._

A Modern world can also be built for one detail window (whole shots, merged to at least 500 ticks) and swapped in between frames (`--detail-window`, #2494).
As first built it differed from the film-wide world on screen until three culls were taken over the whole film rather than the window: the fog's reach, what a node's own split distance keeps, and the sub-pixel cull.
The last matters most: each prop it drops is under a pixel from the window's cameras, yet together they were a far forest (8,322 pixels of one 640x480 still on `ACCIDENT`).
With all three, on the branch merged with `main` a63d85c, 3,880 sampled stills of `CTRY`, `INTRO`, `ACCIDENT` and `BACKSTAB` on open models and of `CTRY.ALL` and `INTRO.ALL`, with and without sun shadows, compared identical to the film-wide ones.
Natively on lavapipe, measured before that merge, `ACCIDENT` then has 32 windows of at most 400 MiB planned and `BACKSTAB` 73 of at most 207 MiB, each taking a median 1.5 and 1.8 s to build and plan (95th percentile 2.7 and 3.6 s), with the swap and the ground impacts it drops another 105 and 127 ms.
So on long films the build belongs off the page's thread, and the impacts must survive a swap to keep a 100 ms long-task cap.
`[Bounded Observation]`, one 4-core cloud container, sampled stills.
_Source: [2026-12-22: Detail windows proved natively (#2494)](../../work/2026-12/2129_web-player/journal.md#2026-12-22-detail-windows-proved-natively-2494)._

In headless Chromium 159 on a software GPU (SwiftShader), `ACCIDENT` and `BACKSTAB` as scripts on the open models show a moving classic picture 2.0 to 2.8 s after the load call, and a moving Modern one 11.9 to 16.1 s after the Look change, in one task on the page's thread; the page's wasm heap goes from 389-428 MiB to 1.5-1.8 GiB.
Loading Modern's world at classic detail first (`?detail=dev`) brings that to 7.3 to 9.5 s and 627-642 MiB.
The scene then builds in 2.0 to 2.9 s, and most of the rest is opening the Modern renderer (5.7 to 6.4 s, one probed run a film), where a profile of one `ACCIDENT` switch shows the page waiting in the `writeBuffer` calls that upload the shapes; that the software GPU is compiling the pipelines meanwhile is a `[Hypothesis]`.
On the page's thread a window takes 2.6 and 3.7 s to build and plan at the median (4.8 and 6.3 s at the 95th percentile) and building one after another takes the heap to about 3 GiB, so the build belongs in a worker.
A worker hands the page at least the window's vertex and index arrays, 62 to 76% of its plan in the six windows measured, up to 299 MiB and 186 ms to copy in.
`[Bounded Observation]`, one 4-core cloud container, headless Chromium 159; no hardware GPU.
_Source: [2026-12-22: Detail windows in the browser (#2494)](../../work/2026-12/2129_web-player/journal.md#2026-12-22-detail-windows-in-the-browser-baseline-and-one-prototype-swap-2494)._

On an RTX 4070 laptop (headed Chrome 159, one profiled switch a film) the `?detail=dev` switch took 6.0 s on `ACCIDENT` and 5.1 s on `BACKSTAB`: 3.1 and 2.9 s opening the Modern renderer and 2.8 and 2.1 s rebuilding the scene.
In both traces about 99% of the page's `WaitForToken` time (2.8 and 2.7 s) falls inside the GPU process's `APICreateRenderPipeline` events (33 calls, D3D12 shader compiles): the page's uploads wait behind the compiles.
A look or quality change under `?detail=dev` now redraws the resident classic world rather than building it again (#3158), with 9 of 9 compared frames (`ACCIDENT`, two Modern switches and one Classic) identical on SwiftShader.
`[Bounded Observation]`, one laptop, one run a film.
_Source: [2026-12-23: The switch profiled, and the scene kept (#3158)](../../work/2026-12/2129_web-player/journal.md#2026-12-23-the-switch-profiled-and-the-scene-kept-3158)._

The `?detail=dev` player can build and plan a window in a worker and install it on the page: `ACCIDENT`'s window 1 drew byte-identical canvas shots to the page-thread build at five paused ticks.
That window crosses as 72.3 MB of vertex, index and outline words and 43.8 MB of `postcard` tables; over two builds the page paid 69-85 ms to decode, 2 ms to install and 89-132 ms for the ground impacts, the first frame after the swap not measured.
The three run in one call, so the page's task was at least 176 and 203 ms, over a 100 ms task in both builds.
`[Bounded Observation]`, one window of one film, headless Chromium 159 on SwiftShader; no hardware GPU.
_Source: [2026-12-23: A window built in a worker and installed on the page (#3158)](../../work/2026-12/2129_web-player/journal.md#2026-12-23-a-window-built-in-a-worker-and-installed-on-the-page-3158)._

Under `?detail=stream` the player swaps windows in itself ([ADR 0077](../../docs/adr/0077-the-web-players-modern-world-streams-by-shot.md)).
On `ACCIDENT` it installed windows 2 and 3 once the clock passed their cuts, and a paused seek out of an installed window put the classic world back.
`[Bounded Observation]`, one film, headless Chromium on SwiftShader, no hardware GPU.
_Source: [2026-12-23: Windows swapped in as the film plays (#3158)](../../work/2026-12/2129_web-player/journal.md#2026-12-23-windows-swapped-in-as-the-film-plays-3158)._

A swap no longer reads the whole film again for the impacts: their motions, read off the timeline and the actors' shape extents with no terrain, are kept, and only the new ground is asked under each.
On SwiftShader the two swapping frames of one `ACCIDENT` run then spent nearly all their time, between them, uploading the new world's instance arena (`WorldInstances::partition`, 4.5 of 4.6 s under the profiler); that says little about a hardware GPU.
`[Bounded Observation]`, one film, one run, headless Chromium 159 on SwiftShader.
_Source: [2026-12-23: Impact motions kept across a swap, and the swap frame profiled (#3158)](../../work/2026-12/2129_web-player/journal.md#2026-12-23-impact-motions-kept-across-a-swap-and-the-swap-frame-profiled-3158)._

The window worker loads the film with no world of its own (`WorldFrom::Nothing`, #3191), which took its first load from 2.5 to 0.46 s on `ACCIDENT` and from 2.7 to 0.67 s on `BACKSTAB`, one load each, with windows 1, 6 and 9 of both films byte-identical to `main`'s.
Wasm memory never shrinks, so the page ends a worker whose reply says its heap is over 768 MiB, as `ACCIDENT`'s window 6 does (1265 MiB, against 1564 without the change).
`[Bounded Observation]`, one 4-core cloud container, headless Chromium on SwiftShader; no hardware GPU.
_Source: [2026-12-23: The window worker loaded without a world, and bounded (#3191)](../../work/2026-12/2129_web-player/journal.md#2026-12-23-the-window-worker-loaded-without-a-world-and-bounded-3191)._

On an RTX 4070 laptop (headed Chrome 159, `ACCIDENT` and `BACKSTAB` on the open models, three contexts run cold then warm) the stream has a moving Modern picture 4.2 to 7.2 s after the Look change, against 12.2 to 16.3 s for the default and 1.7 to 1.9 s for the classic load.
The page's wasm heap is 2.1 to 3.1 times the classic load's (default 3.6 to 3.9), and frames that swapped the world spent at most 88 ms in JavaScript.
The one task over 100 ms, the page taking a built window from the worker (151-271 ms on `ACCIDENT`), is gone now that the copy and the two decodes are separate tasks.
So #3158's 100 ms cap held in these runs (`BACKSTAB` measured before the split), and its load and heap bars were not met in them.
The stream's p95 frame interval was longer than the default's (12 to 25 ms against 6), for a reason not yet known; the stream played 120 s and the default 10 s, so they cover different stretches of film.
`[Bounded Observation]`, one laptop, two films.
_Source: [2026-12-23: The bars measured on an RTX 4070, and a window read over three tasks (#3158)](../../work/2026-12/2129_web-player/journal.md#2026-12-23-the-bars-measured-on-an-rtx-4070-and-a-window-read-over-three-tasks-3158)._

While Classic plays the player now makes Modern's pipelines one a frame and holds them.
On SwiftShader a switch 90 s after the load took 7.0 and 6.6 s to the GPU's last work, against 10.5 and 13.0 s for a build without the preparation.
A switch made as soon as the film loaded was not consistently faster or slower than that control.
The hardware figures are below.
`[Bounded Observation]`, the kit film, two runs each, headless Chromium 159 on SwiftShader.
_Source: [2026-12-23: Modern's pipelines compiled while Classic plays (#3158)](../../work/2026-12/2129_web-player/journal.md#2026-12-23-moderns-pipelines-compiled-while-classic-plays-3158)._

A streamed window's plan is capped at 125 MiB: a larger one is built again at scenery detail 16, 8, 4 or 2 (#3192).
Over 20 seeks (twice each of ten windows a film, seven of them over the cap) the page's wasm heap reached 1.95 times the classic load's on `ACCIDENT` and 1.69 times on `BACKSTAB`.
The window sought was in within 25 s on only 6 of 20 seeks on `ACCIDENT`, never window 6, and 10 of 20 on `BACKSTAB`, so the figures cover what installed, and `ACCIDENT`'s heap was still growing over its last 10 seeks (801 to 915 MiB).
`[Bounded Observation]`, one run a film, headless Chromium on SwiftShader; no hardware GPU.
_Source: [2026-12-23: A detail window capped at 125 MiB (#3192)](../../work/2026-12/2129_web-player/journal.md#2026-12-23-a-detail-window-capped-at-125-mib-3192)._

On an RTX 4070 laptop (headed Chrome 159, `ACCIDENT` and `BACKSTAB` on the open models, six runs a film) the build with the preparation switched in a median 11.7 and 9.3 s, against 15.3 and 13.3 s for an older `main` without it.
Its Classic frames over 50 ms summed to 5.0 to 6.8 s after the load, against 1.2 to 1.3 s.
The older build also lacks other changes, and its wait before the switch was about 5 s shorter.
In the same session the worker's heap after a 120 s stream was 666 and 435 MiB (`ACCIDENT` peaked at 1205 before a restart), and one load each took 752 and 691 ms, against 1882 and 2009 ms (#3191).
With the window cap (#3192) the streamed page's wasm heap was 2.11 to 2.43 times classic's on `ACCIDENT`, over the bar of 2 (3.34 to 3.47 without the cap), and 1.73 to 1.88 on `BACKSTAB`.
Play under the stream had no task over 100 ms, but twenty seeks on `ACCIDENT` had seven of 104 to 135 ms.
`[Bounded Observation]`, one laptop, two films.
_Source: [2026-12-23: The preparation, the bounded worker and the window cap on an RTX 4070 (#3158, #3191, #3192)](../../work/2026-12/2129_web-player/journal.md#2026-12-23-the-preparation-the-bounded-worker-and-the-window-cap-on-an-rtx-4070-3158-3191-3192)._

Most of one profiled `ACCIDENT` switch to Modern under `?detail=stream` was the wasm heap growing 64 KiB at a time: 1829 of 2352 ms.
Reserving half the heap's size in one step before the first switch brought Modern moving from a median 2283 to 424 ms on `ACCIDENT` and 1299 to 326 ms on `BACKSTAB`, in all twelve runs within the classic load plus 10%.
The switch is still one task of 248 to 678 ms, which #3158's 100 ms cap, counted once Modern is moving, does not cover; no `stream` run had a task over 100 ms in its 20 s of play, and of one `seeks` run a build on `ACCIDENT` the fix's had none and `main`'s had 18, of 101 to 204 ms.
`[Bounded Observation]`, one RTX 4070 laptop, headed Chrome 159, two films, six runs a film and build.
_Source: [2026-12-24: The switch's wait was the wasm heap growing (#3158)](../../work/2026-12/2129_web-player/journal.md#2026-12-24-the-switchs-wait-was-the-wasm-heap-growing-3158)._

On the same kind of laptop and `main` 2d25ee6df (2026-12-25) the page's wasm heap under `?detail=stream` was 1.85 to 2.16 times the classic load's on `ACCIDENT`, over the bar of 2 in 5 of 6 `stream` runs, and at most 1.83 times on `BACKSTAB`.
A 100 MiB window cap still gave up to 2.16 times on `ACCIDENT`, and its window 6 then fit at no detail.
At 125 MiB, Modern was moving within the classic load plus 10% in every run, the switch was still one task (367 to 975 ms on `ACCIDENT`, 263 to 364 ms on `BACKSTAB`), no task after that was over 100 ms, and no window was late in 120 s of play.
The maintainer accepted up to 2.2 times on `ACCIDENT`; the cap stays at 125 MiB and the stream stays opt-in.
`[Bounded Observation]`, one laptop, headed Chrome 159, two films.
_Source: [2026-12-25: The streaming bars re-measured on an RTX 4070, and ACCIDENT's heap accepted (#3158, #3192)](../../work/2026-12/2129_web-player/journal.md#2026-12-25-the-streaming-bars-re-measured-on-an-rtx-4070-and-accidents-heap-accepted-3158-3192)._

## 6. Built at load time, against decoded

The 134 trees `stunt-gen`'s `tree` recipe builds from `[[recipe]]` rows (#2449) load about as fast natively, in this container, as sand3d's 134 tree GLBs decode, and faster in wasm:

| Pack order | Native ms | wasm (Node 22.23) ms |
|---|---|---|
| an empty table (every prop a wireframe) | 140.7 | 199.9 |
| `parts` (134 trees built) | 165.4 | 230.6 |
| `sandtree` (sand3d's 134 tree GLBs decoded) | 165.9 | 249.8 |

So the trees cost 24.7 ms built against 25.2 ms decoded natively, a gap one best-of-7 run each does not resolve, and 30.7 ms against 49.9 ms as wasm, net of the wireframes they replace and including each prop's fit.
Built in release, a tree takes about 20-50 ns per triangle to make its solids and about 110-180 ns per triangle once its corner normals, colours and box are done (two runs of `stunt-gen`'s ignored `ns_per_tri` test, each species at its triangle cap and below).
The recipe adds 85 KB to the wasm module (28.5 KB gzipped); its 134 rows take 1.9 KB deflated, against 554 KB for the sand3d rows and GLBs they replace.
`parts` (now `stunt-gen`) is first in the default order and the sand3d tree rows and GLBs are deleted (#2507); the measurement above stays as taken.
_Source: [#2449 spike](../../work/2026-12/2449_rust-parts-spike/README.md), at `1c093e9`._

## Ruled out

- Fitting at run time on the page's own thread within 1 s, as #2190's 0.4 s suggested: the load has grown since, and the wasm load under Node stays over the plan's 1 s ([journal](../../work/2026-12/2129_web-player/journal.md#phase-1-the-open-model-load-in-wasm-2135)).
- The worker's start and the wasm module's instantiation as the cause of the page's wait for the open models: together about 30 ms in Chromium ([journal](../../work/2026-12/2129_web-player/journal.md#the-open-models-33-s-wait-traced-2445)).
- Culling a detail window's props under a pixel against the window's own cameras: each is, but a far forest of them vanishes ([journal](../../work/2026-12/2129_web-player/journal.md#2026-12-22-detail-windows-proved-natively-2494)).
- Building the wasm with SIMD (`+simd128`) to cut a long film's own load: no gain resolved over three runs each ([journal](../../work/2026-12/3294_long-film-load/journal.md#2026-12-24-a-long-films-own-load-cut-3294)).
- Comparing the snap's cached palette as bytes: no gain ([journal](../../work/2026-12/2129_web-player/journal.md#phase-1-the-open-model-load-in-wasm-2135)).

## Open questions

1. What holds the page's thread, and so the worker's reply, for up to 1.4 s starting about 1 s after navigation in two of three cold loads on a hardware GPU; not traced.
2. Whether building the render pipelines off the page's critical path (`createRenderPipelineAsync`, or opening the renderer after the reply) removes the wait on lavapipe.
3. How much of the build time a detail window pays to cull against the whole film the boxed camera path (#3253) recovers: measured at classic detail only.
