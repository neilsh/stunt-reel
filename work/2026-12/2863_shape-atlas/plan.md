# Shape atlas plan

The approved `## Tentative plan` comment on [#2863](https://github.com/neilsh/stunt-reel/issues/2863), as revised 2026-12-20.
What PR 1 changed from it is in this folder's [README](README.md).

## Tentative plan

Base `ae9bc24`.
Revised 2026-12-20 in place: Neil chose D1 (a) on the decision card, the community catalogue has run, and the cache, work-folder and acceptance gaps are closed.
A fresh-context review the same day replaced the #2513-dependent open-model cache key with `shape-views` geometry hashes, so the atlas no longer waits on #2513, and fixed the uncovered-id, film-frame, issue-lookup and version-lane details.

### Confirmed maintainer decisions (Neil, 2026-12-20, decision card)

- **Scope of the build**: the atlas only, PRs 1-2 below; no GLB export (D1 option a).
- **Where it's written**: the data root locally, `/mnt/project-files/atlas/` from cloud threads; no Artifact.
- **Descriptions**: derived only; no new prose field.
- **Versions**: git refs and PR heads name the lanes; no versions database.
- **First scope**: every open-model row plus uncovered ids.

### What exists

- **Pictures**: `stuntreel shape-views` draws top, side, front, back and iso views of an archive shape and writes each shape's geometry hash to `manifest.json`; with `--open-models` it swaps in each id's open model first (`swap_in_open_models`), so the hash is the open model's, and an id with neither a `props/` row nor a `shapes.csv` box keeps its game geometry.
  It has no hash-only mode: a hash costs a render.
  `mise run prop-sheet` sets each open-model row beside its game shape (`--packs`); `blind-sheet` shuffles them for graders; `open-compare` draws game-vs-ours film frames at one catalogued frame per shape (`pick_frames`: the film showing it whole, then biggest); `shape-diff` runs `shape-views` once per `DBG_*` value and draws only the shapes whose hash differs between values.
- **Facts per id**: `data/open/shapes.csv`, the row in `data/open/props/<group>.toml`, `island-shapes.csv` and `film-shapes.csv` in `work/2026-12/1928_playone-island-models/`, `data/films/catalogue.csv`, and `work/2026-12/2272_open-model-audit/findings.csv`.
- **Descriptions**: recipe `//!` and kind `///` comments in `crates/stunt-gen/src/recipes/` (e.g. `bridge.rs`), work folders, issue and PR bodies.
- **Shape catalogue**: `mise run shape-catalog` writes `<data root>/catalog/shapes/`; the community run has now been done (`--frame-step 5 --films community` at `b022860`, 397 films, 0 failures), copied to `/mnt/project-files/catalog-community-2026-12-19/` with `films/<slug>/shapes.json` per film.
  A pinned copy waits on #2715 (still `status:needs-plan`).

### PR 1: atlas, current state (medium)

Starts with `mise run work -- new shape-atlas --issue 2863` (AGENTS.md: a plan of two or more PRs gets a work folder); the folder carries this plan as `plan.md` (its commit carries a `Fresh-review:` trailer), the handoff and, in PR 2, the outcome.
New `python/scripts/shape_atlas.py` and `[tasks.shape-atlas]`:
`mise run shape-atlas -- (--ids 0x..,.. | --group G,.. | --all) [--packs P,..] [--films N] [--catalog DIR] [--out DIR] [--redraw]`, default out `<data root>/catalog/atlas/` (cloud threads pass `--out /mnt/project-files/atlas/`).
`--all` is the confirmed first scope: every id `prop_sheet.mapped_cells` maps over `DEFAULT_PACKS`, plus every other shape in the archive.

- `index.html`: one filterable row per shape (id, group, generator, family, films, island placements, audit verdict, open issue) with game and ours thumbnails.
- `<id>.html` plus one card PNG per shape (so Claude reads the same page Neil does): lanes side by side in the five `shape-views` views (game, current open model, each pack covering the id, drawn with `--packs <that pack>`); then the top N film frames (`--films`, default 3) game beside ours: a new top-N picker over the same catalogue fields `pick_frames` reads (whole first, then pixels), rendered through `open_compare`'s `render_films`; then derived text: the row, recipe and kind doc comments (a small scanner), the CSV and census figures, the audit line, issues and PRs naming the id, and the game's name when the local catalogue has it.
- **Uncovered ids**: the label comes from the mapping, not the picture: an id with no `props/` row shows its ours lane labelled `box` (the `shapes.csv` catch-all) or `no open model`, never as an open model, since `shape-views --open-models` draws it as the game shape.
- **Catalogue**: reads `<data root>/catalog/shapes/` (vault plus `films/*/shapes.json`) or `--catalog DIR` when present; a shape it does not list shows "not on screen in catalogued films".
  No pinned copy is required (#2715).
- **Issues and PRs**: one listing of issue and PR bodies per run, cached under `--out` and matched locally against each id's hex spellings, not one `gh` search per id (about 2,400 ids under `--all` would hit the search rate limit).
- **Cache**: a new `shape-views --hash-only` writes `manifest.json` (geometry hashes, and with `--open-models` a hash of the island palette the open models snap to) without opening a renderer.
  The game lane is keyed by its geometry hash; each open-model lane by its pack, its `--open-models` geometry hash and the palette hash; film frames by film, tick and the shape's two lane keys; all with the views and tile size.
  A key that matches the last run's skips the draw.
  This needs no #2513 dependency map: that map selects ids changed between two revisions, while a lane key needs only the assembled model.
  Changes the hash does not see (renderer code, textures, other shapes in a film frame) need `--redraw`.

### PR 2: version lanes (light)

`--ref REF ..` and `--pr N ..` (fetched as `pull/N/head`) add lanes; each commit builds `stuntreel` once in a worktree under `.agents/worktrees/` (`managing-worktrees` rules), reuses that binary for every id, and runs it with the worktree as the working directory, since `shape-views` finds `data/open` from the working directory first and would otherwise draw the current tree's models.
Lane keys add the commit SHA.
Writes the work folder's `outcome`.

### Constraints

- Local-only output: the pages hold renders of game shapes and, locally, game shape names; neither is committed nor served on the public site (`NOTICE.md`, game-derived data).
  The generator and its tests are committed; its output never is.
- No new 3D viewer and no web-player shape mode: Claude cannot orbit, and the in-film case is #2249's.

### Requirements

- [ ] `mise run shape-atlas` writes `index.html`, one `<id>.html` and one card PNG per requested id, outside the repository by default.
- [ ] Each page shows game, current and pack lanes in five views, up to N film frames, and the derived text listed above; an uncatalogued shape says "not on screen in catalogued films"; an id with no `props/` row is labelled `box` or `no open model`.
- [ ] `shape-views --hash-only` writes the manifest's hashes without a renderer and matches the hashes of a drawing run (Rust test on a synthetic archive).
- [ ] A rerun with nothing changed redraws nothing; a changed game hash redraws only that game lane and its frames; a changed open-model hash redraws only that open-model lane and its frames; `--redraw` redraws everything.
- [ ] A missing catalogue, audit, local name or `gh` listing degrades to a note, not a failure.
- [ ] PR 2: a `--ref`/`--pr` lane builds once per commit, reuses it, and draws that commit's `data/open` (test: a synthetic two-commit repo whose rows differ).
- [ ] Tests (`tests/test_shape_atlas.py`) run offline on synthetic fixtures in `tests/fixtures/` and `tmp_path` (`props/`, `shapes.csv`, catalogue JSON), with `stuntreel` and `gh` stubbed to write fixed manifests, PNGs and listings; no game name or render enters git.
- [ ] `mise run check` passes; a `docs/howto/` page covers the task.

### Deferred, not approved

Follow-ups to file only if Neil asks; both are GLB export, which D1 (a) left out:
- **Open-model GLB export** (old PR 3): `export-gltf --open-model <id>`.
- **Context scenes** (old PR 4): `export-gltf --around <id> --radius R` with game or open models and `glb-check` stills; its open-model half would share PR 3's export path.

### Routing

PR 1 `model-tier:medium`, PR 2 `model-tier:light`; `area:tooling`, `env:local-only` for runs that need the data root.
