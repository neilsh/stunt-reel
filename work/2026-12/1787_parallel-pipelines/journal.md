# Journal: #1787 parallel pipeline build

## 2026-12-05: renderer_open before and after

Cloud session, 4 vCPUs, Ubuntu `mesa-vulkan-drivers` `25.2.8-0ubuntu0.24.04.5`, `--software-only`, warm Mesa shader cache.
Base `046c7dc`; new is this branch.
Each cell ran `--headless <film>.FLM --tick-range 12..=14 --look <look> --video … --report-timing` three times, base and new alternating which ran first; peak RSS is the largest child `ru_maxrss` of the cell's three runs.
`--sun-shadows` was not timed: its sun depth pipeline is built outside `RenderPipelines::build`, which this change leaves alone.

| Film | Look | Base `renderer_open` (ms) | New (ms) | Cut (median) | Peak RSS base → new |
|---|---|---|---|---|---|
| INTRO | modern | 1064, 952, 1016 | 337, 325, 363 | 679 ms | 245 → 297 MB |
| INTRO | mode13h | 520, 529, 449 | 184, 188, 182 | 336 ms | 178 → 222 MB |
| CTRY | modern | 988, 970, 976 | 330, 335, 360 | 641 ms | 244 → 296 MB |
| CTRY | mode13h | 458, 462, 464 | 189, 198, 241 | 264 ms | 177 → 221 MB |

`--out-dir` renders of `INTRO` and `CTRY` `12..=40` (Mode 13h) before and after: `frames.zst`, `layers.zst`, `palettes.zst` and `shapes.zst` byte-identical (`cmp`).

Spike timers (temporary `eprintln!`, one run, modern `INTRO`): adapter and device 43 ms, `RenderPipelines::build` 990 ms over 22 pipelines, `mode13h.wgsl` scene pipelines 40 to 110 ms each, the shader module parse 12 ms.
