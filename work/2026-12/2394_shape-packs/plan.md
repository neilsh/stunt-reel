# Plan: ordered shape packs, and a sand3d pack for every discrete open-model object

Tracker [#2394](https://github.com/neilsh/stunt-reel/issues/2394), with [ADR 0069](../../../docs/adr/0069-open-models-draw-from-an-ordered-list-of-shape-packs.md) (accepted with the plan review).
Written 2026-12-11 from the owner's grilling answers, recorded in [`decisions.md`](decisions.md) (Q1-Q17), which this plan does not reopen; the trial it builds on (programs, sheets, bake scripts) is in the project's `sand3d-eval` folder, outside the repository.
Line anchors are at `main` `689214b`.
The owner's plan-review answers (2026-12-11) are under [Decisions from plan review](#decisions-from-plan-review-2026-12-11).

## Goal and scope

1. **Engine**: open models draw from an ordered list of shape packs, the first pack covering an id drawing it, our generators an orderable pack named `generated`, and a wireframe of the prop's box below all of them (ADR 0069).
2. **Pack**: a `sand3d` pack of box-fitted [sand3d](https://github.com/Sandflow-ai/sand3d) programs baked to GLB, for every discrete object (vehicles, buildings, structures, props, trees, rocks; about 1,500 rows of `data/open/props/`), first in the default order as each family lands.

Out of scope: planes (they stay on `generated` and `planes.toml`, Q15), terrain tiles, roads, signs, flags, plates, markers, hills and letters (#2394's body); moving parts and drive tags (deferred, see [Deferred](#deferred)); Draco (Q9); any change to the `.ALL` path, the only one pixel parity scores.

## Requirements

Each PR's review lists these `met`, `waived` (with a `Waived:` line) or `missing` ([`harness.md`](../../../docs/harness.md#policy-any-agent)); a phase's own acceptance criteria are under it.

- **R1** The default pack order `sand3d, picks, generated, kenney` draws every prop as `main` does, except the 218 building, lot, town-block and wall ids whose `picks` rows move to `kenney` behind `generated` (they draw their generator meshes) and `0x0101`, which turns from a solid box to a wireframe (Q-A); a before/after prop sheet of those 218 ids and the committed resolution test prove it.
- **R2** The first pack in the order that covers an id draws it; `generated` is a pack like the others; an id no pack covers draws the wireframe of its box, and collision and contact still use the box and the row's flags.
- **R3** `stuntreel --packs` and the web player's reorderable list share one parser and one default from `stunt-scene`; the web list is saved in the browser.
- **R4** Nothing on the `.ALL` path changes: the committed lavapipe expectations under `research/parity/expected/` stay as they are.
- **R5** sand3d programs and their baked GLBs are committed under `assets/packs/sand3d/` with a `PACK.toml`; a check fails any GLB stale against the hash of its program, the pack modules it imports, its row's parameters and the pinned tool versions; CI never needs `bpy`.
- **R6** Scripted gates on every sand3d model as the loader reads it: the exact box (stretch 1.0), nothing below the ground, the triangle budget (R7) and the pack's total over unique models (at most 1.6M triangles, Q14), the palette, and credits (R8); spin and pose checks join once a pack carries joints.
- **R7** Triangle budget: `clamp(10 x original, 200, 2000)`, never below the original; for a heavily placed shape (Q-C), half that, never below the original.
  Since #2406 (D4b): `min(that clamp, max(60, 100000 / near placements))`, never below the original, in place of the halving; the bake hands each model its budget.
- **R8** A row adapted from a dataset program carries its CC-BY-4.0 attribution in `PACK.toml`, `NOTICE.md` and `assets/packs/CREDITS.md`, the generated list the player's credits page will show (#2136), and a check fails a row without all three.
- **R9** Templates assemble a shared parts library (wheel, propeller, gear leg, rotor, roof, window, door), each part sized from the box it is given.
- **R10** Claude writes the five pattern templates (car, house, tower, tree, boat); DeepSeek (dsh) writes family templates from briefs that cite the sand3d [guidelines](https://github.com/Sandflow-ai/sand3d/blob/main/docs/guidelines.md), [API](https://github.com/Sandflow-ai/sand3d/blob/main/docs/api.md) and [guides](https://github.com/Sandflow-ai/sand3d/tree/main/docs/guides); Haiku fills per-id parameters.
- **R11** A family merges only with its gates passing, an Opus-graded family sheet, film frames where its ids are on screen, and Neil's review of the sheet; every one-off likewise.
- **R12** Family order: the five pattern templates, then families by wrong-kind rows in the #2272 audit, then by screen time (#2252).
- **R13** The tracker closes only when the 46 coverage issues on #2394 (the `pack:sand3d` issues other than the tracker) each have their rows covered by a merged sand3d model, less the 18 out-of-scope rows moved to their own issue (Q-F).
- **R14** No game-derived bytes or pictures enter the repository: sheets and film frames go to the thread as attachments; only boxes are committed, under [`NOTICE.md`](../../../NOTICE.md)'s functional-data rule, which the owner confirmed for bounding boxes only; plus the `tris` and `near` columns of `shapes.csv` (Q-E, agreed).

## Starting point

Counted from `data/open/props/*.toml` and `data/open/prop_assets.toml` at `689214b` (a scratch script, not committed): 2,385 prop rows draw as follows today.

| Draws today | Rows | Pack under ADR 0069 |
|---|---:|---|
| `generator` mesh, no id row | 2,014 | `generated` |
| id row's model over a generator (74 ids with a whole model, 23 of them posed people; 181 ids of `split` rows) | 255 | `picks` for 37 (the posed people, towers, tanks and hangars); `kenney`, behind `generated`, for the other 218 (Q-A) |
| id row's model, no generator | 56 | `kenney` |
| `class = "building"` row's model (`0x4010`, `0x404B`, `0x4066`, `0x4087`) | 4 | `kenney`, as `ids` |
| `plane` model | 52 | `generated` |
| sprite flipbook from the sprite table (`0x0105`-`0x0107`) | 3 | `generated` |
| solid class-colour box (`0x0101`) | 1 | wireframe floor |

No id row names a plane or sprite prop, so these 255 are exactly the id rows over a `generator`.
A pack *covers* an id when it has a row for it and *resolves* it when it is the first covering pack in the order: under the default order `kenney` covers 278 ids (60 with no generator, 218 moved) and resolves 60, since `generated` covers the 218 first.
The #2272 audit graded 232 of today's 255 picks: 173 `wrong-look`, 14 `wrong-kind`, 44 `ok`, 1 `unsure` (130 `wrong-look` of the 181 split ids, 43 of the 51 audited whole-model ids; [`findings.csv`](../2272_open-model-audit/findings.csv)); it graded no generator fallback for them.
It graded all 60 `kenney` ids: 51 `wrong-look`, 5 `wrong-kind`, 4 `ok`.

Code the engine work changes:

- [`prop_assets.rs`](../../../crates/stunt-scene/src/prop_assets/mod.rs): `AssetRow` (l. 151), `check_rows` (l. 209), `pick_row` (l. 291, the id-beats-generator and class-loses rules), `apply_prop_assets` (l. 324; letters, split, whole-model, dress and scatter rows, districts, roads), and the test `a_class_row_skips_a_generator_mesh_and_an_id_row_does_not` (l. 1474).
- [`island_features.rs`](../../../crates/stunt-scene/src/island_features.rs): `load_open_models` (l. 228), `props_of` (l. 654, generator meshes and plane specs).
- [`open_model.rs`](../../../crates/stunt-core/src/world/open_model/shape.rs) `open_model_shape` (l. 1035): the sprite table first (`open_model_sprite_shape`, so those ids ignore packs), then mesh, sprite icosahedron, plane, flat quad, else box; [`open_model_gen/mod.rs`](../../../crates/stunt-core/src/world/open_model_gen/mod.rs) `wireframe` (l. 1098), which [`scene/film.rs`](../../../crates/stunt-core/src/scene/film.rs) `fill_open_model_shapes` (l. 149) already draws for an actor with no row.
- Callers: [`stunt-cli/src/island_features.rs`](../../../crates/stunt-cli/src/island_features.rs) `read_open_models`, the `--open-models` flag in [`config/mod.rs`](../../../crates/stunt-cli/src/config/mod.rs) (l. 194), [`stunt-player-wasm/src/open_models.rs`](../../../crates/stunt-player-wasm/src/open_models.rs) `fit_open_models` and its binding in `web.rs` (l. 436).
- Python readers of `prop_assets.toml`: [`prop_sheet.py`](../../../python/scripts/prop_sheet.py) `read_assets`, [`island_shapes.py`](../../../python/scripts/island_shapes.py), [`open_coverage.py`](../../../python/stunt_reel/open_coverage.py) `read_coverage`, [`site_status.py`](../../../python/stunt_reel/site_status.py) `INPUTS` and `counts_from` (the site's coverage counts, which would silently drop the 60 `kenney` ids to `box`), `tests/test_person_poses.py`, `tests/test_open_coverage.py`, `tests/test_prop_sheet.py`, `tests/test_site_status.py`; [`modern-look.md`](../../../docs/modern-look.md) (l. 53) names the table as Kenney's map.
  `pose_people.py`, `modern-look-frame-time.md`, `open_model_cels.rs` and `open_model_gen/letters.rs` cite `prop_assets.rs`, `[roads]` or `[letters]`, which stay.

The web page does not draw open models yet ([`player.astro`](../../../site/src/pages/player.astro)'s footer; #2136), has no settings panel and no asset credits; its controls are plain HTML selects.

## Design

### Packs in the engine

- `stunt-scene` gains `packs.rs`: `PackOrder` (a list of pack names; `DEFAULT`; `parse("a,b,c")`; `names(assets)`, which lists `generated` and each `data/open/packs/*.toml` table), and the resolver that names each prop's winning pack.
- A table pack is `data/open/packs/<name>.toml`: today's `[[asset]]` row form without `class`, `dress`, `look`, `scatter`, `size` or `avoid`, plus its own `[[composite]]` rows; it covers each id its rows name.
  `generated` covers a row with `generator`, `plane`, `sprite` or `flat`, and keeps the `[letters]` glyph swap.
- `load_open_models(assets, &PackOrder)`: props and planes load as today; the resolver walks the order per prop and loads only the winner's model; a prop no pack covers gets the `wireframe` generator mesh (its `plane` cleared), so `open_model_shape` needs no change and `min`, `max`, `solid` and the flags stay.
  A `split` row reads the prop's generator mesh whatever the order; a prop with a split row and no generator stays an error.
- `prop_assets.toml` keeps `district`, `roads`, `letters` and the dress and scatter rows; scatter applies to whichever mesh won, a dress row only over a `generated` mesh (ADR 0069), so when a sand3d `tunnel:portal` wins, `0x05F1` and `0x05F2` draw no cave mouth beyond what their program draws.
- Migration: a one-off script moves each id row and the composites it uses into `picks.toml` (the 37 ids Q-A keeps: the 23 posed people, 9 towers, 2 tanks and 3 hangars, a fixed list) or `kenney.toml` (the 60 ids with no generator and the 218 building, lot, town-block and wall ids Q-A sends back), and writes the class row out as `ids`; the class key is then rejected.
- Split rows: all 181 sit in `kenney`, behind `generated`, so no split row resolves under the default order (#2164's machinery and tests stay); they draw when `kenney` is ordered before `generated`, as in `--packs sand3d,picks,kenney,generated`.
- Default order: `picks, generated, kenney` in P1; P3b puts `sand3d` first.

### The sand3d pack

```text
assets/packs/sand3d/
  PACK.toml       licence (templates: the repository's; adapted rows: CC-BY-4.0), tool pins (sand3d 1.7.0, bpy 5.3.1), [credits.<id>]
  rows.toml       per id: template or one-off, entry, parameters, yaw, adapted_from
  parts/          the shared parts library (P4)
  templates/      family templates, box-driven
  oneoffs/        single-id programs
  glb/<id>.glb    baked models
  HASHES.tsv      per GLB: its SHA-256 and its program hash
data/open/packs/sand3d.toml   written by the bake: one [[asset]] row per id
```

- **Box contract** (the trial's `programs/fitted.py`): the row's `entry`, such as the trial's `picnic_table(L, W, H, plank)`, fills exactly `W` x `L` x `H` (x, y, z up, millimetres), bottom at `z = 0`; the bake maps the prop's box in `[I1]` metres onto it and checks the extent, so the loader's stretch is 1.0.
- **Bake** (`mise run bake-sand3d -- [--only 0x..,..] [--family F]`), modelled on `bake-people` ([`bake_people.py`](../../../python/scripts/bake_people.py)): runs `tools/bake-sand3d/bake.py` under `$BAKE_PYTHON` (Python 3.13 with the `bpy` 5.3.1 wheel and `sand3d` 1.7.0 from PyPI, as the trial ran); re-encodes `baseColorFactor` from linear to sRGB (the trial's `srgb_fix.py`; our loader reads sRGB); measures the extent from mesh vertices, not object bounds; writes the GLB, its `HASHES.tsv` line and the table row; skips a row whose program hash is unchanged.
- **Program hash**: SHA-256 over the row's program file, every `assets/packs/sand3d/` module it imports (found with `ast`), its parameters, box and yaw, and the tool pins; shared by the bake and the stale check in `python/stunt_reel/sand3d_pack.py`.
- **Budget inputs** (Q-E): two counts join `data/open/shapes.csv`, so R7's check reads no dated record: `tris`, each original's triangle count, measured by `stuntreel shape-boxes` beside the box, and `near`, its near placements on the island, which `mise run island-shapes` already counts into the census ([`island-shapes.csv`](../1928_playone-island-models/island-shapes.csv)).
- **Standard glTF** (Q1f, Q5): smooth normals with `s3d.smooth`, real sphere meshes, thin geometry where a game shape draws lines (the loader reads triangles only; the [opcode census](opcode-census.txt) lists what the stock shapes use); `s3d.facets` keeps round parts within the budget.
- **Credits**: `bake-sand3d --credits` rewrites a marked block in `NOTICE.md` § Open model packs and `assets/packs/CREDITS.md` from `PACK.toml`; the web zip carries that file for the credits page #2136 adds; the check (R8) compares all three.

### Gates

| Gate | Where | Pass |
|---|---|---|
| Exact box | Rust test over `load_glb` | Extent equals the prop's box within 1 % on each axis |
| Ground | Rust test | The GLB's lowest vertex at its own floor (program `z = 0`), within 1 mm, so the fit moves nothing |
| Triangle budget | Rust test, `tris` and `near` from `shapes.csv` | Count at most R7's budget |
| Pack total | Rust test | Triangles summed over distinct GLBs at most 1.6M (Q14) |
| Palette | Rust test | Each material colour's snap distance (`nearest_index_in`, entries below 200) at most a chosen bar: the largest among the trial's recoloured programs, whose sheets Neil saw; the snap entries hold no true yellow, so a yellow part is recoloured in its program |
| Stale | Python test | Each GLB's recorded program hash equals the recomputed one, and its SHA-256 its bytes |
| Credits | Python test | Each `adapted_from` row credited in `PACK.toml`, `NOTICE.md` and `CREDITS.md`; licences CC0-1.0 or CC-BY-4.0 only |
| Spin, pose | not yet | Join with joints ([Deferred](#deferred)) |

The geometry gates run in Rust so they measure what the engine draws; none needs `bpy` or game files.

## Phases

Each phase is one PR unless it says otherwise, with its own issue under #2394; its dsh-ready brief is posted on that issue when it is claimed, at the `main` SHA of the day.
Routes follow [`harness.md`](../../../docs/harness.md#policy-any-agent): `light` to dsh, `medium` with a clear plan to dsh, else Claude; every sheet is graded by Opus (Sonnet failed the #2272 calibration, [`README.md`](../2272_open-model-audit/README.md)).
Every open-model PR also attaches `mise run open-model-stills` and its sheet to the thread as PNGs.

### P1: packs in the engine, 218 buildings back to their generators

- **Files**: ADR 0069; `crates/stunt-scene/src/packs.rs` (new), `prop_assets.rs`, `island_features.rs`, `lib.rs`, `test_support.rs`; `stunt-cli/src/island_features.rs`, `stunt-cli/src/assets.rs` (its test calls `apply_prop_assets`) and `stunt-player-wasm/src/open_models.rs` (default order); `data/open/prop_assets.toml`, `data/open/packs/picks.toml` and `kenney.toml` (new); `prop_sheet.py`, `island_shapes.py`, `open_coverage.py`, `site_status.py` (`INPUTS` gains `data/open/packs`; `counts_from` reads both layouts, as the coverage history replays commits from before the move) and the four tests above; [`modern-look.md`](../../../docs/modern-look.md), [`data/open/props/README.md`](../../../data/open/props/README.md) (`class` key), [`ARCHITECTURE.md`](../../../docs/ARCHITECTURE.md) (the `open_model.rs` row cites ADR 0069), `NOTICE.md` § Open model packs (where the mapping lives).
- **Tests** (Rust): `the_first_pack_covering_an_id_draws_it` (one fixture, every order of three packs); `a_split_row_reads_the_generator_mesh_in_any_order`; `a_prop_no_pack_covers_draws_its_box_as_a_wireframe` (mesh is the fitted wireframe; box, `solid` and flags unchanged); `an_unknown_pack_is_an_error_naming_the_known_packs`; `a_pack_table_rejects_class_and_dress_rows`; `picks_and_kenney_split_the_old_id_rows_by_generator` (disjoint, 37 and 278 ids; each `picks` id has a generator, each of the 60 no-generator ids is in `kenney`); `the_default_order_resolves_each_committed_prop_to_its_pack` (over the committed tables: `generated` 2,287, that is 2,014 generator, 52 plane and 3 sprite rows plus the 218 moved ids; `picks` 37; `kenney` 60 resolved, of 278 covered; the floor `0x0101` alone; 2,385 in all); `a_dress_row_applies_only_over_a_generated_mesh` (a fixture portal with a dress row draws its dressing with `generated` first and none under a pack model ordered first); the `every_*` tests of `prop_assets.rs` iterate every pack table.
  Python: the person, coverage, site-status and prop-sheet tests read the pack tables.
- **Proof of R1**: the committed resolution test above, whose counts change from main's (2,069, 255, 60, 1); besides it, a before/after prop sheet of the 218 moved ids (game | before | after, from `mise run prop-sheet` at the base and the head, which needs `SUPERSET.ALL` from the data root) posted in the thread, and, quoted in the PR body, `encode_open_models` of the committed tables at the base and the head differing only in those 218 ids and `0x0101` (a one-off digest); every other tile is byte-identical.
- **Acceptance**: R1, R2, R4; `mise run check` passes.
- **Route**: `medium`; Claude Opus writes `packs.rs` and the resolver (the precedence equivalence needs judgment); dsh moves the rows, the Python readers and the docs from a brief.
- **Neil reviews**: the ADR (a human path for `merge-bar`), the before/after sheet of the 218 ids and the `0x0101` wireframe.

### P2: choosing the order

- **P2a** (CLI and player API): `--packs a,b,c` on `stuntreel` (`config/mod.rs`, passed to `read_open_models`); `--packs` passed through by `prop-sheet`, `open-compare` and `open-model-stills`; wasm `fit_open_models(bytes, order)`, `pack_names(bytes)` and `default_packs()`.
  Tests: `packs_defaults_to_the_shared_order` and `an_unknown_pack_fails_before_loading` (config), `pack_names_lists_generated_and_each_table` (scene), `fit_open_models_follows_the_order` (wasm, a fixture zip).
  Route: `light`, dsh.
- **P2b** (web settings, after #2136 draws open models on the page): a "Shape packs" `<details>` in `player.astro` listing each pack with a checkbox, up and down buttons and a reset to default; saved in `localStorage`; a change asks the worker to refit (ADR 0068) and swaps the models in when they arrive.
  Check: by hand in Chrome, and a Playwright smoke run if #2136 has one.
  Route: `light`, dsh.
- **P2c** (web delivery; as built in #2403, after #2136 built the open-assets zip and #2491 split off the `people` zip): the builder divides the default fit's files into a base zip (every table, the files the default and `generated`-alone fits read), a `film` zip per lazily fetched pack (`people`) and an `order` zip per table pack that reads files the base lacks (`kenney`'s building models, about 1.1 MB), each content-named; `fit_open_models` takes the list of zips and an order; the page fetches an order zip only when the saved order is not the default and holds the pack.
  The base zip, not one zip of the whole fit, is what the budget gate measures (3 MB cap, Q-B); sand3d's GLBs deflate to about 0.3 MB and stay in the base, so the 4 MB sand3d zip of Q-B is not built.
  Tests: `test_sample_orders_fit_from_the_zips_they_fetch`, `test_no_file_is_in_two_zips`, `test_the_base_holds_every_non_film_pack_table`, and `lazy-packs.test.ts`.
  Route: Claude, dsh for `packs.ts`.
- **Acceptance**: R3; the CLI and the page render the same frame for the same order.
- **Neil reviews**: a screenshot of the settings list.

### P3a: budget inputs (Q-E)

Before P3b, whose budget gate reads these columns.

- **Files**: the `tris` and `near` columns (`shape_boxes.rs`, `island_shapes.py`, `data/open/shapes.csv`), their `NOTICE.md` line; R7's budget function in `python/stunt_reel/sand3d_pack.py`.
- **Tests**: `test_budget` (original 31 gives 310, 5 gives 200, 300 gives 2,000, 2,676 gives 2,676, and halved for a heavy id, never below its original); `shapes.csv`'s columns checked against `stuntreel shape-boxes` on a fixture shape.
- **Acceptance**: R7's inputs read from `shapes.csv` alone.
- **Route**: Claude.
- **Neil reviews**: the `NOTICE.md` line.

### P3b: sand3d bake tooling, gates, stale check and credits

- **Files**: `assets/packs/sand3d/` as above with one row, the trial's box-fitted picnic table `0x3F53` (a one-off adapted from an objaverse program, so it exercises the credit path; its source's licence is confirmed first, and another trial row is used if it is neither CC-BY-4.0 nor CC0); `data/open/packs/sand3d.toml`; `python/scripts/bake_sand3d.py`, `tools/bake-sand3d/bake.py`, `python/stunt_reel/sand3d_pack.py`; the `bake-sand3d` task in `mise.toml`; `assets/packs/CREDITS.md` (generated); `docs/howto/bake-the-sand3d-pack.md`; the default order becomes `sand3d, picks, generated, kenney`.
- **Tests** (Rust, in `packs.rs`): `every_sand3d_model_fills_its_box_at_stretch_one`, `no_sand3d_model_reaches_below_the_ground`, `every_sand3d_model_is_within_its_triangle_budget`, `the_sand3d_pack_holds_at_most_1_6m_unique_triangles`, `every_sand3d_colour_is_near_the_island_palette`.
  Python (`tests/test_sand3d_pack.py`): `test_every_glb_is_fresh_against_its_program_hash`, `test_the_program_hash_covers_imported_pack_modules` (editing a fixture part changes it), `test_rows_and_table_name_the_same_ids`, `test_adapted_rows_are_credited_everywhere`, `test_bake_skips_an_unchanged_row` (bake command stubbed).
- **Acceptance**: R5-R8, R14; the gate passes with `$BAKE_PYTHON` unset; a fresh bake of `0x3F53` in a cloud session reproduces its committed GLB bytes, or the howto records why they differ.
- **Route**: `medium`; Claude Opus writes the bake and the hash (bpy, determinism); dsh writes the gate tests and the credit plumbing from a brief.
- **Neil reviews**: the `NOTICE.md` sand3d entry and credit block, `PACK.toml`'s licence text, and `0x3F53`'s sheet.

### P4: parts library and the five pattern templates

One PR each, in order: **P4a** the parts library, the template howto and `car`; then **P4b** `house`, **P4c** `tower`, **P4d** `tree`, **P4e** `boat`.

- **Files**: `assets/packs/sand3d/parts/*.py` (wheel, propeller, gear leg, rotor, roof, window, door; each sized from the box it is given); `templates/<name>.py`; the family's `rows.toml` rows, GLBs and table rows; `docs/howto/write-a-sand3d-family-template.md` (P4a: the box contract, the parts API, `facets`, `smooth`, the sRGB and vertex-extent gotchas, the sand3d doc links), which every brief cites.
- **Families**: the template's first family is picked in its PR from today's generator names, for example `car` for `vehicle:sports`, `vehicle:van` and `vehicle:pickup`, `house` for `lot:house` (66 rows; 11 wrong-kind, 44 wrong-look), `tower` for `building:tower` (41 rows; 6 and 30), `tree` for the round, pine and clump `tree:lowpoly` rows (the 31 heavily placed ids among them), `boat` for the small craft of `vehicles-water.toml`.
- **Tests**: P3b's gates cover each new row; `test_every_part_fills_the_box_it_is_given` (Python, bpy-free: the parts' own size rules, called with stub `s3d` objects) if the parts API allows, else the gates alone.
- **Acceptance**: R9-R11; every row of the family graded `ok` by Opus on its sheet, or listed in the PR body with why it stays; film frames (`mise run open-compare`) for its ids on screen.
- **Route**: Claude Opus writes each template (the Cost note and Q16, R10); Haiku subagents fill the per-id parameters from each shape's sheet; Opus grades about 20 ids a call with the #2272 [rubric](../2272_open-model-audit/rubric.md).
- **Neil reviews**: each family sheet and the film frames, before merge.

### P5 onward: family batches

- **Order** (R12): after P4, the families with the most wrong-kind rows among the coverage issues' rows, ties by wrong-look; by today's [`findings.csv`](../2272_open-model-audit/findings.csv) joined to the props' generators, colour suffixes dropped: `post` (17 wrong-kind of 18 rows, all on #2341; the generator is a placeholder pole, so the batch splits its rows, from lamps and signals to a rocket, by kind), `building:flat` (12 wrong-kind, 72 wrong-look), `building:gable` (8, 47), `wires` (5), `tower:control` (3), then the two-wrong-kind families (`hangar:open`, `arch`, `bird`, `fence:edge`, `fence:rail`, `wall:stone`, `church`, `bridge:piers`, `vehicle:radar`, `vehicle:dozer`); then the rest by body pixel-ticks summed over each family from the shape catalog ([`catalog-the-stock-shapes.md`](../../../docs/howto/catalog-the-stock-shapes.md); #2252 is closed).
  The batch PR recomputes the order before it starts, as rows change.
- **Per PR**: one family, or a few small ones up to about 40 ids; dsh writes the template from a brief (the family's sheet, a dataset program as style reference, the box contract, the howto and the sand3d doc links); Haiku fills parameters; the gates; Opus grades the sheet; film frames; Neil reviews.
  A template that fails its gates twice is rewritten by Claude Opus and the PR's `Route:` line says so.
- **One-offs** (183 rows in 137 one- or two-row families; Q7 and the Cost note): batches of about 20 by props group, after the families, routed the same way.
- **Rows with no generator** (the 60 `kenney` ids: 34 in `buildings`, 12 `actors`, 8 `vehicles-road`, 6 `nature`) have no family name: each joins the batch whose template draws its kind, else the one-offs by props group.
- **Coverage**: a PR body says `Fixes #N` when it covers the last row of coverage issue N, else `Part of #N`; the tracker ticks its checklist.
- **Acceptance**: R6, R7, R11; each batch reports the pack's deflated size so far and its projection to full coverage (Q-B), and its placed triangles (triangles times `near`); every 300 ids, the load bench (`work/2026-12/2129_web-player/load-bench`, wasm under Node) reports the fit time and the encoded size, and a batch past 3 s or 256 MB (1.6-2.4 s and 176 MB today, ADR 0068) stops for Neil's call (Q-B).

### Closing the tracker

When R13 holds: the README's `outcome`; the pack row keys documented in the pack tables' header comments and `data/open/props/README.md`; the `picks` rows sand3d covers dropped (Q-A).

## Deferred

From [`decisions.md`](decisions.md) Q1c-Q5, kept there and not planned here: reading `s3d_joint` nodes into `MeshPart`s (the `extras` feature of `stunt-scene`'s `gltf`, a contiguous walk per joint), the spin and pose gates (the pivot frame gotcha in Q3), a `show_when` tag for retracted gear, the `sand3d-articulated-planes` pack, terrain from the Nature set (Q6), and `meshopt` (Q9, only past the size target, and it needs a decoder the `gltf` crate lacks).

## Risks

| Risk | Mitigation |
|---|---|
| The worker fit slows past today's 1.6-2.4 s (the 1 s rule from #2135 now holds for the page's thread only, ADR 0068); with `sand3d` first, its GLBs load for every id it covers | The load bench every 300 ids against a 3 s limit (Q-B); a family over the trend gets lower facets |
| Memory: more triangles per prop than the generator it replaces (#2220); today's encoded models are 176 MB of the 512 MB budget ([plan](../2129_web-player/plan.md#budgets), ADR 0068) | R7's budget, halved for heavy shapes; the pack-total test (1.6M triangles over unique models, Q14); the bench's 256 MB limit on the encoded size |
| Draw cost: sharing cuts memory, not drawn triangles (Q14); the 31 heavy trees have 42,934 near placements between them | Q-C's halving; each batch reports placed triangles; `mise run modern-bench -- --baseline` when the tree family lands; instancing is #2263 |
| The download grows past the web plan's 3 MB for open-model assets | Q-B's target and the per-batch projection; P2c's own zip for the sand3d GLBs, which spares only visitors who drop `sand3d` |
| #2136 (`status:needs-plan`) has not put open models, a zip builder or credits on the page | P2a and P3b land without it; P2b, P2c and R3's web half wait on it, with a `Waived:` line meanwhile; `CREDITS.md` is committed for the page to read |
| `bpy` does not install where the bake runs, or bakes differ run to run | The pinned wheel and Python as the trial ran; the stale check uses program hashes, not reproduced bytes; the bake skips unchanged rows |
| A dataset program's source object carries a licence other than CC-BY-4.0 or CC0 | The credits check rejects any other licence; an adapted row names its dataset object |
| A dataset title misnames the object (0x4150's "crane-truck") | Templates are ours; dataset programs are style references only, and Neil reviews every sheet |
| dsh templates miss the look | Gates and the Opus grade before Neil sees a sheet; escalation to Opus after two gate failures |
| The audit's descriptions are wrong (0x3E49, 0x4150) | Haiku reads parameters from the game shape's sheet, not the audit text |

## Decisions from plan review (2026-12-11)

Neil's answers in the project thread, recorded in [`decisions.md`](decisions.md#plan-review-neil-2026-12-11).

- **Q-A, `picks` shrinks to 37 ids.** The 23 posed people, 9 towers, 2 tanks and 3 hangars stay in `picks`, ahead of `generated`; the other 218 picked ids (all building, lot, town-block and wall rows: 37 whole rows and all 181 split rows) go back to their generators by default, their rows in `kenney` behind `generated`.
  The sheets showed the people and tower composites better than the generator, and the building picks the wrong kind and colour; sand3d's house and tower templates come first in P4.
- **Q-B, web budgets.** 3 MB for the base zip plus 4 MB deflated for the sand3d zip at full coverage; the load bench caps at a 3 s fit and 256 MB encoded, and a batch whose projection passes either stops for Neil's call.
- **Q-C, heavy-placement threshold.** 500 near placements, which halves the 31 heavy trees only.
- **Q-D, wireframe floor.** Drawn in every look, as for a film actor with no row.
- **Q-E, budget inputs.** `tris` and `near` columns in `shapes.csv`, with one added `NOTICE.md` line (R14).
- **Q-F, out-of-scope coverage rows.** The 18 rows (9 `hills`, 6 `ground-fill` markings, 3 `markers`) move to a new coverage issue without `pack:sand3d`.

## Implementer brief (dsh-ready)

An outline per step, each marked as [`harness.md`](../../../docs/harness.md#policy-any-agent) asks; each phase's issue gets the full brief (functions, line anchors at the day's `main`, tests and what each asserts) when it is claimed.

P1:

1. `packs.rs`: `PackOrder` with `DEFAULT`, `parse` and `names`, and the per-prop resolver. **Claude, not dsh**: it must reproduce `pick_row`'s two rules exactly, a judgment over every row kind.
2. One-off migration script (scratch, not committed): split `prop_assets.toml`'s id rows and their composites into `picks.toml` (the 37 ids) and `kenney.toml` (the rest), the class row into `ids`. **dsh**: a stated rule over a TOML file.
3. `load_open_models(assets, &PackOrder)` and the wireframe floor; the CLI and wasm callers pass `DEFAULT`. **Claude, not dsh**: it changes the loader's contract.
4. The Rust tests of P1. **dsh**: each test's fixture and assertion are named above.
5. `prop_sheet.py`, `island_shapes.py`, `open_coverage.py`, `site_status.py` (both layouts) and the four Python tests read the pack tables; `rg -l prop_assets` again at the day's `main` for any new reader. **dsh**: mechanical.
6. `data/open/props/README.md`, `ARCHITECTURE.md`, `NOTICE.md`, `modern-look.md` and the tables' header comments. **dsh**, then the rule 5 fresh review.
7. `the_default_order_resolves_each_committed_prop_to_its_pack`, the before/after sheet of the 218 ids and the base-and-head digest for the PR body. **Claude, not dsh**: it is the proof of R1.

P2a, every step **dsh**: the `--packs` flag, its pass-through in the three `mise` tasks, the wasm functions and their tests.
P2b and P2c, **dsh** once #2136 has merged; **Claude, open: where #2136 puts the worker's refit call and builds the zip**, if it is not yet clear.

P3a, **Claude**: the `tris` and `near` columns of `shapes.csv` and the budget function.

P3b:

1. `sand3d_pack.py`: program hash (imports found with `ast`), credits model. **Claude, not dsh**: the hash decides staleness for every later PR.
2. `tools/bake-sand3d/bake.py` and `bake_sand3d.py`, from the trial's `bake_fitted.py` and `srgb_fix.py`. **Claude, not dsh**: `bpy` behaviour and determinism.
3. The Rust gate tests and the palette bar. **dsh** for the tests; **Claude, not dsh** for the bar, measured on the trial's programs.
4. The credit block writer, `assets/packs/CREDITS.md` and `test_adapted_rows_are_credited_everywhere`. **dsh**.
5. `docs/howto/bake-the-sand3d-pack.md`. **dsh**, then the rule 5 fresh review.
