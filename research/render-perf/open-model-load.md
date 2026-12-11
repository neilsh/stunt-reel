---
summary: "How long loading the open-model island takes natively and in wasm, where the time goes, which cheap fixes cut it (#2190, #2135), and what baking the fitted models would cost (#2369)."
---
# Open-Model Load Time

* **Scope**: the time `stunt_scene::island_features::load_open_models` takes to read `data/open` and the asset packs into `OpenModels`, natively and as wasm, which the web player pays before its first frame; the renderer's own world build is in [`lavapipe-render-time.md`](lavapipe-render-time.md).
* **Sources**: Callgrind profiles and timed loads in a 4-core cloud container, natively and under Node 22.23's V8, journaled in the web player's work folder (#2129).
  * **Evidence tier**: `[Bounded Observation]` throughout; each figure holds for the tree and machine its entry names.

## 1. What the load costs

On `main` at `2edd16d` the load took about 2.9 s natively and 8.6 s as wasm (14.4 s for the first load, which includes V8's tier-up).
With the cheap fixes of § 2 it takes about 0.9 s natively and, as wasm under Node, 1.7 s for the first load and about 1.2 s after.
The web player's plan bakes the fitted models when the browser load stays over 1 s after the cheap fixes; no browser was measured, but the margin is 0.7 s, and § 4 shows what such a bake costs.
_Source: [Phase 1: the open-model load in wasm (#2135)](../../work/2026-12/2129_web-player/journal.md#phase-1-the-open-model-load-in-wasm-2135)._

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
So shipping the fitted models trades the fit for a download 11 to 20 times the zip of glTF files and tables the fit reads (about 2.3 MB, or 1.3 MB with the smoke PNGs resized); [ADR 0068](../../docs/adr/0068-the-web-player-fits-open-models-in-a-worker.md) fits them in a worker instead, which hands them to the page encoded: as wasm under Node, encoding takes 0.1-0.3 s and decoding about 0.1 s.
_Source: [Phase 1: what a bake of the fitted models costs (#2369)](../../work/2026-12/2129_web-player/journal.md#phase-1-what-a-bake-of-the-fitted-models-costs-2369), [Phase 1: the worker's handoff measured (#2369)](../../work/2026-12/2129_web-player/journal.md#phase-1-the-workers-handoff-measured-2369)._

## 5. In a browser

In headless Chromium 158 the worker fits the models in about 1.1 s and the page decodes them in about 0.17 s, so the page's thread never pays the fit; the zip it fits from is 6.6 MB, over the plan's 3 MB, mostly the posed people GLBs.
A film's own load on open models is another matter: the static world it builds grows with the film, from 350 props for CTRY to 112,000 and 120,000 for the two long community films measured (`ACCIDENT`, `BACKSTAB`), which took 12 to 16 s and 1.1 to 1.5 GiB of wasm heap.
_Source: [Film picker step 2: open models in Chrome (#2136)](../../work/2026-12/2129_web-player/journal.md#film-picker-step-2-open-models-in-chrome-2136)._

## Ruled out

- Fitting at run time on the page's own thread within 1 s, as #2190's 0.4 s suggested: the load has grown since, and the wasm load under Node stays over the plan's 1 s ([journal](../../work/2026-12/2129_web-player/journal.md#phase-1-the-open-model-load-in-wasm-2135)).
- Comparing the snap's cached palette as bytes: no gain ([journal](../../work/2026-12/2129_web-player/journal.md#phase-1-the-open-model-load-in-wasm-2135)).

## Open questions

1. Whether a browser's figure differs from Node's; only Node was measured.
