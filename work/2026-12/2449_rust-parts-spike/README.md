---
title: "spike(open-models): Rust parts crate and a species-driven tree template, against the sand3d bake"
started: 2026-12-11
issue: 2449
outcome: "Spike landed (PR 2466): 134 trees built from Rust parts grade 131 ok / 3 unsure / 0 wrong and load in about the same time natively and 38% less time in wasm than sand3d's GLBs; the go/no-go for porting car, house, tower and boat is the owner's on #2449."
---

# spike(open-models): Rust parts crate and a species-driven tree template, against the sand3d bake

Should the sand3d templates (car, house, tower, boat) move to Rust generators built at load time?
This spike builds the trimmed API of the [plan comment](https://github.com/neilsh/stunt-reel/issues/2449#issuecomment-7630455024) (§ 0) with the owner's seven decisions as recommended ([decisions](https://github.com/neilsh/stunt-reel/issues/2449#issuecomment-7633331301)), and one template, `tree`, for the 134 ids the sand3d tree family covers.

## What landed

- **`crates/stunt-gen`**, above `stunt-core`, pure and file-free: `solid` (ringed, icosahedral and fine balls, prisms and pyramids, a capped tube, two-sided leaf strips, `fit`, `yaw`, `lumpy`), `model` (parts settled into the box at its true size, metres, `y` up; corner normals after the stretch; `Look::Canopy` leans leaf normals to the crown's dome and darkens corners low and inside), `rng` (`mix` as `parts/style.py`, named streams), `template` (`Template`, `build_row`, `check_row`, `budget`, `#rrggbb`).
- **`tree`**: species `round`, `pine`, `poplar`, `clump`, `palm`; a row gives `leaf`, `bark`, optional `pot`, `trunk` (bare share of the height) and `lobes`; the template spends the budget on lobe count first, then finer balls for the biggest.
- **`data/open/packs/parts.toml`**: 134 `[[template]]` rows drafted by [`draft_rows.py`](draft_rows.py) from `assets/packs/sand3d/rows/tree.toml` (species from each row's comment, colours from its pieces, trunk share from its lowest leaf piece, lobes from its ball, tier or frond count, capped). Not in the default pack order.
- **Loader**: `[[template]]` rows in any table pack (ADR 0069, amended); the budget comes from `shapes.csv` at load; colours snap and recolour as `load_glb`'s.
- **Gates**: `packs/parts_gates.rs` mirrors the sand3d gates (box fill at stretch one, ground, budget, palette bar, the 1.6 M triangle cap, and a determinism check).

## Evidence for the go/no-go

### Likeness (Opus grades, never Sonnet)

Sheets of game | sand3d | parts, top, side and front, 8 ids each, are in the project files under `2449-parts-tree/` (`sheets/`, `sheets-2/`, `sheets-3/`, `sheets-4/`), with every grade file.

| Pass | ok | unsure | wrong-look | What changed after it |
|---|---|---|---|---|
| 1 (all 134) | 124 | 2 | 8 | clumps: no lumps on 16-triangle balls (they became shards), turned instead; palm fronds level, trunk thicker; pine skirts wider; planter `pot`; no trunk at `trunk = 0`; light olives start 12% darker |
| 2 (all 134) | 128 | 3 | 3 | the three far clumps whose sand3d rows stand a floating crown on a trunk drafted as `round` |
| 3 (7 ids) and 4 (25 low crowns, after letting a crown with under 15% bare trunk reach down) | | | | |
| **Standing** | **131** | **3** | **0** | |

The three unsure: `0x0365` and `0x0753` (crown read as squatter than the game's egg; sand3d's is too), `0x0512` (a far shape whose game crown floats over a bare floor, so its box is taller than the crown; sand3d has the same shape).
In their per-sheet notes the graders judged the parts crowns better than sand3d's on most sheets (their judgement, not a metric) (one coherent crown in the game's olive family, where sand3d's many-ball crowns read as gappy hexagon stacks with vivid off-palette greens); sand3d stays closer on the game's pine tiers and the branchy poplars.

### Far (decision 5: a smaller budget on the sheet, no load-time LOD)

`sheets-far/` in the same project folder shows game | parts at the near budget | parts at a sixteenth of it (floor 60), all 134 ids, rendered from a scratch build that divides the budget at the loader.
At 60-125 triangles a crown keeps its outline and colour as a few large balls, pines keep their tiers and palms their fronds; a far tree reads as the same kind of tree, coarser.
They were looked at, not graded.

### Load (bench in [`load-bench/`](load-bench/))

`load_open_models` on a deflated zip of `data/open` and `assets/packs` (23 MB) under one pack order at a time, best of 7, 4-core cloud container, at this branch:

| Order | Native ms | wasm (Node 22.23) ms | Triangles drawn |
|---|---|---|---|
| `none` (an empty table: every prop a wireframe) | 140.7 | 199.9 | 343,440 |
| `parts` (134 trees built) | 165.4 | 230.6 | 361,170 |
| `sandtree` (sand3d's 134 tree GLBs decoded) | 165.9 | 249.8 | 362,176 |
| default | 305.7 | 420.3 | 567,918 |
| `parts` first, then the default | 293.9 | 409.9 | 566,912 |

So the 134 trees cost about the same natively (24.7 ms built against 25.2 ms decoded; one best-of-7 run each, so the 0.5 ms gap is not resolved) and 38% less in wasm (30.7 ms against 49.9 ms).
Both are net of the wireframes they replace and include each prop's fit.

Per triangle (`cargo test --release -p stunt-gen -- --ignored ns_per_tri --nocapture`, every species at budgets 60, 200, 980 and 2,000, where each species stops at its own triangle cap): about 20-50 ns to make the solids, about 110-180 ns once normals, colours and the box are done, over two runs.

### Sizes

- wasm: the bench module grows from 2,283,883 to 2,369,357 bytes (+85 KB; +28.5 KB gzipped), measured against the same bench on `origin/main`.
- Data: `parts.toml` is 19.6 KB (1.9 KB deflated) for 134 rows; the sand3d tree rows are 165 KB (20 KB deflated) and their 134 GLBs 2.1 MB (534 KB deflated).

## Findings

The load figures are in [`open-model-load.md`](../../../research/render-perf/open-model-load.md#6-built-at-load-time-against-decoded) § 6 and the two palette and ball findings in the [template guide](https://github.com/neilsh/stunt-reel/blob/d98f9a82af8accb169c7e42ec9c6b729cf41baf0/docs/howto/write-a-sand3d-family-template.md#11-gotchas)'s gotchas.

- A 16-triangle ringed ball cannot take lumps: pushing its 10 corners out makes shards. Turning each instead keeps neighbouring lobes from lining up into a square plan.
- A light olive (luma over 120) snaps to a vivid grass green once darkened by the canopy shading, as sand3d found; drafting it 12% darker keeps it in family.
- Far shapes whose crown floats over a bare floor (#2406) read better as a small round tree than as bushes on the ground.

## Recipes

- Sheets: build `stuntreel` with `parts` first in `PackOrder::DEFAULT` (a scratch edit; `--packs` is #2402), run `shape-views --open-models` beside a default build and one without `--open-models`, then compose the three columns.
- Bench: `python3 work/2026-12/2449_rust-parts-spike/load-bench/make_zip.py /tmp/bench.zip` from the root, then in `load-bench/` `cargo build --release` and `--lib --target wasm32-unknown-unknown`, `native /tmp/bench.zip`, `node run.mjs <pbench.wasm> /tmp/bench.zip`.
- Rows: `mise exec -- uv run python work/2026-12/2449_rust-parts-spike/draft_rows.py`.
