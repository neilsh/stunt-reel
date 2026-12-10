---
summary: "How long loading the open-model island takes natively and in wasm, where the time goes, which cheap fixes cut it (#2190, #2135), and why the web player bakes rather than fits at run time."
---
# Open-Model Load Time

* **Scope**: the time `stunt_scene::island_features::load_open_models` takes to read `data/open` and the asset packs into `OpenModels`, natively and as wasm, which the web player pays before its first frame; the renderer's own world build is in [`lavapipe-render-time.md`](lavapipe-render-time.md).
* **Sources**: Callgrind profiles and timed loads in a 4-core cloud container, natively and under Node 22.23's V8, journaled in the web player's work folder (#2129).
  * **Evidence tier**: `[Bounded Observation]` throughout; each figure holds for the tree and machine its entry names.

## 1. What the load costs

On `main` at `2edd16d` the load took about 2.9 s natively and 8.6 s as wasm (14.4 s for the first load, which includes V8's tier-up).
With the cheap fixes of § 2 it takes about 0.9 s natively and, as wasm under Node, 1.7 s for the first load and about 1.2 s after.
The web player's plan bakes the fitted models when the browser load stays over 1 s after the cheap fixes, so it bakes; no browser was measured, but the margin is 0.7 s.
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

## Ruled out

- Fitting at run time in the browser, as #2190's 0.4 s suggested: the load has grown since, and the wasm load under Node stays over the plan's 1 s ([journal](../../work/2026-12/2129_web-player/journal.md#phase-1-the-open-model-load-in-wasm-2135)).
- Comparing the snap's cached palette as bytes: no gain ([journal](../../work/2026-12/2129_web-player/journal.md#phase-1-the-open-model-load-in-wasm-2135)).

## Open questions

1. The bake's own load time in wasm, once baked models load in the player.
2. Whether a browser's figure differs from Node's; only Node was measured.
