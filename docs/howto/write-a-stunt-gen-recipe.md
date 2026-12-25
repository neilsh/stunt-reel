# Write a stunt-gen recipe family

A family is one `Recipe` in `crates/stunt-gen/src/recipes/`, drawing every prop id of one kind (a bridge, a fence or a vessel), and its `[[recipe]]` rows in its own file [`data/open/packs/stunt-gen/<recipe>.toml`](../../data/open/packs/stunt-gen/), one per id, ascending by id.
This guide takes you from a family's ids to a merged pull request.
The API is in [`crates/stunt-gen/README.md`](../../crates/stunt-gen/README.md) and the look rules are in [Open models](../open-models/README.md); this page is the order of work and what a plan must say.
[`recipes/bin.rs`](../../crates/stunt-gen/src/recipes/bin.rs) is the worked example for a small family, [`recipes/bridge.rs`](../../crates/stunt-gen/src/recipes/bridge.rs) for a many-kind one, and [`recipes/building/`](../../crates/stunt-gen/src/recipes/building/mod.rs) for a kind-based one.

## 1. Where new geometry goes

Any new or changed model shape for an open-model row is a `stunt-gen` recipe, never code in the legacy [`open_model_gen`](../../crates/stunt-core/src/world/open_model_gen/mod.rs) or `open_model_person.rs` ([ADR 0072](../adr/0072-new-procedural-open-models-consolidate-in-stunt-gen.md)).
`open_model_gen` keeps only four kinds of change:

- **Rebinding** a `data/open/props/` row, as data alone, to an existing generator.
- **A narrow defect fix** that leaves the generator's other users unchanged; check its other rows.
- **A ground mark** (`GroundKind`) on painted faces, moving no geometry, colour or row.
- **A night-gated glow** (`EmissiveMaterial::night`) on painted faces, moving no geometry, colour, row or day frame.

A fix that redraws a shape (new pieces, new proportions, a new look) is a recipe, even for an id the old generator draws.
[ADR 0072](../adr/0072-new-procedural-open-models-consolidate-in-stunt-gen.md) records this rule and its dates.

## 2. Use the current names

| Use | Not the old |
|---|---|
| `[[recipe]]` rows, `recipe = "..."` | `[[template]]`, `template = "..."` |
| `data/open/packs/stunt-gen/<recipe>.toml`, the `stunt-gen` pack | `parts.toml`, the `parts` pack; the one-file `stunt-gen.toml` |
| `register_recipes!`, `Recipe`, `src/recipes/` | `register_templates!`, `Template`, `src/templates/` |
| `crates/stunt-scene/src/packs/stunt_gen_gates.rs` | `parts_gates` |
| the kind-only `building` recipe | `building_kind` and the masses form |
| `OpenModelMesh::joints` | `OpenModelMesh::parts` |
| `src/parts/`: reusable sub-builders only | `src/parts/` as the home of whole-prop builders |

A plan or issue text that still carries an old name is stale: rewrite it before planning.

## 3. Look first

```bash
mise run prop-sheet -- --ids <ids> --out build/scratch/F-today.png
mise run open-compare -- --ids <ids> --out build/scratch/F-frames
```

Both need `SUPERSET.ALL` (`mise run film:archive -- superset`), and `open-compare` also needs the shape catalog under the data root (`mise run shape-catalog -- --films all`).
Look at the game shape on each sheet and write one line per group of ids: what it is, its outline, its colours and the markings a person would name it by.
Those lines become your recipe's `kind` values.
Prop-sheet and `shape-views` pictures are for looking at, not measuring.

### Before you call a shape uncertain or ask Neil

Run these checks first; in the 2026-12-19 review of the uncertain game shapes, several were settled by one of them.

