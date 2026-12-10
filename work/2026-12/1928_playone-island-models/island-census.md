# Island-shapes census

Run 2026-12-10 with `mise run island-shapes` over the full FreeFlight `SIDATA/SCENERY.scn` (the scene tree `PLAYONE.EXE` carries), through `scene_tree.placements`, which visits every `SP_LEAF` and every far `SP_1NODE` stand-in.
It adds what [`census.md`](census.md) lacks: the scenery the island itself places, not only the shapes films create.

[`island-shapes.csv`](island-shapes.csv): one row per id the tree places, a film creates, or `data/open/shapes.csv` lists (3,242 rows).
Columns: `res`, `family` and `category` from `shapes.csv` (category for near scenery only), `near` and `far` (placements of the shape itself and of its far `SP_1NODE` stand-in), `cells` (grid cells holding it), `where` (the six busiest cells as `cx:cz=n`, then `+k` more), `row` (`yes` when `data/open/props/*.toml` or `prop_assets.toml` has a row), and `films`, `films_in_scope`, `creates` from [`film-shapes.csv`](film-shapes.csv).
A cell is 2,048 tree units on each side, `cx = x // 2048` and `cz = z // 2048`; the tree spans about -7,700 to 8,000 on x and -7,900 to 8,400 on z, so cells run -4 to 3 on x and -4 to 4 on z.

| Measure | Value |
|---|---|
| Placements, near / far | 68,035 / 72,887 |
| Ids placed, near / far (a near id's stand-in is a far id) | 661 / 1,505 |
| Near ids with a row / without | 643 / 18 (14 are `OP_TAP` hills, which draw from `hills.toml`) |
| Far-only ids (not placed near) with a row / without | 743 / 101 |
| Ids both placed and created by a film | 0 |
| Ids in `shapes.csv` or the film census, neither placed nor created | 121 (`PRODTOOL` 82, `MARKERS` 34, `STRUCTUR` 3, `MISCELLA` 2) |

Every placed id is in a `SCENERY1`-`SCENERY6` `RES` file, so film actors and island scenery never share an id; the earlier "no actor shares a tree id" finding holds for the whole tree, not only the near ids.
The placements are the tree's, which is the island as `PLAYONE` draws it, not a count of what a film sees.

## 0x4006 and 0x407A

Neither is placed on the island (near or far), and no film of the 429 creates either: both rows read 0 placements and 0 films.
They are stock `STRUCTUR` shapes (Baseball Field #2 and Stadium #2, by the game's names), so no island view and no corpus film shows their originals in place.
The same holds for 0x4045, 0x3F18 and 0x3F1E, the other three `STRUCTUR` and `MISCELLA` ids nothing uses.
The neighbouring 0x4005, 0x4007, 0x4079 and 0x407B are created by 10, 20, 3 and 2 films.
Both ids already have `props` rows (0x407A a `stadium:bowl` generator, 0x4006 a `flat:fill` lawn), so a comparison picture would be of the shape alone (`shape-views`), not in place.
