# The web player fits open models in a worker

## Status

accepted 2026-12-10 (proposed the same day) for [#2369](https://github.com/neilsh/stunt-reel/issues/2369), a step of the web player's phase 1 ([#2135](https://github.com/neilsh/stunt-reel/issues/2135)).
The owner chose the worker over a bake, a fit on the page's thread and shrinking the geometry first, in the project thread.
It replaces the bake that the [web player plan](../../work/2026-12/2129_web-player/plan.md) (D3's fallback) and #2369 call for, and amends the plan's 1 s budget for loading open models: the budget holds for the page's own thread, not for the fit.
Amended 2026-12-23 by [ADR 0078](0078-the-web-player-keeps-the-fitted-open-models-between-visits.md): the worker's bytes are kept for the next visit.

## Context

The web player draws the clean-room open models when a film has no `.ALL`, or when the visitor turns them on for a kit film (D12).
`stunt_scene::island_features::load_open_models` fits them from `data/open` and the asset packs; after #2190's and #2135's cheap fixes it took 1.2-1.7 s as wasm under Node on `2edd16d`, and 1.6-2.4 s on `a20f587`, against the plan's 1 s ([`open-model-load.md`](../../research/render-perf/open-model-load.md) § 1 and § 4).
The plan's rule was to bake the fitted models at site build and decode them in the browser.
Measured on today's tree, that bake is 176 MB, 25.7 MB gzipped, against a zip of about 2.3 MB (1.3 MB with the smoke PNGs resized) for the files the fit reads; it decodes in about 0.1 s ([`open-model-load.md`](../../research/render-perf/open-model-load.md) § 4).
The fit multiplies its inputs four to five times over, so the bytes are in the fitted geometry itself, and sharing equal meshes would save only about a fifth.

## Decision

* **The fit runs in a Web Worker.**
  The page starts a worker as soon as it loads; the worker instantiates the player's own wasm module, reads the open-assets zip into a `MemSource` (from #2491 and #2403 the base zip plus any film and order zips the page asks for, [ADR 0069](0069-open-models-draw-from-an-ordered-list-of-shape-packs.md)), runs `load_open_models`, and posts the result back.
  The page's thread keeps drawing (the kit film with its own `.ALL`, or the empty island with a loading note) and swaps the open models in when they arrive.
  Because the worker starts at page load, a visitor who drops a film or turns open models on a second or two later usually finds them ready.
* **The worker hands the models over as `postcard` bytes.**
  `OpenModels` and the `stunt-core` types it holds derive `serde` behind `stunt-core`'s `serde` feature; the worker encodes them with `postcard`, posts the buffer as a transferable (no copy), and the page decodes it in about 0.1 s.
  Both ends are the same wasm build, so the bytes are never stored and carry no version.
  `EngineOn` stays untagged in `planes.toml` and JSON, and is tagged in a binary format; `PlaneSpec` now writes every field, so the `planes.toml` writer leaves out empty markings and the default code paint itself, a rider plane's included, while JSON carries them in full.
* **The same encoding is tested against the fit.**
  A test fits the committed open models, encodes and decodes them, and checks the result equals the fit; it replaces #2369's "baked equals fitted".
* **The smoke cels travel with the models.**
  They are part of `OpenModels`, already snapped and cut to cel size, so the page gets them with the rest.
  Resizing the smoke PNGs at site build (the plan's Architecture, open-model assets) stays a separate download saving, since the worker still reads them.
* **No bake command, no baked file.**
  The CLI keeps fitting from `data/open` and the packs, as today.

## Considered options

* **Bake the fitted models at site build (the plan's rule).**
  Decodes in 0.1 s, but costs a download of about 26 MB gzipped (10 MB with `xz`, which a browser cannot decode), more than ten times the zip it replaces, and the same memory as the fit; on a 50 Mbit/s link the download alone takes about 4 s.
* **Bake a smaller form** (meshes shared, positions and normals quantized, or the inputs baked before fitting).
  Sharing saves about a fifth; quantizing might reach a few MB, but needs a mesh codec of our own and the fit's composition steps redone on load; baking the inputs (about 33 MB raw) skips the glTF parse and the snap, about 40% of the fit's instructions, and still leaves the generator meshes and the fit to run.
* **Fit on the page's thread behind a loading note.**
  The least code, but the page freezes for about 2 s each time it fits, including during playback when a visitor turns open models on.
* **Shrink the fitted geometry first** (share meshes between props by reference, instance repeated lot models).
  Would cut both the fit and the memory, but touches the renderer's world build and every prop consumer; it can follow on its own issue whichever option is chosen.

## Consequences

* The page's thread never runs the fit; its longest stall is the decode, about 0.1 s under Node (handing a transferable over was not measured), and the first frame stays at phase 0's 0.18-0.24 s ([journal](../../work/2026-12/2129_web-player/journal.md)).
* A film without an `.ALL` still waits for the fit if it is dropped before the worker is done: about 2 s after the page loads under Node, more with the zip's fetch; no browser was measured.
* The page holds the models while the worker holds its own copy until it is closed, so the worker closes once it has posted them.
* `postcard` joins `stunt-scene`'s dependencies (its size in the wasm module is in the [journal](../../work/2026-12/2129_web-player/journal.md#phase-1-the-workers-handoff-measured-2369)).
* #2369's bake command and baked file are dropped; its remaining checks are the equality test, `check-wasm`, and the page's stall measured in a browser.
