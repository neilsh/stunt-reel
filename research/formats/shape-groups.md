---
summary: "How the original groups its shapes: by the RES archive in an id's high byte and a title per prop archive; no type field found in shape, set or film records. Our categories listed apart."
sidebar_label: "How the game groups shapes"
---
# How the Game Groups Its Shapes

* **Scope**: every grouping of stock shapes the original's files carry, and which groupings in this repository are ours rather than the game's.
* **Owns**: the answer to "what kind of shape is this, according to the game?".
  The archive layout stays in [`res.md`](res.md), the shape header in [`sod.md`](sod.md), the prop record in [`auxiliary/set-props.md`](auxiliary/set-props.md).

## 1. Summary

No type, class or category field for a shape has been found in the shape header, the `.SET` prop record or the film's `create` record (§ 2.2); the scene tree's records, `.ALL` chunk tables and the executables' code have not been searched for one. `[Bounded Observation]`
The one grouping found is the `.RES` archive it sits in, which is the high byte of its id; a prop archive adds one title string for the whole archive and one name per item, and a scenery archive has neither.
A shape is scenery or an actor by how it is used, not by a field: the island's scene tree places scenery, a film or a `.SET` prop slot creates an actor.
Every finer grouping in this repository (`shapes.csv`'s `category`, an open model's `class`, the `data/open/props/` group files) is ours.

## 2. What the game encodes

### 2.1 The archive, in the id's high byte

