# Orientation

Which way a model lies in its box, and the tests that check every row.
Part of the [open-models brief](README.md).

## Rule

A model lies along its box.
Its longer horizontal side, after the turns its box fit gives it, runs along the box's longer horizontal side.
The loader gives the turns: `OpenModelMesh::fit_turns` returns the quarter turns `fitted` applies, so a test asks the loader rather than repeat its arithmetic.

- A mesh that keeps its orientation (`keep_orientation`, as sand3d and parts packs declare) turns only by its row's `yaw`, 0 to 3 quarters, and is the one case where a row's `yaw` is the whole answer.
- Every other mesh turns once when its longer side and its box's disagree, plus its row's `yaw`.
- A box or mesh whose longer horizontal side is under 1.15 times its shorter is near-square, and has no axis to check.

## Tests

[`axis_gates.rs`](../../crates/stunt-scene/src/packs/axis_gates.rs) runs both checks over every pack, each loaded alone, so a row that loses to another pack in the default order is still checked:

1. **Every row lies along its box.** A failure names the id, the pack, both box and mesh sides and the turns, and gives the fix: a strict long axis (as `vehicle:` meshes have), `:z` or `yaw`, or an allowlist entry after the sheet is checked.
2. **No new generator relies on a tie.** A generated mesh whose horizontal sides are tied (within 0.05%) in a box at least 1.5 times as long as wide is named in [`axis_ties.txt`](../../crates/stunt-scene/src/packs/axis_ties.txt).
   The list holds the names that do so today, sorted, one per line.
   The test fails on a new name and on a listed name no row uses, so the list only shrinks.

A new generator with a tied mesh in a long box is shown on its pull request's prop sheet in that box, and the author checks the mesh lies the way the game's original does.
Then the author gives the mesh a strict long axis where it can, or lists the name.

## Evidence

- **Rule:** the loader's `box_fit` has turned every non-kept mesh along its box since ADR 0069; the bounds test guards it against a row whose `yaw` or pack turns it across its box.
- **Ties:** landmarks (#2050, all 1 x 1 bounds), the airfield pieces (#2464), the hills' `:z` rows and the animal bird (#2429) are the tie cases that turned a row across its box; the bridge truss (#2473) sits in a square box that no bounds test can judge.
- **Tie list:** the 391 names the test found on first run (the #2511 plan counted 355 by its own measure; the test's count is the truth).
