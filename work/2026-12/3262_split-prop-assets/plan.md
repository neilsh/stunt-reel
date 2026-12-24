# Split `prop_assets.rs` plan

Base `2c6a83e`.
[`prop_assets.rs`](../../../crates/stunt-scene/src/prop_assets/mod.rs) has 4,843 lines, and its tests start at line 1938.
This plan moves code and changes no behaviour.
Land it first: [#3260](../3260_retire-legacy-generators/plan.md) edits the same file's tests.

## What the trial showed

The whole non-test split was made in a scratch clone, compiled for the workspace, and reverted.
`cargo test -p stunt-scene` gave 156 passed, 0 failed, 2 ignored, and no caller outside the module changed.
The only clippy finding was wildcard imports, which the workspace forbids, so each file needs an explicit `use` list.
The test move (slice 2) was not tried.

## Target

`crates/stunt-scene/src/prop_assets/`, with `mod.rs` because the lint `self_named_module_files` rejects a `prop_assets.rs` beside the folder:

| File | About | Holds |
|---|---|---|
| `mod.rs` | 480 lines | `Loader` and its key types, `table_origin`, `apply_prop_assets`, `build_recipe`, the re-exports |
| `rows.rs` | 530 | The TOML row types, `parse_pack`, `parse_pack_dir`, every `check_*`, `CompositePlacement`, `COMPOSITE_PREFIX`, `letter_file`, `letter_tokens`, `number_recipes`, `pick_dress_row`, `pick_scatter_row` |
| `glb.rs` | 360 | `Paint`, `GlbPaint`, `sample`, `sample_painted_face`, `load_glb`, `load_glb_cached`, `ImageCache`, `emissive_materials`, `to_u8` |
| `snap.rs` | 320 | `RAMP_REACH` to `snap_recipe_mesh`, `CHROMA_LOSS_WEIGHT`, `SNAP_ENTRIES`, `nearest_index*`, `Snapper`, `MemoHasher`, `snap_distance`, `snap_index` and their helpers |
| `compose.rs` | 270 | `compose_placements`, `reject_jointed`, `compose_masses` and its helpers, `lot_grid`, `merge`, `facet_normal`, `pave_kerbs` and their constants |
| `budgets.rs` | 50 | `shape_budgets`, `far_placements` |
| `tests.rs` | 2,900 | Slice 1 moves the test module here whole |

## Slice 1: move the non-test code

`model-tier: light`.
Blocked by: none.

1. `git mv crates/stunt-scene/src/prop_assets.rs crates/stunt-scene/src/prop_assets/mod.rs`, then cut the test module's body to `tests.rs` (`#[cfg(test)] mod tests;`).
2. Cut each item, with its doc comment, to the file in the table.
   Do not edit bodies.
   Give a private item, and each private struct field or method another file uses, `pub(super)`; an item that is already `pub` or `pub(crate)` keeps that, or the re-exports below fail.
   Never put a visibility on a function parameter.
3. Import each name from its real source crate or module, not through `super::*`.
   `tests.rs` keeps its `use super::*` and adds a `use` for what `mod.rs` itself no longer imports.
4. Keep every outside path with these re-exports in `mod.rs`:

```rust
pub use budgets::far_placements;
pub(crate) use budgets::shape_budgets;
#[cfg(test)]
pub(crate) use glb::load_glb;
pub(crate) use rows::{AssetRow, PackFile, RecipeRow, parse_pack, parse_pack_dir};
pub use snap::{SNAP_ENTRIES, nearest_index, nearest_index_from};
#[cfg(test)]
pub(crate) use snap::{snap_distance, snap_index};
```

5. Repoint the links to `prop_assets.rs`: `docs/howto/write-a-stunt-gen-recipe.md` lines 82 and 147 (now `prop_assets/rows.rs`) and `docs/adr/0069-*.md` line 17 (`prop_assets/mod.rs`, link target only).
   In `docs/modern-look.md`, line 72 names the file for `load_glb` (now `prop_assets/glb.rs`) and line 73 for `snap_recipe_mesh` (now `prop_assets/snap.rs`).
   The comment at `tools/bake-people/pose_people.py` line 433 becomes `prop_assets/glb.rs`.
   Then `rg -n 'prop_assets\.rs' --glob '!work/**'` finds only the prose of ADR 0069, which stays.

**Proof.**

- `git diff --color-moved=zebra --color-moved-ws=ignore-all-space` (the tests lose one indent level) shows only moves, visibility words, `use` lists and module lines.
- `cargo test -p stunt-scene` gives the same passed and ignored counts as the base.
- `mise exec -- cargo test -p stunt-scene --lib print_stunt_gen_pack_digests -- --ignored --nocapture` prints the same digests before and after.
- `mise run check`.

## Slice 2: move the tests beside their code

`model-tier: light`.
Blocked by: slice 1.

Each file in the table that gains tests gets a `#[cfg(test)] mod tests` block.
None passes 400 lines, so none needs a folder.
A test goes where the table says, with any helper or constant only that file's tests use.

| To | Tests |
|---|---|
| `snap` | `black_and_white_*`, `a_model_skips_*`, `an_exact_or_near_*`, `a_saturated_green_*`, `a_pure_red_*`, `a_gouraud_ramp_*`, `signal_orange_alone_*` |
| `glb` | `a_painted_face_*`, `corner_colours_*`, `an_emissive_row_*` (two), `a_kit_window_*`, `a_variation_texture_*`, `tint_multiplies_*` |
| `rows` | `a_pack_table_rejects_*` (four), `prop_assets_rejects_*`, `a_scatter_row_*`, `check_feature_rows_*`, `a_folder_pack_*` (two), `letter_files_differ_*`, `a_tint_component_*` |
| `compose` | `merge_*` (two), `compose_placements_*`, `compose_masses_*`, `a_composite_fills_*`, `every_split_row_*`, `every_composite_placement_*`, `paved_road_pieces_*` |
| `budgets` | `a_far_row_*` |
| `tests.rs` (stays) | every other test, and each helper or constant that two or more files use, as `pub(super)` |

Do not rename or merge tests.
**Proof:** `cargo test -p stunt-scene -- --list` has the same test names, module paths aside, before and after; `mise run check`.

## Conflicts

The file changed several times from 20 to 23 December.
Announce slice 1, branch from fresh `main`, and land it the same day.
If `main` changes the file meanwhile, redo the move instead of resolving by hand.
Open stunt-gen PRs seen while planning (#3251, #3257) add recipes, so they should touch this file little; check their file lists first.

## Decisions taken

- **Paths:** keep them with re-exports.
  Moving callers too would widen the diff for no gain.
- **`apply_prop_assets`:** leave its long body alone.
  Restructuring it is a behaviour risk and belongs in its own issue if wanted.
