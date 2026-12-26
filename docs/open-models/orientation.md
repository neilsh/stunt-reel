# Orientation

Which way a model lies in its box, and the tests that check the rows.
Part of the [open-models brief](README.md).

## Rule

A Stretch model (not flagged `exact_bounds`) lies along its box.
Its longer horizontal side, after the turns its box fit gives it, runs along the box's longer horizontal side.
The loader gives the turns: `OpenModelMesh::fit_turns` returns the quarter turns `fitted` applies, so a test asks the loader rather than repeating its arithmetic.

- An Exact mesh (`exact_bounds`) turns only by its own `yaw` around its local floor centre and is held to the [size rule](../howto/write-a-stunt-gen-recipe.md#size-rule) after that turn.
  `stunt-gen` recipes default to `FitMode::Exact`, building in exact box metres unless they opt out.
  It is checked for yaw and size, not the long-axis rule.
  An odd yaw swaps its local horizontal extents.
- A Stretch mesh that keeps its orientation (`keep_orientation`, which `data/open/packs/stunt-gen/pack.toml` declares and [`stunt_gen_gates.rs`](../../crates/stunt-scene/src/packs/stunt_gen_gates.rs) asserts) turns only by its row's `yaw`.
  For `stunt-gen`, that applies only to Stretch rows such as an explicit `FitMode::Stretch` override.
- Every other Stretch mesh turns once when its longer side and its box's disagree, plus its row's `yaw`.
- A Stretch box or mesh whose two horizontal sides tie (within 0.05% of the longer) has no long axis to check, so it is exempt from the long-axis rule.
  Nothing else is exempt from the long-axis rule.

## Tests

[`axis_gates.rs`](../../crates/stunt-scene/src/packs/axis_gates.rs) runs two checks.

1. **Every row is placed as its fit says.**
   Each pack is loaded alone, so a row that loses to another pack in the default order is still checked.
   An Exact row (`exact_bounds`) is checked for its own yaw alone and for its size.
   Every Stretch row must lie along the box's longer side.
   A Stretch failure names the id, the pack, the box and mesh sides and the turns.
   It suggests a strict long axis, or `:z` or `yaw`.
2. **No new generator relies on a tie.**
   Only the generated pack is checked here.
   A generated Stretch mesh whose horizontal sides tie in a box at least 1.5 times as long as wide is named in [`square-meshes.toml`](../../data/open/rules/square-meshes.toml).
   The list is sorted, one name per line.
   The test fails on a tied name the list lacks, and on a listed name no row ties any more, so the list only shrinks.

A table-pack Stretch row whose mesh ties in a long box is exempt from the long-axis and tie checks and is not listed.
A new Stretch generator with a tied mesh in a long box is shown on its pull request's prop sheet in that box.
The author checks the mesh lies the way the game's original does, then gives the mesh a strict long axis where it can, or adds the name to the list.

## Evidence

- **Rule:** the loader's `box_fit` turns every non-kept, non-exact mesh along its box.
  An Exact mesh turns by its intrinsic `yaw` alone and is checked for size, not the long-axis rule.
  The first check guards it against a row whose `yaw` or pack turns a mesh across its box.
- **Ties:** landmarks (#2050, all 1 x 1 bounds), the airfield pieces (#2464), the hills' `:z` rows and the animal bird (#2429) are the tie cases that turned a row across its box.
  The bridge truss (#2473) sits in a square box that no bounds test can judge.
- **Tie list:** the test found 391 names on its first run.
  The #2511 plan had estimated 355 by its own measure; the test's count is the truth.
