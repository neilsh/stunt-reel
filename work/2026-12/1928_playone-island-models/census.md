# Film-shapes census (plan step 3)

Run 2026-12-07 with `stuntreel film-shapes`, which counts every `create` op of every slice, not sampled ticks.
Films: the 418 community films (`corpus-community-films`) and the 11 retail `VAULT` and `SIFILMS` films, 429 in all.
Stock membership is `stuntreel shape-catalog --game <stuntisl>` (2,516 stock ids); tree ids are `scene_tree.placements` on the kit's `PLAYONE.EXE`.

Files, ids and counts only:

- [`film-shapes.csv`](film-shapes.csv): one row per shape id any film creates, ranked by in-scope film-use.
  Columns: `res` (stock `RES` file, or `custom`), `tree` (`near`, `far` or empty), `row` (`yes` when `data/island/props.toml` has a row), `films`, `films_in_scope`, `creates`.
- [`films.csv`](films.csv): one row per film, path under the data root's `corpus/`.
  Columns: `in_scope` (every shape id is stock), `shapes`, `uncovered` (stock ids without a `props.toml` row), `custom`.

| Measure | Value | Plan's two-tick estimate |
|---|---|---|
| Films with actors | 429 | 430 |
| Out of scope (a custom shape id) | 101 | 82 |
| In scope | 328 | 348 |
| … whose shapes all have a row | 50 | 75 |
| Distinct shape ids created | 1,616 | 991 |
| … stock / custom | 837 / 779 | |
| … with a `props.toml` row | 94 | 91 |
| Uncovered stock ids used by in-scope films | 695 | 560 |
| … by at least 10 / 5 / 3 / 2 films | 187 / 402 / 520 / 598 | 60 / 181 / 302 / 418 |
| … that make up 80 % of uncovered in-scope film-uses | 285 | 252 |
| Median shapes without a row per in-scope film | 10.5 | 5 |
| Actor ids that are also tree ids, near or far | 0 | |

Uncovered in-scope stock ids by `RES` file: `STRUCTUR` 140, `LETTERS` 107, `VEHICLES` 91, `MILITARY` 85, `MISCELLA` 77, `PRODTOOL` 68, `ACTORS` 60, `MARKERS` 53, `GAME` 7, `PLANES` 7.
Every retail film is in scope and fully covered.

The two-tick sample missed slots created later, so every count rose; the scope fell because later creates reach custom ids too.
No actor shares an id with the tree, so actor and scenery models never collide.
