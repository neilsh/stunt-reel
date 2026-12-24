---
summary: "Which stock shapes fill the ten vault films' screens: 18 shapes hold half the drawn shape pixels, scenery 87 %; the top 40 by coverage with polygon kinds and colour families."
sidebar_label: "Stock shapes by screen coverage"
---
# Stock Shapes by Screen Coverage

* **Evidence**: `stuntreel shape-catalog` over the full game's `RES\` and its ten `VAULT` films ([how-to](../../docs/howto/catalog-the-stock-shapes.md)).
* **Scope**: which of the 2,516 stock shapes the vault films show, how much of the screen each takes, and what each is drawn with.
* **Owns**: the method and the top of the coverage ranking.
  The full catalog, one row per shape with the game's names, is generated into the data root and never committed ([`NOTICE.md`](../../NOTICE.md)).
  Opcode meanings stay in [`sod-opcodes.md`](sod-opcodes.md); the palette groups in [`palette-and-shading.md` § 3.1](concepts/palette-and-shading.md#31-the-16-functional-color-groups).

## 1. Summary

`[Bounded Observation]`, one run of the ten retail vault films on lavapipe, on this note's branch tree (base `ad98288`).
Of 2,516 stock shapes, 1,193 draw at least one pixel in some vault film and 292 more are placed but never seen.
Scenery draws 86.7 % of the shape pixels and actors 13.3 %.
Coverage is steep: 18 shapes hold half of all shape pixels, 90 make 80 % and 203 make 90 %.
The top row, the scenery item `SCENERY2 #151`, alone draws 18.3 %, in five films.
`PLANES.RES` is 64 % Gouraud by polygon instruction (2,873 `POLYZ`, 5,094 `GVPOLY`/`GVPOLY16`, 54 of 55 shapes); `GAME.RES` is 47 % (3 of its 16 shapes), vehicles 5.5 %, military 4.0 %, and structures, miscellany, actors and the scenery files under 1 %.
_Source: [2026-12-01: the first catalog of the ten vault films](../../work/2026-12/1472_shape-catalog/journal.md#2026-12-01-the-first-catalog-of-the-ten-vault-films)._

## 2. Method

- **Shapes**: every `RES` item an archive would name `MODEL_%04X.SOD` (the set `mise run film:archive -- superset` links), with its file, region number (`#N`, item minus one, as [`res.md`](res.md) numbers regions) and, for prop files, its name string.
- **Kinds**: the polygon instructions of one lenient walk of the shape, as `stuntreel sod-trace` prints it: flat `POLYZ`, Gouraud `GVPOLY` and `GVPOLY16`, the five `SHADE` forms, `SPHERE`, `PERFDISK`, `BLOCK`, and `ZLINETO` with `DOT`.
  A subroutine run twice counts twice, and a branch not taken counts nothing.
- **Colour families**: every triangle of the decoded shape, every level of detail and state included, counted by its first vertex's palette index in the eleven families of § 3.1, its 32-level composite ramps kept whole; a family under 5 % is left out.
  The index is the decoded vertex's; for a vertex lit on the CPU (`VERTEX_FLAG_PRESHADED`) that is already a step of its ramp, so a dark step may count as `shadow` (indices 0 to 15).
- **Screen**: each film rendered in-process at the reference page (320x200, 185 viewport rows), every tick, in the Mode 13h look.
  A prop pixel (layer 3) is credited to its shape word, a world or view-facing prop's, as scenery; an actor pixel (layer 16 + n) to that tick's n-th actor draw, as an actor, its sprites included.
  An actor-layer pixel in palette index 0 is counted as shadow, not body, so a body drawn in index 0 is undercounted.
- **Ranking**: shapes by body pixel-ticks summed over every film and role.
- **Several catalogs**: `--films` (see the how-to) adds films beyond the ten `VAULT` ones, each in its own catalog under `films/<slug>/`; `open-gaps` sums them, each film counted once per role, by content.

## 3. The Top 40

`[Bounded Observation]`, the run of § 1.
Share is of all body pixel-ticks over the ten films (587,978,125); families are percentages of the shape's triangles.
Prop rows carry the game's name string; scenery items have none ([`res.md`](res.md)), so the 31 scenery rows carry the identifier the community SODParse headers (`Developer/SODParse/Fragment/scenery1.h` to `scenery6.h`) give their shape id, in code type.
The catalog's `shapes.json` gives every row's per-film ticks visible, screen bounds and peak pixels.

| Rank | Id | Item | Name | Share % | Running % | Shown in | Families |
|---:|---|---|---|---:|---:|---|---|
| 1 | `0x0398` | SCENERY2 #151 | `fields13` | 18.3 | 18.3 | scenery: CTRY, HIGHWAY, INTRO, LAND, LOCATION | earth 100 |
| 2 | `0x039E` | SCENERY2 #157 | `fields7` | 4.1 | 22.3 | scenery: CTRY, INTRO, LAND, LOCATION | earth 100 |
| 3 | `0x03A0` | SCENERY2 #159 | `fields9` | 3.2 | 25.6 | scenery: CTRY, INTRO, LAND, LOCATION | sand 100 |
| 4 | `0x06DC` | SCENERY5 #219 | `troadvm2` | 2.8 | 28.4 | scenery: BOMB, LOCATION | gray 67, shadow 33 |
| 5 | `0x0395` | SCENERY2 #148 | `fields10` | 2.8 | 31.3 | scenery: CTRY, INTRO, LAND, LOCATION | earth 100 |
| 6 | `0x074B` | SCENERY6 #74 | `virun4` | 2.8 | 34.1 | scenery: LAND, LOCATION | sky-water 89, shadow 7 |
| 7 | `0x06C9` | SCENERY5 #200 | `tpark1` | 2.6 | 36.7 | scenery: BOMB, LOCATION | earth 53, grass 47 |
| 8 | `0x4142` | VEHICLES #65 | Police Car | 2.4 | 39.1 | actor: BOMB | shadow 70, gray 15, sky-water 12 |
| 9 | `0x412D` | VEHICLES #44 | Hot Air Balloon #1 | 1.9 | 41.0 | actor: BALLOON | gray 31, grass 28, sand 22, shadow 19 |
| 10 | `0x020D` | SCENERY1 #12 | `ajsrunw2` | 1.6 | 42.6 | scenery: LOCATION | gray 100 |
| 11 | `0x0370` | SCENERY2 #111 | `farm1g` | 1.2 | 43.8 | scenery: CTRY, INTRO, LOCATION | sand 42, earth 42, shadow 17 |
| 12 | `0x0672` | SCENERY5 #113 | `tcourt1` | 1.1 | 44.9 | scenery: BOMB, LOCATION | gray 61, crimson 20, grass 12, earth 6 |
| 13 | `0x7F04` | PLANES #3 | Fokker DR.1 | 1.1 | 46.0 | actor: INTRO, PLANES, TRAINTNL | shadow 54, crimson 31, gray 9, sand 6 |
| 14 | `0x0479` | SCENERY3 #120 | `knyn1` | 1.1 | 47.1 | scenery: LOCATION | sand 100 |
| 15 | `0x0393` | SCENERY2 #146 | `field3` | 1.0 | 48.1 | scenery: CTRY, INTRO, LOCATION | shadow 50, earth 50 |
| 16 | `0x074C` | SCENERY6 #75 | `virun5` | 0.9 | 49.0 | scenery: LAND, LOCATION | sky-water 64, shadow 24, gray 12 |
| 17 | `0x064A` | SCENERY5 #73 | `sppkg` | 0.9 | 49.9 | scenery: CTRY, INTRO, LAND, LOCATION | shadow 99 |
| 18 | `0x7F19` | PLANES #24 | Sopwith Camel | 0.9 | 50.8 | actor: HIGHWAY, INTRO, PLANES | gray 33, crimson 23, sky-water 23, shadow 13 |
| 19 | `0x03C1` | SCENERY2 #192 | `firg4` | 0.9 | 51.7 | scenery: BALLOON, CTRY, HIGHWAY, INTRO, LAND, LOCATION | grass 100 |
| 20 | `0x048A` | SCENERY3 #137 | `knyn18` | 0.9 | 52.6 | scenery: LOCATION | sand 100 |
| 21 | `0x047E` | SCENERY3 #125 | `knyn12` | 0.8 | 53.4 | scenery: LOCATION | sand 71, steel 16, sky-water 13 |
| 22 | `0x07C1` | SCENERY6 #192 | `z_200b` | 0.8 | 54.2 | scenery: LOCATION | gray 92 |
| 23 | `0x048C` | SCENERY3 #139 | `knyn19` | 0.8 | 55.0 | scenery: LOCATION | sand 100 |
| 24 | `0x072B` | SCENERY6 #42 | `untwr` | 0.8 | 55.8 | scenery: LOCATION | gray 44, steel 30, shadow 26 |
| 25 | `0x3E57` | MILITARY #86 | Black Hawk Heli.#2 | 0.8 | 56.6 | actor: LOCATION | shadow 97 |
| 26 | `0x03C0` | SCENERY2 #191 | `firg3` | 0.7 | 57.3 | scenery: INTRO, LAND, LOCATION | grass 100 |
| 27 | `0x03E4` | SCENERY2 #227 | `harb1a` | 0.7 | 58.0 | scenery: BOMB, LOCATION | earth 56, sky-water 44 |
| 28 | `0x0670` | SCENERY5 #111 | `tchch1` | 0.7 | 58.7 | scenery: BOMB, LOCATION | gray 86, crimson 6, grass 6 |
| 29 | `0x07C0` | SCENERY6 #191 | `z_200a` | 0.6 | 59.3 | scenery: LOCATION | gray 96 |
| 30 | `0x0676` | SCENERY5 #117 | `thall1` | 0.6 | 59.9 | scenery: BOMB, LOCATION | gray 71, sand 27 |
| 31 | `0x074A` | SCENERY6 #73 | `virun3` | 0.6 | 60.5 | scenery: LAND, LOCATION | sky-water 76, shadow 21 |
| 32 | `0x7F08` | PLANES #7 | Paraglider | 0.6 | 61.2 | actor: BALLOON, PLANES | gray 34, grass 26, crimson 22, steel 10, shadow 6 |
| 33 | `0x4111` | VEHICLES #16 | Catering Truck #1 | 0.6 | 61.8 | actor: HIGHWAY | gray 96 |
| 34 | `0x7F09` | PLANES #8 | F16C Falcon | 0.6 | 62.3 | actor: INTRO, LAND, PLANES | shadow 71, steel 23 |
| 35 | `0x4102` | VEHICLES #1 | Amtrak Car | 0.6 | 62.9 | actor: TRAINTNL | shadow 82, gray 10, grass 7 |
| 36 | `0x0265` | SCENERY1 #100 | `bbfield` | 0.6 | 63.5 | scenery: LOCATION | twilight 70, steel 27 |
| 37 | `0x0209` | SCENERY1 #8 | `airplant` | 0.6 | 64.0 | scenery: LAND, LOCATION | steel 77, gray 20 |
| 38 | `0x02A1` | SCENERY1 #160 | `boulder2` | 0.5 | 64.6 | scenery: LOCATION, TRAINTNL | sand 100 |
| 39 | `0x067D` | SCENERY5 #124 | `thse12` | 0.5 | 65.1 | scenery: BOMB, LOCATION | grass 48, twilight 29, sand 19 |
| 40 | `0x049B` | SCENERY3 #154 | `knyn8` | 0.5 | 65.6 | scenery: LOCATION | sand 100 |

_Source: [2026-12-01: the first catalog of the ten vault films](../../work/2026-12/1472_shape-catalog/journal.md#2026-12-01-the-first-catalog-of-the-ten-vault-films)._

`[Supported Inference]`, the scenery names, which are the community's labels: each header defines one name per shape id, its ids run without gaps to the archive's `item_count` in all six files, and the OP_TAP hills of [`scenery.md` § 3.3](auxiliary/scenery.md) (`0x0202`–`0x0208`, `0x0402`–`0x0408`) land on hill names.
_Source: [2026-12-02: the SODParse scenery headers name every scenery item](../../work/2026-12/1609_scenery-names/journal.md#2026-12-02-the-sodparse-scenery-headers-name-every-scenery-item)._

## Ruled out

- Scenery names elsewhere: none found in FreeFlight's `MAP.3DS` (material names only), FreeFlight's `src/`, or a 5-character string scan of the unpacked retail `STUNT.EXE` ([2026-12-02](../../work/2026-12/1609_scenery-names/journal.md#2026-12-02-the-sodparse-scenery-headers-name-every-scenery-item)).

## Open questions

1. Weigh the colour families by screen pixels rather than triangles, if the modern look's material rules (#1476) need it.
2. Why several actors (the Police Car, the Black Hawk, the F16C) are mostly `shadow` by triangle: CPU-lit ramp steps, or dark base colours; count by base colour if it is the former.
