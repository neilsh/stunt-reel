# Open models draw from an ordered list of shape packs

## Status

proposed 2026-12-11 for [#2394](https://github.com/neilsh/stunt-reel/issues/2394); the owner chose the ordered list, the `generated` pack, the wireframe floor, `sand3d` first in the order and the two ways to choose it in the project thread, recorded in the [work folder's decisions](../../work/2026-12/2394_shape-packs/decisions.md) (Q1, Q1b, Q1c, Q1f, Q2, Q11, Q12).
The `picks` pack and its place before `generated` are proposed here, pending the plan's [Q-A](../../work/2026-12/2394_shape-packs/plan.md#open-questions-for-neil); the owner's order (Q11) is `sand3d, generated, kenney`.
The [plan](../../work/2026-12/2394_shape-packs/plan.md) lands it in its first two phases.
It touches open-model drawing only: the `.ALL` path, the only one pixel parity scores, is unchanged.

## Context

An open-model prop (`data/open/props/*.toml`) draws one of four things today, picked in [`prop_assets.rs`](../../crates/stunt-scene/src/prop_assets.rs) (`pick_row` and `apply_prop_assets`) and [`open_model.rs`](../../crates/stunt-core/src/world/open_model.rs) (`open_model_shape`):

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
  A table pack is one file, `data/open/packs/<name>.toml`, of `[[asset]]` rows in today's row form (`id` or `ids`, `models`, `yaw`, `split`, `lots`, `tint`, `texture`, and its own `[[composite]]` rows); it covers each id a row names.
  The `generated` pack is built in: it covers an id whose props row has a `generator`, a `plane`, `sprite` or `flat`, and it draws them as today, the `[letters]` glyphs included.
  A pack can be narrow, covering one family.
* **The packs form an ordered list, and the first pack covering an id draws it.**
  The loader resolves each prop's pack first and loads only that pack's model, so a table pack later in the list parses none of its models; generator meshes are still built for every prop with a `generator`, as today.
  A `split` row still reads its prop's generator mesh, whatever the order, as its input.
* **Below every pack, a prop draws as a wireframe of its box.**
  It is the existing `wireframe` generator (`open_model_gen/mod.rs`) fitted to the prop's box, which a film's actor with no row already draws as (`fill_open_model_shapes` in `scene/film.rs`).
  Collision, contact and solidity still use the box and the row's flags.
* **The default order is `sand3d, picks, generated, kenney`** (proposed, pending Q-A; the owner's Q11 order is `sand3d, generated, kenney`).
  Today's rows move out of `prop_assets.toml` into two table packs, so the default draws every prop as today:
  `picks` holds the 255 ids whose model today beats a generator (74 with a whole model, among them the 23 posed people, and 181 with a `split` row); `kenney` holds the 60 ids with no generator (56 named by id rows, and the four props the one `class = "building"` row matches, written out as that row's `ids`, which picks a model by id exactly as the class row did).
  Every `kenney` model is Kenney's; `picks` also draws Quaternius, Poly Pizza and Elbolilloduro models and the `[[composite]]` models built from them, so its name says when it draws, not whose models it holds.
  `sand3d` is first and covers only the ids whose family has landed; mixed styles are accepted meanwhile (Q11).
  The `district`, `roads`, `letters`, dress and scatter rows stay in `prop_assets.toml`: they are island features, not models for an id.
  A scatter row applies to whichever mesh won; a dress row applies only over a `generated` mesh, since it stands on the mesh's least-`x` face, which `tunnel:portal` marks as the open face and a pack model need not.
* **The order is chosen in two places that share one parser.**
  `stuntreel --packs sand3d,picks,generated,kenney` and a reorderable list in the web player's settings, saved in the browser, both go through `stunt_scene`'s pack order (its default, its parse and the names of the packs a source holds); a name with no table is an error naming the known packs, and a pack left out of the list draws nothing.
* **Pack models are standard glTF** (Q1f): node hierarchy, smooth corner normals, real sphere meshes, thin geometry for lines.
  They need not mimic SOD opcodes.
  Moving parts (a joint node read into a `MeshPart`) wait until a pack needs them; until then a pack model is static.

## Considered options

* **A precedence flag on each row** (`over_generator = true`, or a priority number).
  Keeps one table, but the order stays per row and fixed in data; comparing two sources means editing rows, and the CLI and the web player could not reorder without rewriting the table.
* **One merged table with a `pack` column.**
  One file to search, but every pack's rows and composites share one namespace, a pack cannot be shipped or left out of the web zip on its own, and a baked pack's generated rows would be interleaved with hand-written ones.
* **Keep `prop_assets.toml` whole as the `kenney` pack, in the owner's order `sand3d, generated, kenney`.**
  The least data change, but `generated` then covers the 255 picked ids before `kenney` does: the 23 posed people would draw as `person:` generator figures again, and the 181 split blocks as bare generator masses.
  Putting `kenney` whole ahead of `generated` draws exactly as `picks, generated, kenney` does today, but lets every future Kenney row beat a generator; the narrow `picks` pack confines that exception to today's 255 ids, and whether the exception stands at all is Q-A.
* **A solid box as the floor**, as today.
  Indistinguishable from a deliberate box model, so a gap a pack leaves goes unseen (Q1b).

## Consequences

* With the proposed default order every prop draws as today except one: `0x0101`, whose row has no generator or flag, draws a wireframe instead of a green box.
  The plan's first phase proves this with `the_default_order_resolves_each_committed_prop_as_main_draws_it` and an unchanged prop sheet.
* `prop_assets.toml`'s readers move with its rows: `prop_assets.rs`, `python/scripts/prop_sheet.py`, `island_shapes.py`, `python/stunt_reel/open_coverage.py`, `site_status.py` (the site's coverage counts), the coverage and person tests, [`docs/modern-look.md`](../modern-look.md), [`data/open/props/README.md`](../../data/open/props/README.md) and [`NOTICE.md`](../../NOTICE.md) § Open model packs.
* A sand3d family that lands outranks the `picks` rows for its ids by default; those rows stay for anyone who orders `picks` first, and a later PR may drop the ones nobody orders.
* Reordering in the web player refits in the worker ([ADR 0068](0068-the-web-player-fits-open-models-in-a-worker.md); 1.6-2.4 s as wasm under Node at `a20f587`), while the page keeps drawing the old models.
* A pack's licence and credits travel with it (its `PACK.toml`); a pack the list leaves out still ships in the repository.
* Moving parts, a `show_when` tag for retracted gear, and an articulated-planes pack are later decisions; planes stay with `generated`.
