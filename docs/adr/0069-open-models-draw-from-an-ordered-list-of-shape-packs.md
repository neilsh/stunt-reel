# Open models draw from an ordered list of shape packs

## Status

accepted 2026-12-11 (proposed the same day) for [#2394](https://github.com/neilsh/stunt-reel/issues/2394); the owner chose the ordered list, the `generated` pack, the wireframe floor, `sand3d` first in the order (`parts` ahead of it since #2507) and the two ways to choose it in the project thread, recorded in the [work folder's decisions](../../work/2026-12/2394_shape-packs/decisions.md) (Q1, Q1b, Q1c, Q1f, Q2, Q11, Q12).
The owner added the narrow `picks` pack, ahead of `generated`, at the plan review after comparing the picks sheets, and cut it to 37 ids ([Q-A](../../work/2026-12/2394_shape-packs/plan.md#decisions-from-plan-review-2026-12-11)); his earlier order (Q11) was `sand3d, generated, kenney`.
The [plan](../../work/2026-12/2394_shape-packs/plan.md) lands it in its first two phases.
It touches open-model drawing only: the `.ALL` path, the only one pixel parity scores, is unchanged.
Amended 2026-12-11 for [#2449](https://github.com/neilsh/stunt-reel/issues/2449): a table pack may also hold `[[template]]` rows a built-in template builds at load time (the owner's decision 3 on the issue's plan).
Amended 2026-12-14 for [#2627](https://github.com/neilsh/stunt-reel/issues/2627) by [ADR 0072](0072-new-procedural-open-models-consolidate-in-stunt-gen.md): models built from `[[template]]` rows may use intrinsic exact-bounds placement (`OpenModelMesh::exact_bounds`) and v1 `Joint` (`MeshPart`) moving parts.
Amended 2026-12-15 for [#2657](https://github.com/neilsh/stunt-reel/issues/2657): the `parts` pack, its `[[template]]` rows and `Template` builders are renamed `stunt-gen`, `[[recipe]]` and `Recipe`, and `MeshPart` becomes `MeshJoint`.
Amended 2026-12-18 for [#2782](https://github.com/neilsh/stunt-reel/issues/2782): a table pack may also be a folder, `data/open/packs/<name>/`, of a `pack.toml` header and one `<recipe>.toml` of `[[recipe]]` rows per recipe; the `stunt-gen` pack is one, and the pack names list a folder pack when the default order names it.
Amended 2026-12-23 for [#2647](https://github.com/neilsh/stunt-reel/issues/2647): the `sand3d` pack is retired. Its rows are now `stunt-gen` recipes, and the default order is `stunt-gen, people, picks, generated, kenney`.
Amended 2026-12-25 for [#3621](https://github.com/neilsh/stunt-reel/issues/3621): the 52 plane rows are `stunt-gen` `plane` recipe rows in `data/open/packs/stunt-gen/plane.toml`.
Asked whether plane rows keep sizes, Neil answered "Let's keep sizes in rows for now" ([Neil's answer](https://github.com/neilsh/stunt-reel/issues/3621#issuecomment-8080330272)): a `plane` row may give sizes and places, as shares of its box or of a host part, chosen by eye.

## Context

An open-model prop (`data/open/props/*.toml`) draws one of four things today, picked in [`prop_assets.rs`](../../crates/stunt-scene/src/prop_assets/mod.rs) (`pick_row` and `apply_prop_assets`) and [`open_model/shape.rs`](../../crates/stunt-core/src/world/open_model/shape.rs) (`open_model_shape`):

* a model an id row of `data/open/prop_assets.toml` names, which beats the prop's generator mesh (`split` rows instead cut the generator's building masses into lots and fill each with a model);
* the mesh of its `generator`, or its `plane` model; a `class` row's model replaces neither a generator mesh (the test `a_class_row_skips_a_generator_mesh_and_an_id_row_does_not`) nor, today, a plane, though `pick_row` tests only for a mesh, so a class row matching a plane would replace it (none does);
* a sprite icosahedron or flat quad when its row sets `sprite` or `flat`;
* else a solid box in its class colour.

Before all of these, an id in the sprite table (`open_model_sprite_shape`: the explosions `0x0105`-`0x010C` and the smoke columns) draws its sprites whatever its row says.

The precedence lives in code, in two rules that read differently (an id row wins, a class row loses), and nobody can choose it.
#2394 adds a third source, box-fitted sand3d models baked to GLB, for about 1,500 discrete objects, landing family by family; until a family lands, its rows keep today's models.
The owner wants to compare the sources side by side and switch between them, on the CLI and in the web player.
A solid box also hides a gap: it reads as a model.

## Decision

* **A pack is one source of models for prop ids, and it covers an id when it has a model for it.**
  A table pack is one file, `data/open/packs/<name>.toml`, of `[[asset]]` rows in today's row form (`id` or `ids`, `models`, `yaw`, `split`, `lots`, `tint`, `texture`, and its own `[[composite]]` rows), or a folder `data/open/packs/<name>/` of a `pack.toml` header and one `<recipe>.toml` of `[[recipe]]` rows per recipe (#2782); it covers each id a row names.
  The `generated` pack is built in: it covers an id whose props row has a `generator`, a `plane`, `sprite` or `flat`, and it draws them as today, the `[letters]` glyphs included.
  A pack can be narrow, covering one family.
* **The packs form an ordered list, and the first pack covering an id draws it.**
  The loader resolves each prop's pack first and loads only that pack's model, so a table pack later in the list parses none of its models; generator meshes are still built for every prop with a `generator`, as today.
  A `split` row still reads its prop's generator mesh, whatever the order, as its input.
* **Below every pack, a prop draws as a wireframe of its box.**
  It is the existing `wireframe` generator (`open_model_gen/mod.rs`) fitted to the prop's box, which a film's actor with no row already draws as (`fill_open_model_shapes` in `scene/film.rs`).
  Collision, contact and solidity still use the box and the row's flags.
* **The web player ships the packs as a base zip, a film zip and order zips (#2403).**
  The base zip holds every table and the files the default order and the `generated` pack read; `people` has its own zip, fetched for a film that names one of its ids and whose pack is in the order; a pack with files the base lacks (the `kenney` building models behind `generated`) has an order zip, fetched only when the saved order is not the default and holds the pack.
  The page saves the order in `localStorage` and refits in the worker when it changes.
* **The default order is `stunt-gen, sand3d, people, picks, generated, kenney`**, which the owner chose after the picks sheets (his Q11 order was `sand3d, generated, kenney`); `stunt-gen` (then `parts`) joined it first after his go on the port, and the 23 posed people moved from `picks` to their own `people` pack just ahead of it, so the web player can fetch their models only for a film that names one (amended for #2449, #2507 and #2491).
  Today's rows move out of `prop_assets.toml` into two table packs:
  `picks` holds the ids whose model beats a generator by default, the ones the sheets showed better than the generator: the 23 posed people, the towers, the 2 tanks and the 3 hangars (37 ids at acceptance; four control towers went back to new generators in #2488, and the people moved to their own `people` pack in #2491, leaving 10);
  `kenney` holds the 60 ids with no generator (56 named by id rows, and the four props the one `class = "building"` row matches, written out as that row's `ids`, which picks a model by id exactly as the class row did) and the other 218 ids whose model beat a generator (the building, lot, town-block and wall rows: 37 whole models and 181 with a `split` row), which `generated` now covers first, so they draw their generators; a user sees them with `--packs stunt-gen,sand3d,people,picks,kenney,generated`.
  Pack names say when a pack draws, not whose models it holds: `picks` draws Quaternius, Elbolilloduro and Kenney models and `[[composite]]` models built from Kenney placements, and `kenney` holds Kenney's models plus one Poly Pizza model among the moved rows.
  `sand3d` comes after `stunt-gen` and covers only the ids whose family has landed; mixed styles are accepted meanwhile (Q11).
  The `district`, `roads`, `letters`, dress and scatter rows stay in `prop_assets.toml`: they are island features, not models for an id.
  A scatter row applies to whichever mesh won; a dress row applies only over a `generated` mesh, since it stands on the mesh's least-`x` face, which `tunnel:portal` marks as the open face and a pack model need not.
* **The order is chosen in two places that share one parser.**
  `stuntreel --packs stunt-gen,sand3d,people,picks,generated,kenney` and a reorderable list in the web player's settings, saved in the browser, both go through `stunt_scene`'s pack order (its default, its parse and the names of the packs a source holds); a name with no table is an error naming the known packs, and a pack left out of the list draws nothing.
* **A table pack may also hold `[[recipe]]` rows** (amended for #2449): each names one prop `id`, a built-in `recipe` of the `stunt-gen` crate, an optional `seed` (the id by default), a `yaw` of 0 or 2 and the `params` saying what the model is.
  The loader builds the model at load time at the prop's true box size within the `shapes.csv` triangle budget (`stunt_gen::budget`; 200 for an id `shapes.csv` gives no `tris`), snaps and recolours its colours as a baked model's, and covers the id as an `[[asset]]` row would; an id named by two rows of one pack is an error.
  The `stunt-gen` pack ([`data/open/packs/stunt-gen/`](../../data/open/packs/stunt-gen/), one row file per recipe since #2782) holds only recipe rows and joined the default order first after the owner's go (#2449, #2507).
  A `plane` recipe row may give sizes and places, as shares of its box or of a host part, chosen by eye (amended 2026-12-25 for [#3621](https://github.com/neilsh/stunt-reel/issues/3621); [Neil's answer](https://github.com/neilsh/stunt-reel/issues/3621#issuecomment-8080330272), for now).
* **A pack may declare its models pre-oriented**, with `[pack] keep_orientation = true` in its table: the loader then turns them by a row's `yaw` alone, never a quarter to line a model's longer axis up with its box's, a turn that exists for one Kenney or generated model shared by boxes running either way.
  `sand3d` declares it: each of its models is built in its own prop's box ([#2406](https://github.com/neilsh/stunt-reel/issues/2406), D1).
* **Pack models are standard glTF** (Q1f): node hierarchy, smooth corner normals, real sphere meshes, thin geometry for lines.
  They need not mimic SOD opcodes.
  Moving joints (a joint node read into a `MeshJoint`) wait until a pack needs them; until then a pack model is static.

## Considered options

* **A precedence flag on each row** (`over_generator = true`, or a priority number).
  Keeps one table, but the order stays per row and fixed in data; comparing two sources means editing rows, and the CLI and the web player could not reorder without rewriting the table.
* **One merged table with a `pack` column.**
  One file to search, but every pack's rows and composites share one namespace, a pack cannot be shipped or left out of the web zip on its own, and a baked pack's generated rows would be interleaved with hand-written ones.
* **Keep `prop_assets.toml` whole as the `kenney` pack, in the owner's order `sand3d, generated, kenney`.**
  The least data change, but `generated` then covers every picked id before `kenney` does: the 23 posed people would draw as `person:` generator figures again, and the 9 towers, 2 tanks and 3 hangars as grey generator shapes.
  Putting `kenney` whole ahead of `generated` lets every future Kenney row beat a generator; the narrow `picks` pack confines that exception to 37 ids the owner judged better than the generator.
* **A solid box as the floor**, as today.
  Indistinguishable from a deliberate box model, so a gap a pack leaves goes unseen (Q1b).

## Consequences

* With the default order 218 ids change: the building, lot, town-block and wall rows of `picks` draw their generator meshes (the owner judged their models the wrong kind and colour), and `0x0101`, whose row has no generator or flag, draws a wireframe instead of a green box; every other prop draws as before.
  The plan's first phase proves it with `the_default_order_resolves_each_committed_prop_to_its_pack` and a before/after prop sheet of the 218 ids.
* No `split` row resolves under the default order; the code stays, and they draw when `kenney` is ordered before `generated`.
* `prop_assets.toml`'s readers move with its rows: `prop_assets.rs`, `python/scripts/prop_sheet.py`, `island_shapes.py`, `python/stunt_reel/open_coverage.py`, `site_status.py` (the site's coverage counts), the coverage and person tests, [`docs/modern-look.md`](../modern-look.md), [`data/open/props/README.md`](../../data/open/props/README.md) and [`NOTICE.md`](../../NOTICE.md) § Open model packs.
* A sand3d family that lands outranks the `picks` rows for its ids by default; those rows stay for anyone who orders `picks` first, and a later PR drops the ones sand3d covers.
* Reordering in the web player refits in the worker ([ADR 0068](0068-the-web-player-fits-open-models-in-a-worker.md); 1.6-2.4 s as wasm under Node at `a20f587`), while the page keeps drawing the old models.
* A pack's licence and credits travel with it (its `PACK.toml`); a pack the list leaves out still ships in the repository.
* The first phase (#2401) lands the default order `picks, generated, kenney`; `sand3d` joins it, first, with its table (the plan's P3b); `stunt-gen` joins ahead of it in #2507.
  The default skips any of its packs the open-model folder has no table for, so a folder without `packs/` loads, its id-row props drawing generators or wireframes; an order given by name fails on a pack with no table.
  #2396 had since sent 17 Nature Kit rows back to generators, so `kenney` holds 43 ids with no generator, not 60.
* Moving joints and a `show_when` tag for retracted gear are later decisions.
  The planes moved from `generated` to `stunt-gen` `plane` recipe rows for [#3621](https://github.com/neilsh/stunt-reel/issues/3621) (amended 2026-12-25).
