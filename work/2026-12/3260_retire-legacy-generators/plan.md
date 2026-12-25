# Retire the legacy generators plan

Base `2c6a83e`.
The generators are `crates/stunt-core/src/world/open_model_gen/`, frozen by [ADR 0072](../../../docs/adr/0072-new-procedural-open-models-consolidate-in-stunt-gen.md).
Slices 1 to 4 change nothing in the default pack order and need no grade: their PRs say `Blind grades: none — no prop draws differently`.
Slice 1 does change orders that put `generated` before `stunt-gen` or leave `stunt-gen` out, and its PR must say so.
Later slices redraw shapes, so each needs blind grades, and a new family needs Neil's go.

## Where it stands

`data/open/props/` has 2,463 rows, and 1,989 name a generator.
Under the default order `stunt-gen, people, picks, generated, kenney`:

| Rows with a generator | Count |
|---|---|
| Already drawn by another pack (`stunt-gen` 723, `people` 23, `picks` 2) | 748 |
| Letters, which draw committed glyphs and use the generator only as a placeholder | 179 |
| Really drawing a legacy shape | 1,062 |

The 1,062 by family:

| Family | Rows | Names | Family | Rows | Names |
|---|---|---|---|---|---|
| `flat` | 310 | 188 | `ship` | 28 | 14 |
| `plate` | 113 | 1 | `prop` | 27 | 27 |
| `flag` | 91 | 46 | `tree` (forest edges) | 24 | 12 |
| `scenery` | 82 | 55 | `sign` | 20 | 13 |
| `hill` | 66 | 40 | `building` | 17 | 6 |
| `sphere` | 47 | 1 | `tower`, `marker` | 15 each | 7, 13 |
| `town_block` | 33 | 14 | `rock` | 13 | 2 |
| `bridge` | 28 | 6 | the rest | 10 or fewer each | |

These stay:

- Planes, which stay under `generated` by [ADR 0069](../../../docs/adr/0069-open-models-draw-from-an-ordered-list-of-shape-packs.md).
- `person:` generators.
  The `people` pack is a separate web download, and the web player draws the generator until it arrives.
- `wireframe`, the floor every order ends in.

## What the trials showed

Each prop and its built shape was hashed under six pack orders before and after each change, in a scratch clone.

- **Stripping covered rows:** no hash changed in the default order, `stunt-gen` alone, or the documented `stunt-gen,people,picks,kenney,generated`.
  Orders that put `generated` before `stunt-gen` now draw the recipe instead.
  `generated` alone draws the floor for those rows, as it does for 415 ids already, so 995 in all.
- **Rows it must skip:** 143 of the 723 also have a `split` row in `kenney.toml`, which cuts up the generator's mesh and fails to load without it.
  That leaves 580 rows.
- **Letters:** replacing the letter meshes with the floor changed no letter in any of the six orders.
- **Dead code:** the strip leaves 110 names in `GENERATORS` with no row, not counting a base name whose `:z` or `:t` variant has one.
  Removing the unused trees took 660 lines, tests included, from `lowpoly_tree.rs`.
  Removing 30 other names took about 880 non-test lines.

## Slice 1: drop the generator from the 580 covered rows

