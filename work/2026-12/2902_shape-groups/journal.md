# Journal

## 2026-12-21: archive title strings and where each scenery archive is placed

**Question**: what grouping the game's `RES\` archives carry (a title per archive, names per item), and whether the six scenery archives are sectors of the island, as `res.md` § 3.3 labelled them.

**Method**: on `9aedfa1`, with `mise run cloud-assets -- fetch corpus-stuntisl corpus-sitools corpus-freeflight corpus-patched-retail`.

1. Titles: a throwaway Python script read each `corpus/stuntisl/RES/*.RES` (and `builds/patched/RES/`): `res_index` and `item_count` at bytes 2 and 3, the offset table from `ofs[0] / 4 - 1` words at byte 4, and region 0 (`data[ofs[0]..ofs[1]]`) taken as a name table when it is all printable ASCII or NUL and does not start with the SOD magic `0x000C`; string 0 is the title.
   `cmp -s` of each `RES\*.RES` in the two builds, printed as same or differs.
   Output: [`res-cmp.txt`](res-cmp.txt).
   Output: [`res-titles.txt`](res-titles.txt) (`DIALOG.RES`, a sound archive, left out).
2. `SITools/ResMaker/indices.txt` read by eye.
3. Placements: `scene_tree.placements(scene_tree.scn_segment(data), link_bias=scene_tree.SCN_LINK_BIAS)` over FreeFlight's `SIDATA/SCENERY.scn` (MD5 `f89be866d300…`), as `mise run island-shapes` walks it; near placements only (`stand_in` false, shape nonzero), binned by `(x // 4096, z // 4096)` and grouped by the id's high byte.
   The two cells holding most of `SCENERY6.RES` were broken down by id and by `data/open/shapes.csv` `category`.
   Output: [`scenery-cells.txt`](scenery-cells.txt).
4. `category` counts per scenery archive from `data/open/shapes.csv`: [`scenery-categories.txt`](scenery-categories.txt).

**Result**:

- The nine prop archives carry a name table, and their string 0 reads: `PRODTOOL.RES` Production Tools, `ACTORS.RES` Mammals and Plants, `LETTERS.RES` Letters and Numbers, `MARKERS.RES` Markers and Signs, `MILITARY.RES` Military Equipment, `MISCELLA.RES` Miscellaneous, `STRUCTUR.RES` Structures, `VEHICLES.RES` Vehicles, `PLANES.RES` Planes.
  `res.md` § 3.1 quoted "Vehicles and Vessels" and "Aeroplanes", which no archive holds.
- `GAME.RES`, the six `SCENERY` archives, `SCENES.RES`, `FASTSPR.RES`, `SPRITES.RES` and `ANIMS.RES` have no name table; `res.md` § 3.3 marked the last three "Yes".
- Items (`item_count`): `GAME` 17, `SCENERY1`–`6` 254, 254, 250, 252, 255 and 239, `PRODTOOL` 164, `ACTORS` 68, `LETTERS` 180, `MARKERS` 98, `MILITARY` 87, `MISCELLA` 83, `STRUCTUR` 153, `VEHICLES` 116, `PLANES` 111.
- Every `RES\` file is byte-identical between the retail and patched builds except `SPRITES.RES`.
- `indices.txt` lists the slot number and file name of each archive (`2:  SCENERY1.RES` ...) and nothing else, so no sector names.
- 68,001 near placements over 17 occupied cells.
  Near placements and cells per archive: `SCENERY1` 1,354 in 15, `SCENERY2` 11,695 in 12, `SCENERY3` 211 in 13, `SCENERY4` 17,891 in 13, `SCENERY5` 5,446 in 11, `SCENERY6` 31,404 in 10.
  Busiest-cell share per archive: 0.31, 0.49, 0.35, 0.38, 0.51 and 0.50 for `SCENERY1` to `SCENERY6`; cell (0, 0) holds 12,957 placements, 5,721 from `SCENERY2` and 6,742 from `SCENERY4`.
  `SCENERY6` has 31,019 of its 31,404 (98.8 %) in cells (-1, -2) and (0, -2), whose 31,053 placements include 34 from other archives (`SCENERY1` 7, `SCENERY3` 24, `SCENERY4` 3), over 50 ids; 30,974 of those are ids our `category` calls `tree`, led by `0x076E`, `0x0767` and `0x075C` (1,757, 1,568 and 1,564).
- Categorised ids and distinct categories per archive: `SCENERY1` 101 in 9, `SCENERY2` 118 in 12, `SCENERY3` 116 in 7, `SCENERY4` 99 in 10, `SCENERY5` 116 in 6, `SCENERY6` 111 in 7.

**Verdict**: adopted: the archive and its title are the only shape grouping found in the game's files; the scenery-sector labels are rejected, having no source and, each archive's busiest cell holding 31 % to 51 % of its placements and the busy cells shared between archives, except `SCENERY6`'s two cells, where other archives place 34 of 31,053.
Whether `SCENERY6`'s two cells are offshore was not checked.

**Lives in**: [`research/formats/shape-groups.md`](../../../research/formats/shape-groups.md); the corrected table in [`research/formats/res.md`](../../../research/formats/res.md) § 3.3.