A shape id is `(res_index << 8) | item`, so the high byte names the archive and the id range is the grouping ([`res.md` § 3.2](res.md#32-direct-16-bit-compound-key-resource-addressing)). `[Established]`

| Id range | Archive | Title string (string 0) | Items |
|---|---|---|---:|
| `0x01xx` | `GAME.RES` | none | 17 |
| `0x02xx`–`0x07xx` | `SCENERY1.RES`–`SCENERY6.RES` | none | 254, 254, 250, 252, 255, 239 |
| `0x3Axx` | `PRODTOOL.RES` | Production Tools | 164 |
| `0x3Bxx` | `ACTORS.RES` | Mammals and Plants | 68 |
| `0x3Cxx` | `LETTERS.RES` | Letters and Numbers | 180 |
| `0x3Dxx` | `MARKERS.RES` | Markers and Signs | 98 |
| `0x3Exx` | `MILITARY.RES` | Military Equipment | 87 |
| `0x3Fxx` | `MISCELLA.RES` | Miscellaneous | 83 |
| `0x40xx` | `STRUCTUR.RES` | Structures | 153 |
| `0x41xx` | `VEHICLES.RES` | Vehicles | 116 |
| `0x7Fxx` | `PLANES.RES` | Planes | 111 |

`[Bounded Observation]`, the retail `RES\` of one build (`corpus/stuntisl/`; the patched build's copies of these files are byte-identical).
*Items* is the header's `item_count`, which counts the name table too where there is one.
The nine prop archives carry a name table and the scenery archives and `GAME.RES` do not; the title is the table's string 0, and string `N` names item `N + 1` ([`res.md` § 3.1](res.md#1-prop-resource-archives-res_index--0x0f--idbase--0x0f00)).
`PLANES.RES` names only its first 55 items; the rest are cockpit scripts.
The scenery items' only names are the community SODParse headers' (`fields13`, `knyn1`, `tcourt1`, ...), a developer naming habit rather than game data ([`stock-shapes.md` § 3](stock-shapes.md#3-the-top-40)).
_Source: [the archive title strings and the scenery archives' spread](../../work/2026-12/2902_shape-groups/journal.md#2026-12-21-archive-title-strings-and-where-each-scenery-archive-is-placed)._

### 2.2 No field in the shape, the set or the film

- **Shape header.** The ten header bytes hold the entry offset, bounding radius, ground offset, scale index, one flag byte (bit 0: faces the view) and the collision-list offset ([`sod.md` § 2.1](sod.md)); none is a type. `[Established]`
- **`.SET` prop record.** No field but the shape id at `+0x04` is known to say what the prop is; the read fields are position, angles, behaviour switches (watch, autozoom, collision, explosion, shadow) and a movement method ([`auxiliary/set-props.md` § 1](auxiliary/set-props.md#1-prop-record-table-exact-64-byte-stride-0x40)). `[Supported Inference]`, since `+0x18` and `+0x35`–`+0x3D` have no reading yet (no instruction found reads the latter by offset).
- **`.FLM` `create`.** It carries the slot's `type_flags` (draws, moves, rotates, animates) and, for a drawn slot, the shape id ([`flm.md` § 3](flm.md)); the flags say how a slot behaves, not what it is. `[Established]`

### 2.3 Scenery and actors, by use

The island's scene tree places scenery ids and films create actor ids, and no id is both: of the ids the tree places and the 429 corpus films create, none is in both sets. `[Bounded Observation]`
_Source: [the island-shapes census](../../work/2026-12/1928_playone-island-models/island-census.md)._
So *scenery* and *actor* name the two ways a shape is used, which happen not to share an id; nothing in a shape marks it as one or the other.

## 3. What this repository adds

None of these is game data; each is ours, documented where it is defined:

- **`category`** in [`data/open/shapes.csv`](../../data/open/shapes.csv): one of thirteen kinds (hill, flat piece, building, town block, tree, bridge, tunnel, water and dock, fence and wall, tower and mast, stadium and stand, vehicle, sign and small prop), assigned by model passes over names, sizes and pictures, for near scenery ids only.
  _Source: [the #1928 plan's step 4](../../work/2026-12/1928_playone-island-models/plan.md)._
- **`family`** in the same file: a shape's main colour family, counted from its triangles' palette indices ([`stock-shapes.md` § 2](stock-shapes.md#2-method)).
- **`class`** on an open-model row: `PropClass` in [`open_model/shape.rs`](../../crates/stunt-core/src/world/open_model/shape.rs).
- **The group files** under [`data/open/props/`](../../data/open/props/README.md): `group_of` in `python/stunt_reel/open_props.py` sorts rows by our `category`, then our `class` or generator kind, and uses the archive only to send `MILITARY` and `MARKERS` rows to their own files.

## Ruled out

- **The six scenery archives as island sectors.** The readings "Sector 1: Airfield & Coast" to "Sector 6: Offshore Islands" that [`res.md` § 3.3](res.md#33-master-resource-index-enumeration-table) gave before this note have no source: `SITools/ResMaker/indices.txt`, which that table cites, lists file names only.
  On a 4,096-unit grid over the scene tree's x and z (17 occupied cells), the archives' busiest cells overlap: cell (0, 0) holds 5,721 `SCENERY2` and 6,742 `SCENERY4` placements of its 12,957, and each archive's busiest cell holds 31 % to 51 % of its near placements, the rest lying over 9 to 14 more cells, some holding only a few.
  `SCENERY6.RES` differs in how much of it sits in one place: 98.8 % of its placements lie in two adjacent cells, where other archives place 34 of 31,053, and 30,974 of those 31,019 placements are shapes our `category` calls trees; whether that ground is offshore was not checked.
  Our categories mix too: each archive holds 6 to 12 of the thirteen kinds.
  `[Bounded Observation]`, one scene tree and our model-assigned categories.
  _Source: [the archive title strings and the scenery archives' spread](../../work/2026-12/2902_shape-groups/journal.md#2026-12-21-archive-title-strings-and-where-each-scenery-archive-is-placed)._

## Open questions

1. Where `STUNT.EXE` shows a prop archive's title: [`res.md` § 3.1](res.md#1-prop-resource-archives-res_index--0x0f--idbase--0x0f00) reads it as the Set Designer menu heading, but no read of it is traced.
2. Whether the `.SET` bytes with no reading, `+0x18` and `+0x35`–`+0x3D`, hold anything about the prop's kind.
3. Whether the scene tree's records, the `.ALL` chunk tables or `PLAYONE.EXE`/`STUNT.EXE` keep a type for a shape; none has been searched for one.
4. Whether the scenery archives follow another order, such as the developers' build batches; the few SODParse names in [`stock-shapes.md` § 3](stock-shapes.md#3-the-top-40) share a prefix within an archive (`fields` in `SCENERY2`, `knyn` in `SCENERY3`, `virun` in `SCENERY6`), which has not been measured over all items.