`model-tier: medium`.
Blocked by: [#3262](../3262_split-prop-assets/plan.md) slice 1, and better after its slice 2.

1. Remove the `generator` and `yaw` lines of each prop whose id has a `[[recipe]]` row under `data/open/packs/stunt-gen/` and no `split` row in `data/open/packs/kenney.toml`.
   Run this once from the root.
   At the base it prints `1140 178 580 613`: recipe ids, split ids, generators removed, lines removed.
   If `main` has moved, put the new numbers in the PR.

```python
import pathlib, re, tomllib

OPEN = pathlib.Path("data/open")
recipe = {
    row["id"]
    for path in (OPEN / "packs/stunt-gen").glob("*.toml")
    for row in tomllib.loads(path.read_text(encoding="utf-8")).get("recipe", [])
}
kenney = tomllib.loads((OPEN / "packs/kenney.toml").read_text(encoding="utf-8"))
split = {i for r in kenney["asset"] if r.get("split") for i in r.get("ids", [r.get("id")])}
rows = lines = 0
for path in sorted((OPEN / "props").glob("*.toml")):
    kept, ident = [], None
    for line in path.read_text(encoding="utf-8").splitlines(keepends=True):
        if line.startswith("[["):
            ident = None
        if found := re.match(r"id = (\S+)", line):
            ident = int(found[1], 0)
        if ident in recipe - split and re.match(r"(generator|yaw) = ", line):
            lines += 1
            rows += line.startswith("generator")
            continue
        kept.append(line)
    path.write_text("".join(kept), encoding="utf-8")
print(len(recipe), len(split), rows, lines)
```

2. In `test_every_row_is_in_its_group_file` (`tests/test_open_props.py`), exempt a row that has no `generator` and has a recipe row: it stays in the file it is in.
   Without this, 347 rows count as misplaced, because `group_of` files a row by its generator.
   Say so in `group_of`'s docstring and in `data/open/props/README.md` under "Where a row goes".
3. In `test_animal_rows_name_an_animal_generator`, accept an id that has a recipe row.
4. Remove the names `axis_gates::no_new_generator_relies_on_the_tie` reports from `data/open/rules/square-meshes.toml`.
5. Update four tests of `prop_assets`:
   - `picks_and_kenney_split_the_old_id_rows_by_generator`: the `people` and `picks` ids with no generator become `0x060C`, `0x063C`, `0x063E` and `0x3E29`, and the count of `kenney` ids with none rises.
   - `pilot_arched_bridges_*` and `migrated_recipe_rows_*`: a stripped case has no generator, so `generated` alone gives the floor and an order with `generated` first gives the recipe.
   - `the_corner_hedge_stands_on_its_games_sides`: test the mesh `apply_prop_assets` gives `0x3F15` in the default order, which passed in the review's trial.
6. In `docs/howto/write-a-stunt-gen-recipe.md`, change line 130 and the **Binding** line of § 11: a new recipe row drops the prop's `generator` in the same PR unless a `split` row needs it.

**Proof:** `print_default_order_pack_counts` gives the same counts before and after (`generated` 1,296, `stunt-gen` 1,140, `people` 23, `picks` 2, `kenney` 2 at the base); `print_stunt_gen_pack_digests` is unchanged; `mise run open-model-stills` images are byte-identical (it needs the kit and films from the data root; without them, say so in the PR); `mise run check`.
No other Rust or Python test failed in the trial.
**Conflicts:** 24 files under `data/open/props/`.
On a conflict take `main` and rerun the script.

## Slice 2: letters keep names, not meshes

`model-tier: light`.
Blocked by: **Neil's OK** (see Decisions).

- In `open_model_gen/letters.rs`, make `mesh(name)` return `LETTER_NAMES.contains(&name).then(super::wireframe)`, and delete `GLYPHS`, `LETTER`, `glyph`, `letter` and the imports this leaves unused.
  Correct the module comment: a letter with no model draws the wireframe floor.
  The file goes from 354 lines to about 104.
- Keep `LETTER_NAMES` and its layout: `python/scripts/letter_glbs.py` and `tests/test_open_props.py` read it as text.
- Delete `a_letter_fills_only_its_glyph` in `open_model_gen/mod.rs` and every test in `letters.rs` but `an_unknown_letter_has_no_mesh`.
  In the scene test `a_letter_prop_*`, a letter with no glyph now keeps the floor instead of its block letter; update its wording.

**Proof:** all 90 glyph files exist, so no letter reaches the floor; stills of a film with letters are byte-identical; `mise run check`.

## Slice 3: delete the unused trees

`model-tier: medium`.
Blocked by: slice 1.

- In `lowpoly_tree.rs`, keep `strip:palms` and the `edge` layouts with what they use (`round_variant`, `Recipe`).
  Delete the other layouts and their tests.
- `plants.rs` uses `Tris`, `V`, `add`, `fit`, `sub` and `sweep_tube` from this file; keep them.
- Remove the names from `GENERATORS`.
- Check the `NOTICE.md` line about the ported tree code.
  If ported code remains, keep the line and the licence text and correct the list of trees; if none remains, ask Neil before removing the credit.

**Proof:** slice 1's, plus the `stunt-gen` tests.

## Slice 4: delete the other dead names

`model-tier: medium`.
Blocked by: slice 1.
Independent of slice 3 apart from `GENERATORS`.

- List the names in `GENERATORS`, and those only a dispatch arm holds (such as `bin:trash` and `trough`), that no prop row uses.
  Keep `wireframe`, the `person:` and `animal:` names, which are built from tables, and a base name that a used `:z` or `:t` variant builds on.
- Remove each name's dispatch arm, then the functions the compiler reports unused.
  About 41 names sit in shared or parametrised arms and need a small edit instead of a deleted line.
- Whole families that go: `ramp`, `egg`, `bird`, `helicopter`, `balloon`, `paraglider`, `windmill`, `camera_rig`, `bin`, `trough`, `blocks`.
- Tests that use a dead name as sample data need another: `open_model.rs` and `island_features.rs` (`helicopter`; build a small jointed `OpenModelMesh` by hand), `nature.rs`, `tunnels.rs`, and the pins in `crates/stunt-gen/tests/baseline.rs`.
  Delete a pin only when its generator is gone.
- If the diff passes about 1,500 lines, split it by module.

**Proof:** slice 1's.

## Slice 5: free the 143 split rows

`model-tier: medium`.
Blocked by: slice 1 and **Neil's answer**.

These ids draw a recipe by default, and their generator lives on only for the order that puts `kenney` before `stunt-gen`.

- **(a) Recommended:** drop them from the `split` rows, so they draw the recipe in every order that has `stunt-gen`, and the floor in one without it.
  This changes the look only in non-default orders.
- (b) Save the mass boxes and ground triangles as data.
  All 178 split props hold 503 boxes and 1,968 triangles.
  The look stays and a new data format arrives.
- (c) Keep the generators.

Then strip the 143 rows as in slice 1, update the `kenney` counts in `picks_and_kenney_split_*`, and give the three `prop_assets` tests that use `lot:house` as a sample another name.
This frees nine names, among them `building:tower:grey` and `lot:house`.
The other 35 split rows wait for their family's redraw.

## Later slices: one family each

Superseded by [plan-family-redraws.md](plan-family-redraws.md), which plans each family; the table below is the first sketch.

Each is a [recipe issue](../../../docs/howto/write-a-stunt-gen-recipe.md) with the § 11 `Consolidation` block, a sample round with Neil's go, blind grades, and the § 10 checklist.
It drops the family's `generator` lines and deletes its code in the same PR.
Tier `medium` once its samples are approved, `heavy` for the sample round of a new family.
Before filing one, check #3198 and #3056: rows they track are redrawn there, and only the deletion is left for this issue.

| Order | Family | Rows | Needs first |
|---|---|---|---|
| 1 | `plate`, `sphere` | 160 | One name live in each: the most rows for the least drawing |
| 2 | `flag`, `sign` | 111 | One recipe with patterns as params |
| 3 | `flat` | 310 | Extend the `flat_tile` recipe; one PR per group (tile, fill, air, plan, then the rest). Large plan marks may be better as data; decide on the samples |
| 4 | `hill`, `crater`, `mound` | 79 | Neighbour and ground-edge checks in film frames |
| 5 | `scenery` | 82 | What #3198 leaves |
| 6 | `town_block`, `lot`, `building` | 54 | Slice 5, and the 35 remaining split rows |
| 7 | `ship`, `prop` | 55 | First replace `WEAPON_GENERATORS` in `crates/stunt-cli/src/cad_export/mod.rs` with ids in `WEAPON_IDS`, or the export stops refusing weapons |
| 8 | `tree` edges, `bridge`, `tower`, `marker`, `rock` | 95 | None |
| 9 | Families of 10 rows or fewer | the rest | Group by module, so each PR deletes a file |

The module goes when only planes, `person:` and the floor are left.

## Conflicts

Open-model work is active (#3251, #3257, #3263 and #3265 when this was written), mostly in `crates/stunt-gen/`, which slices 1 to 4 touch only in `tests/baseline.rs`.
Slices 2, 3 and 4 all edit `GENERATORS` or its module, so land them one at a time.
Land slices 1 to 4 before [#3261](../3261_open-models-out-of-core/plan.md) slice 4 moves the files.

## Decisions

| Question | Taken |
|---|---|
| Must `generated` alone keep drawing a migrated shape? | No. It falls to the floor, as 415 ids do already; deleting a generator, which ADR 0072 plans for, has the same effect. Neil loses the old shape for side-by-side comparison, so tell him in the PR |
| May the letter meshes go? | Recommended: yes. ADR 0072 lets a legacy shape go once a `stunt-gen` recipe replaces it, and letters are replaced by committed glyph models instead. **Needs Neil's OK**; blocks only slice 2 |
| Where does a row with no generator live? | In the file it is in. Filing by recipe name instead still misplaces 198 rows |
| Split rows | (a) above. **Needs Neil**; blocks only slice 5 and later order 6 |
| Family redraws | **Need Neil's go** on samples, family by family |