1. Neighbours:
   for a shape no film draws or whose kind is unclear, put the ids `id-2` to `id+2` on one sheet beside it.
   `mise run prop-sheet -- --ids <ids>` draws only ids that have a `data/open/props/` row and drops the rest without an error, so check its "N props" count; for an id with no row use `stuntreel shape-views --archive <SUPERSET.ALL> --shapes <first>..=<last> --out <dir>` ([inspect a shape](inspect-a-shape.md)).
   [`data/open/far-shapes.csv`](../../data/open/far-shapes.csv) says which shape replaces which: a `far` id is drawn from a distance in place of its `finer` ids (`mise run shape:tables -- far`, #2918).
   Find your ids in both columns.
2. Both faces of a flat sign or board:
   look at `front` (from `+z`) and at `back` (from `-z`), because lettering can be on the face the default views never show, as on the ferry sign `0x0390`, whose words are on `-z`.
   The blind grade's `same-lettering` verdict, defined in [Likeness](../open-models/README.md#likeness), is the risk.
3. An `iso` view of a 3D prop:
   add `iso` (from `+x, +y, +z`) before asking, because orthographic views can hide structure that a three-quarter view shows, such as the bucket and shovel of the sandbox `0x3F37` or the crossbar and rope of the gallows `0x4036`.
4. Films:
   look for the id in the `shapes` column of [`data/films/catalogue.csv`](../../data/films/catalogue.csv) and show a frame with the question (`mise run open-compare`, § 8), checking the row's `hosting` column before linking a film.
   `open-compare` prints "not on screen in catalogued films" for a shape no film draws.

`--views` defaults to `top,side,front`.
`stuntreel shape-views --archive <SUPERSET.ALL> --shapes <ids> --out <dir> --views front,back,iso` draws them.
`mise run prop-sheet -- --ids <ids> --views front,back,iso` draws them for each prop beside its original shape.

## 4. Write the row contract

A row names what the object is and the recipe decides how to build it.

```toml
[[recipe]]
id = 0x058A
recipe = "bridge"
params = { kind = "footbridge" }
```

- `id`, `recipe`, `params` are required; `seed` defaults to the id; `yaw` is 0 or 2 ([`prop_assets/rows.rs`](../../crates/stunt-scene/src/prop_assets/rows.rs) rejects odd turns).
- A new family's `params` uses `kind` (a snake_case enum of the family) and may add family-specific fields such as `front`, `style`, `features`, `paint` and `trim`, named and chosen by eye; `seed` stays a row field.
  The older `tree` recipe predates this and takes `species`, `lobes` and colours instead.
  A row never gives a piece's size or place.
  A `plane` row may give sizes and places, as shares of its box or of a host part, chosen by eye (the owner accepted this for the plane rows, 2026-12-25, [#3621](https://github.com/neilsh/stunt-reel/issues/3621)).
- Colours, counts and boxes are chosen by eye from the prop sheet, never read from the game shape.
  A value read off a game shape's faces or vertices (a face dump, a copied face colour, a fraction measured off faces) needs Neil's recorded approval (asked on a decision card, linked in the PR body) and a line in `NOTICE.md` § Game-derived data before it merges ([provenance](../open-models/provenance.md), #2507).
- Colours land in the island palette, where the only yellow anchor is school-bus yellow (entry 95) and some dark browns snap blue ([colour](../open-models/README.md#colour)); check each on the sheet.
- Take role colours from [`swatch`](../../crates/stunt-gen/src/colour.rs).
  A local constant is allowed only for a per-prop likeness colour or a colour no role names, with a comment saying why.
  Vary with `swatch::X.darker(..)`/`.lighter(..)` or row values.
  Add a role when a second recipe needs it.
  A level face below the eye in a water-ramp blue (entries 136-143) draws as rippling water in the modern look, so mark it with `Model::ground`: `GroundKind::Water` for water, `GroundKind::Plain` for paint ([ground](../open-models/README.md#ground)).
  Mark painted ground (grass, sand, dirt, road, paving) the same way, with `Model::ground_swatches` where every face in those colours is ground.

## 5. Write the recipe

1. Add `crates/stunt-gen/src/recipes/<family>.rs` implementing `Recipe { NAME, FLOOR, FIT, Params, build, fit, check }`, and add the module to [`recipes/mod.rs`](../../crates/stunt-gen/src/recipes/mod.rs).
2. Add the type to the `register_recipes!` list in [`recipe.rs`](../../crates/stunt-gen/src/recipe.rs); it generates `RECIPES`, `build_row` and `check_row`.
3. Write the recipe's tests with `testing::check_recipe`, one `RecipeCase { label, params, toml, flat }` per row ([`testing.rs`](../../crates/stunt-gen/src/testing.rs)), plus focused tests for what is unique to the family.
   A new recipe sets `const FIT: FitMode = FitMode::Exact`, building its model in the box's own metres ([size rule](#size-rule)).
   A recipe that moves to `Exact` in parts overrides `fit(params)` with a `match` on its `kind`; `check_recipe` then takes one call per fit.
   A kind whose pieces do not centre themselves or stand on the floor calls `Model::seat` once everything, lamps and decals included, is in the model.
   Seating never scales: it is for a model built off-centre, not a cure for a wrong size.
   A kind that cannot pass `check_recipe`'s made-up boxes (4 × 6 × 4 m and two long ones) is tested with `testing::check_rows` instead, giving each case its committed rows' boxes and `(tris, placed)`.
   An `Exact` mesh there is checked as `check_recipe` checks it: a standing model that is short, or off-centre without reaching more than 5% past a side, passes and is left to the pack gates, which know the row's `off_size`.
4. Spend the triangle budget with `Model::try_add`; a recipe reads its budget from `site.budget()`, which the loader computes with `stunt_gen::budget(tris, placed)`, where `tris` is the row's in `shapes.csv` and `placed` its `near` there plus its `placed` in `far-shapes.csv`.
   `check_recipe`'s `row_budgets` pairs are those `(tris, placed)` values.

### Size rule

The pack gates hold each row's model to its prop's box ([`fit.rs`](../../crates/stunt-gen/src/fit.rs)).

- Width, height and length are each within 5% of the box's, no side reaches more than 5% past it, and the middle is within 5% of the box's in `x` and `z`.
- The floor is the box's, to 1 mm.
- A `flat_tile` row or zero-height prop meets the box's sides to 1 mm and is either flat or as high as its box, to 5%.
- A row further off names a table at the top of its file with `off_size = "cable"`, shared by rows alike:

  ```toml
  [off_size.cable]
  reason = "A main cable is thinner than its box."
  x = [0.25, 0.4]
  ```

  The pair is the least and greatest share of the box's side; a share above 1.05 also widens the reach.
  Nothing excuses the floor, the middle or a flat tile, and a row that no longer needs an axis fails.

A piece that meets a neighbour needs its own seam test when its size changes.

#### See which rows miss their box

`mise run open-model:sizes` builds each row as its recipe does today and again at `FitMode::Exact`, and prints a line per recipe.
Its counts put each row in one of `exact` (built that way already), `fit`, `seat` (fits once centred and stood on the floor) or `off`.

1. `mise run open-model:sizes -- --recipe tree` lists the rows, the furthest moved first; `--kind pine,palm` narrows it.
   Fix or seat what faults.
   A row marked `seat` loses a floor, middle or reach fault once centred and grounded, and may still be the wrong size.
2. `-- --recipe tree --draft` prints `[off_size.<name>]` tables for sizes that are deliberate: write each one's reason.
   Paste a draft only in the change that flips its rows to `Exact`, since a row that still stretches does not need its table and fails the gate.
3. Draw the listed rows, if `--ids` lists any: `mise run prop-sheet -- --ids "$(mise run open-model:sizes -- --recipe tree --ids | tail -n 1)"`.
   The list holds each row with a fault or with a corner that moves over 1% of its box's longest side.

The move compares today's model with the exact one for the code as it stands, so the ids a redraw changes come from `mise run open-model-audit -- select --since <rev> --out <dir>`.
It is measured before any seating.

### Build in the final orientation

Build the model in its box's orientation, at `yaw` 0 or 2, with a strict long axis.
[`data/open/rules/square-meshes.toml`](../../data/open/rules/square-meshes.toml) lists only generated-pack generators and may only shrink, and a recipe row is never listed there.
A pack gate fails on a new or larger visible overlap of two faces of different colours in one plane: [`stunt_gen_overlaps.rs`](../../crates/stunt-scene/src/packs/stunt_gen_overlaps.rs) states the rule and what it cannot find.
[`data/open/rules/coplanar-overlaps.toml`](../../data/open/rules/coplanar-overlaps.toml) lists the rows that did when the gate was added, and may only shrink: a redraw that fixes a listed row takes its line off.
A recipe mesh whose horizontal sides tie (within 0.05% of the longer, in a box at least 1.5:1) passes both axis gates, so its long axis is checked on the sheet alone: give it a strict long axis ([orientation](../open-models/orientation.md)).
Check one id on the sheet before writing the others.

### A decal or a raised part

For each piece that lies on another, choose one:

1. **Painted on**: a stripe, a window or windscreen flush with its wall, a badge, a grille, camouflage, a sign's symbol, a lane line, an arrow slit, a dark doorway painted on a wall.
   Make it flat.
2. **Really stands out**: a sill, frame, keystone, rib, kerb, lamp, light bar, wheel hub, roof rack, handrail, plank.
   Keep it a solid of its own.
3. **Two solids in one plane**: cut or move one.
   They flicker, and a decal does not cure it.

Never stand a thin slab or a floating quad off a face to fake paint: it looks raised close up and flickers far away.

There are two ways to make a mark flat:

- **A decal**, the usual one, on any face already in the model.
  `Model::try_decal(budget, frame, reach, ring, colour)` lays a convex `ring`, in `frame`'s `(s, t)` coordinates, on the faces that face the frame's way (within 60°) and lie within `reach` metres of its plane.
  [`parts::mark`](../../crates/stunt-gen/src/parts/mark.rs) places a ring by the shares of a box, and says how a mark and its piece are paid for together.
  Keep `reach` just over the real gap, or the mark also lands on a solid inside the wall.
- **Painting the wall itself** with [`parts::bands::paint`](../../crates/stunt-gen/src/parts/bands.rs), for rectangles on a wall the recipe builds as a rectangle.
  Use it for rows the island repeats many times, `town_block` above all: the modern look draws repeated models instanced, but not their decals.

[`recipes/vehicle/car.rs`](../../crates/stunt-gen/src/recipes/vehicle/car.rs) (the race sedan's stripes) is the worked example.

A redraw runs the tool that lists raised faces on its rows and reads each recipe it touches:

```bash
RAISED_RECIPES=vehicle,windmill cargo test -p stunt-scene --lib print_raised_faces -- --ignored --nocapture
```

Without `RAISED_RECIPES` it prints every row.
It only says where to start: a sill and a stripe look the same to it, and it [misses some marks](../../crates/stunt-scene/src/packs/stunt_gen_overlaps.rs).

Lay decals after the faces they mark are in the model, and after any `warp`; a later decal draws over an earlier one.
A decal takes the look, corner normals and material of the face under it, or `try_decal_as` names another look.
It takes that face's sheen too, so lay glass before the recipe's `Model::sheen` calls, which then mark it by its own colour, or call one for the glass after laying it.
It joins the turning part it lies on, and a ring across two parts is refused.
All of it is added or, when the budget cannot pay, none; a ring that touches no face fails the recipe's test.

### Delegate the code

Once each kind's pieces are chosen, write them as a table of solids, box shares and colours, one row per piece in budget order, and hand the code, rows and tests to the `light` model through [opencode](../harness/opencode.md#delegating) ([models](../harness/models.md)).
When the brief also retires an `open_model_gen` generator, list every touched crate's `cargo clippy -p <crate> --all-targets` in its checks: in #2802 a delegate ran the listed ones and left a `stunt-core` lint ([models](../harness/models.md#notes)).
The table, the pictures, the grade and the review stay with the lead.

## 6. Reuse parts, add shared ones

Reuse what `crates/stunt-gen/` already holds before writing geometry in the recipe: `Profile`, `Box3`, `Frame`, `Layout`, `Path`, the Bezier `quadratic` and `cubic`, `Canvas`, `Joint`, `Look::NightLit` (amber at night), `Look::Emissive` (any colour), `Look::Windows` (the modern look's windows), the `solid::{ball, prism, tube, strip, taper_box}` constructors, and the parts under `src/parts/` (`bands`, `front`, `roof`, `wall`, `ramp`, `stilts`, `tiers`, `sawtooth`, `symbol`, `text`, `curved_band`, and the structural `post`, `planks`, `railing`, `truss`, `cable` and `arcade`).
Read the README's [module table](../../crates/stunt-gen/README.md#current-public-surface-cratesstunt-gensrc) at the current head; it is the list.

A shape that two or more recipes use goes in `src/parts/`, in the first port that needs it.
A part that is not on main yet (hull, lot, open shell) is added by the family's PR or by the shared-parts issue it names; the plan says which.
Spin a shape round one axis with `Solid::revolve`; `Solid::loft` other rings, round ones from `Round::ring`.
Bend a tube along a curve with `Solid::sweep` (note its limits), not loose beams.

## 7. Bind the rows

`stunt-gen` is first in `PackOrder::DEFAULT` (then `people`, `picks`, `generated`, `kenney`; [`packs/mod.rs`](../../crates/stunt-scene/src/packs/mod.rs)), so a new `[[recipe]]` row wins.
In the same PR, drop `generator` and `yaw` from its `data/open/props/` row, unless a kenney `split` row needs them.
A pull request that ports or redraws a near shape binds its far versions too, in every chain below it.
A far row copies its near row's `recipe`, kind and, for `building` and `islet`, its seed (a legacy far row, the `generator` and, where the sheet needs it, the `yaw`).
`tests/test_far_shapes.py` fails until [`far-twins/`](../../data/open/rules/far-twins/README.md) lists exactly the ids that do not match, so remove the lines you fix; the failure names the family file each id belongs in.
The per-pack counts are derived, not pinned (#2781): `cargo test -p stunt-scene --lib print_default_order_pack_counts -- --ignored --nocapture` prints them for the PR body.
A `data/open/props/` row with a `generator`, or with no recipe row, must sit in the file `group_of` ([`open_props.py`](../../python/stunt_reel/open_props.py)) names; `tests/test_open_props.py` checks it.

### Files a family PR touches

A family PR's rows and code sit in files of its own, so parallel family PRs meet only in the two name-ordered lists below and in the `data/open/props/` group files whose rows they retire (#2780):

- its recipe module, `crates/stunt-gen/src/recipes/<name>.rs` or `<name>/`;
- its row file, `data/open/packs/stunt-gen/<name>.toml`: only `[[recipe]]` rows whose `recipe` is `<name>`, ascending by id, with the family's notes in the file's header comment rather than a new bullet in `data/open/props/README.md`;
- the `data/open/props/` rows it retires.

It also adds one line each to `register_recipes!` (`recipe.rs`) and `recipes/mod.rs`, which stay one entry per line in name order.
A change to a shared part, gate or the loader lands first in its own small PR.
The loader refuses a row in another recipe's file, ids out of order, and an id in two files (`parse_pack_dir` in [`prop_assets/rows.rs`](../../crates/stunt-scene/src/prop_assets/rows.rs)).

## 8. Show three sample rows first

A new family goes up as a draft PR with three rows (a common one, a mid one and an unusual one) and waits for Neil's recorded go before any other row is drafted ([three sample rows](../open-models/README.md#three-sample-rows-first), #2740).

```bash
mise run open-compare -- --ids <three ids> --out build/scratch/F-sample
```

Attach the PNGs to the issue and in the project thread; a row no film draws is listed as "not on screen in catalogued films".
Blind-grade the three rows with a cheaper grader and get a fresh Opus critique before posting them, and put the grades on the go card and in the PR body ([how-to](blind-grade-open-models.md#grade-a-new-familys-sample)).
An approved row whose drawing changes later is shown to Neil again.
A change request is answered with a new sample of the same three rows.

## 9. Grade blind, then attach the evidence

After the go, draft the rest and grade by [Blind-grade an open-model PR](blind-grade-open-models.md): a fresh Opus `sheet-grader` grades the final round over every id the diff changes, and Haiku `xhigh` or dsh may grade earlier rounds, labelled non-final (#2739, #2509).
Sonnet never grades.
A `too-close` row is fixed or waived by Neil's recorded answer; a row with another non-`ok` verdict is fixed or carries a `Waived:` line with a reason.

Attach as PNGs in the project thread, and link or embed the prop sheet in the PR:

- a prop sheet beside the game shape (`mise run prop-sheet -- --ids ...`);
- `mise run open-model-stills`, each film's game render beside ours;
- game-versus-ours film frames, same frame, for films that show the shape (`mise run open-compare`).

## 10. Pass the budget gate, then delete the legacy family

`--wasm` needs `mise run wasm-player` first.
A deliberate growth past the gate is waived in the PR body, which the gate reads with `--body-file`.

```bash
mise run open-model-budget -- --wasm --save build/open-model-budget/main.json   # on main
mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate
```

Report load and bytes in the PR body; [budget](../open-models/budget.md) says what gates.

Delete a legacy generator only in the family-sized PR that replaces its last consumer, after this checklist for the affected ids and pack orders:

- [ ] Author the replacement `[[recipe]]` rows in `data/open/packs/stunt-gen/<recipe>.toml` in final box orientation (`yaw` 0 or 2), never relying on odd legacy `yaw` values.
- [ ] Verify `dress` and `split` behaviour both when `stunt-gen` wins and when `generated` wins, including scene shapes that stand on a mesh face.
- [ ] Verify the default order, `stunt-gen` alone, `generated` alone and every affected alternate order (`kenney` before `generated` where `split` rows are involved).
- [ ] Run the pack gates (`stunt_gen_gates`, `stunt_gen_overlaps`, `axis_gates`), the open-model shape tests and the affected `data/open/props/*.toml`, `data/open/rules/*.toml` and `data/open/rules/far-twins/*.toml` checks.
- [ ] Check odd `yaw` rows and orientation-sensitive props against the replacement rows in final orientation.
- [ ] Remove the dispatcher entry, the name from `GENERATORS` and the other generator-name tables (`LETTER_NAMES`), its `square-meshes.toml` line and any tie-gate allowlist row in the same PR; leave no dead entry.
- [ ] Generate the prop sheet, the open-model stills and film frames, and record the per-row blind grades and waivers.
- [ ] Run the budget gate above.
- [ ] Delete the family only when the replacement rows cover every affected id.

## 11. What a plan must contain

This applies to the plan of every open-model issue labelled `status:needs-plan` after the #2627 consolidation (the #2330-#2362 audit fixes, #2520-#2525, #2591 and #2593).

A plan, or the plan section of the issue, carries this block, filled in, before it goes for review.
A line that does not apply says `none` and why; the reviewer sends back a plan with the block missing or a line empty.

```markdown
## Consolidation

- **Recipe:** <new or existing recipe name>; kinds: <kind values this family adds or uses>.
- **Boundary:** <stunt-gen recipe | open_model_gen rebinding only | open_model_gen narrow defect fix, with the other users checked | open_model_gen ground mark | open_model_gen night glow>.
- **Row contract:** <the params a row gives>; no sizes or places; every value chosen by eye, or <value> with Neil's recorded approval linked in the PR body and its NOTICE.md line.
- **Far versions:** <the far ids that replace these rows, from `data/open/far-shapes.csv`, and how each is bound or waived, or none>.
- **Orientation:** built at yaw 0 or 2 with a strict long axis, checked on the sheet.
- **Sample ids:** <common id>, <mid id>, <unusual id>; drawn with `mise run open-compare -- --ids ...`; blind-graded by a cheaper grader, then Opus-critiqued; PR is a draft with its `Sample round` until Neil's go.
- **Parts reused:** <existing parts>. **Parts added:** <new `src/parts/` items and which recipe also uses them, or none>; added by this PR or by issue #<n>.
- **Tests:** `testing::check_recipe` with one `RecipeCase` per row, plus focused tests for what is unique to the family.
- **Binding:** <pack order effect; `data/open/props/` rows touched and their `group_of` file; `generator` dropped; per-pack counts from `print_default_order_pack_counts` in the PR body>.
- **Legacy retired:** <generator names, dispatcher entries, tie lines and `GENERATORS` entries removed, with the checklist of § 10 run, or none>.
- **Grade:** final round fresh Opus `sheet-grader` over every changed id; earlier rounds <Haiku xhigh | dsh | none>.
- **Evidence:** prop sheet, `open-model-stills` and game-vs-ours film frames attached as PNGs.
- **Budget:** `mise run wasm-player` first; `mise run open-model-budget -- --wasm --baseline build/open-model-budget/main.json --gate`.
```

## Evidence

- **Boundary:** Neil, 2026-12-17, in the project thread; ADR 0072 is the freeze.
- **Names:** #2657 (the rename), #2638 (the recipes folder), #2576 (kind-only `building`).
- **Neighbour, back-face, `iso` and film checks:** the 2026-12-19 planning of the eight `area:stunt-gen` issues #2273, #2332, #2333, #2345, #2354, #2355, #2361 and #2362 with Neil: many uncertain 0-film shapes were far-LOD twins of a nearby id (#2345's decisions), and `0x3F37` was confirmed on a three-quarter view (#2362's decisions) and `0x4036` on 3D views (#2361's).
- **Sample rows and row contract:** #2740, #2559, #2507.
- **Grading:** #2509 and #2739.
- **Budget:** #2510.
- **Deletion checklist:** the #2627 consolidation plan, restated with current names.
