# Open model props

Each `[[prop]]` row gives one shape id the open model draws in place of a game shape the game files do not supply: its class and flags, what draws in its box, and the box itself only where it differs from the shape's `shapes.csv` box (#1907).
stunt-cli's `island_features` module reads every `*.toml` file here, in name order.

## Provenance

Game-derived functional data ([NOTICE.md](../../../NOTICE.md)): each row is a film's shape reference and, where it sets `min`/`max`, the extent of its decoded shape in [I1] metres about the shape origin, otherwise taken from `shapes.csv`; class, flags, generators and groups are ours, except `plane`, which is game-derived, and the edge spans in the flat ground tiles' generator names (#2306), where each tile's colours meet its sides, rounded to 48ths of a side.
Street furniture (`actors-prop.toml`, #2290): `prop:` slab-table generators read from each original's prop-sheet views.
Beyond each shape's bounding box and those flat tiles' edge spans, no names, shape geometry or bytes of a game file.

- Vault actors (issue #1846): boxes rounded to 0.1 m.
- Scenery buildings, town blocks, ground pieces, trees, fences, walls, tunnels and bridges (issue #1928 step 7): boxes from `shapes.csv`, now mostly left to the default (#1907), with the lift included, a zero-thickness axis widened to 0.1 m; each draws a `generator` or a Kenney model (a `kenney` pack row in [`../packs/`](../packs/kenney.toml), behind the generator since ADR 0069), picked from pictures of the shape.
- Leftover military and vehicle actors (issue #2095): seven ids with no `shapes.csv` box carry a `min`/`max` sized by hand from a similar shape, listed in `BOX_EXCEPTIONS`; each draws a generator (clippers a `tall_ship`).
- Stock letters and symbols (issue #2092): 44 ids absent from `shapes.csv`, boxes sized by hand (the block-letter box, lifted to 15.62 m tall, 2-D variants 0.1 m thick), listed in `BOX_EXCEPTIONS`.
- Vehicle and military actors (issue #1928 step 8): boxes from `shapes.csv` plus the lift, to 0.01 m, now mostly left to the default (#1907); each draws a `vehicle:<kind>:<colour>` generator or a Kenney model, the kind from the shape catalog name and the colour from a picture of the shape.
- Crew and stunt figures (issue #2047): boxes from `shapes.csv` by default; each draws a `person:<pose>:<colour>` generator, the pose and colour from a picture of the shape (the six figures Kenney Blocky Characters cover are mapped to Kenney models instead).
- Infrastructure actors (issue #2053): boxes from `shapes.csv`, the hangar doors' zero-thickness axis widened to 0.1 m; new `ferris_wheel`, `windmill` and `bridge:draw` generators, the rest older generators (no Kenney model fits these boxes within the 1.5x stretch guard); the hangar id is left to the Kenney survey (PR 2064).
- Animal actors (issue #2057): boxes from `shapes.csv` by default; each draws an `animal:<kind>:<colour>` generator, the kind from the box and the colour from a picture of the shape.
- Sign and flag actors (issue #2054): boxes from `shapes.csv`; new `sign` and `flag:<pattern>:<colours>` generators (flag bands in the island palette, picked from pictures of the shape), older `post` and `billboard` generators, and box rows where nothing fits; the Kenney cone fails the 1.5x stretch guard.
- Ground and sky actors (issue #2056): boxes from `shapes.csv`; new `tile:*` mats and greens, `mound:fairway`, `hedge:maze` and `blocks:stone` generators and a non-solid, pass-through `cloud:bank`, the rest older `flat:*` generators, picked from pictures of the shape; no Kenney model fits.
- Standing crew and the hangar (issues #2047, #2053): boxes from `shapes.csv`; each draws a model of the `picks` pack ([`../packs/picks.toml`](../packs/picks.toml)), the figure picked per id among those within the 1.5x stretch guard, by its stretch ratio.
- A box that departs from `shapes.csv` is listed, with its reason, in `BOX_EXCEPTIONS` in `tests/test_open_props.py`.
- Box-only hills (issue #1966): no anchors, so a generator sized to the box, non-solid as the game has only box ticks there.
- Unplaced scenery far-LOD copies (issue #2104): each the generator of the covered id it reuses, with the same box.
- Rocky craters with pools (issue #2117): boxes from `shapes.csv`; a reservoir and its dam split into tiles: new `crater`, `crater:edge`, `crater:pool` and `crater:dam` generators, the piece and yaw picked from pictures of the shape; the placed tiles 0x047E, 0x0480, 0x0482 and 0x0484 (LOCATION's mountain around the reservoir, solid scenery in 9 to 22 films each) are `solid`, with `crater:edge` a massif over its high-`x` side (#2218); `open-model-score` showed no new actor-in-rock; the far copies and the whole `crater` stay non-solid, as these have no film contacts to check.
- Rotated scenery variants (issue #2105): each the generator of the covered id it reuses, with its own shapes.csv box, turned a quarter where its extents are swapped.
- Unplaced ground, road, hill and rock scenery (issue #2111): each the family generator suggested by a picture of the shape, boxes from shapes.csv.
- Unplaced stadium scenery (issue #2116): boxes from `shapes.csv`; new `stadium:*` generators (octagonal halls and bowls, stand sections, a seating slab and a marked field), picked from pictures of the shape; flat ids are not solid.
- Stadium stands (issue #2215): `stadium:terrace` (side stands) and `stadium:terrace:end` (trapezoid end stands) replace the gabled house on 0x0378-0x037B: four alternating rust and dark-brown tiers stepping down from a tan-rimmed back wall to a tan lip, read from pictures of the shapes.
- Standing stones (issue #2119): boxes from `shapes.csv`; new `stonehenge:trilithon` and `stonehenge:row` generators, picked from pictures of the shape.
- Unplaced flags, wires, bridges, fences, signs and vehicles (issue #2112): each the family generator suggested by a picture of the shape, boxes from shapes.csv.
- One-off scenery (issues #2121 and #2149): `scenery:` generators drawn from a picture of each original (`scenery.rs`, `scenery_ground.rs`), boxes from shapes.csv.
- Unplaced buildings (issue #2113): each the family generator suggested by a picture of the shape, boxes from shapes.csv.
- Flagged flat footprints, sparse town blocks, small lots and building masses (issue #2162): boxes from `shapes.csv`; new `flat:footprint:*`, `town_block:sparse:*`, `lot:small:*` and `building:*` mass generators drawn by footprint and mass from a picture of each shape, the `:z` and `:t` suffixes turning them to the box; the flat footprints are not solid.
- Unplaced trees, tree rows and hedges (issue #2114): each the family generator suggested by a picture of the shape, boxes from shapes.csv.
- Distinct hills (issues #2328, #2329 and #2407): `hill:crag`, `hill:tunnel`, `hill:wedge`, `hill:ridge`, `hill:ramp`, `hill:mesa`, `hill:patch` and `hill:canyon` generators (`hills.rs`) and `prop:slide:water`, shapes chosen from each original's prop-sheet views (outline, peaks, profile and colours, not its geometry), boxes, `solid` and `pass_through` unchanged; the tunnel hills are bored through, the grey-green rocks painted stone grey, and the canyon siblings 0x0483, 0x048B, 0x048D, 0x0490, 0x0492, 0x049A and 0x049C draw their near rock's generator.
- Flat ground plans (issues #2298-#2306): `flat:` families (`flat_plan/`) painted in layers, each later layer cut out of those under it: `flat:fill:<colour>`, `flat:cut:<colour>:<corner cuts>` (the square with straight-cut corners), `flat:disc`, `flat:tile:<base>:<colour>@<spans>[/<marking style>]...[:j<seed>]` (areas named by the spans of the tile's perimeter they meet, in 48ths of a side, joined inside by straight or seeded ragged sides of our own), `flat:link:<marking style>:<opening>:<opening>` (a road between two perimeter spans, leaving each square to it), and the solid `ground:slab:<colour>` and `ground:ridge:<colour>`.
  Where a tile's colours meet each side (a `tile` or `link` span, or a `cut` corner, all on halves or 48ths) is read off its original and rounded to 48ths of a side, so tiles that meet at the same crossing line up (most originals' crossings already sit on eighths or on road widths of 1/2 ± 1/16, 1/2 ± 1/24 and 1/12 shoulders, all 48ths); an offline check against the originals' edges finds 70 of the 81 rows within 1.5% of the tile and 73 within 2.5%; the rest differ in thin lane markings, in moss slivers a few hundredths wide, or where a side runs almost along the edge. The 22 highway and road pieces the tapers meet (`0x051A`-`0x0522`, `0x0527`-`0x052F` and `0x07BD`-`0x07C4` except the tapers `0x051F`, `0x0521` and `0x052B` and the existing tile `0x07BF`; formerly `flat:highway` and `flat:road`) are tiles on the same grid, and at all 46 joins the game makes among `0x0500`-`0x0540` and `0x07BD`-`0x07C4` the lane and median crossings line up, 7 of them differing only in moss shoulder slivers about 1% of the tile wide; inside a tile, the sides, zigzags and road stubs are our own, not read from the original's geometry, and the few strip depths (`~d`, on 0x04D2, 0x0519, 0x0522, 0x0524, 0x0526 and 0x0531) are set near the original's widths, as for any generator's general dimensions; colours are island-palette picks, boxes unchanged.
- The island airfield's own pieces (issue #2464, `flat_plan/airfield.rs`): the aprons `0x04C3` draw `flat:apron:stands` (concrete slabs, aircraft stands with yellow lead-in lines and stop bars off both taxiways, a white-lined service road), `0x04C2` `flat:apron:tiedown` (asphalt parking with white edge lines, a yellow taxilane and rows of tie-down tees), the loop's four turns `flat:link:taxiway` (a yellow centre line between double yellow edge lines), the spurs `0x04F4` and `0x04F5` `flat:spur` (a yellow centre line and a runway holding position beside the runway end), and `0x04BE` `flat:windsock` (a segmented circle on grass), all real-airfield markings of our own; each keeps its #2306 outline and edge crossings, the markings sized in metres from the box the name carries.
  The loop's straight sides are the island's ordinary road squares (`0x0566`, `0x0572`) and keep their road look.
- Bush clumps (issue #2214): `0x075C`-`0x076F` draw `tree:lowpoly:clump:<leaf>`, three trunkless round crowns, with the leaf band picked from the mean colour of each shape's picture.
- Scattered crowns and forest edges (issue #2228): the 25 `tree:row` rows of the lone-tree patches (`0x03B5`-`0x03BD`, `0x0770`, `0x0774`, `0x077C`, `0x07A1`-`0x07A5`, `0x07A8`-`0x07AF`) draw `tree:lowpoly:scatter:<count>:<seed>:<w>:<h>:<d>`: separate trunkless round crowns in a hash-picked mix of the four leaf bands, `count` read from the shape's picture.
  The 24 hedge-like rows (`0x0771`-`0x0773`, `0x0775`-`0x0777`, `0x0779`-`0x077B`, `0x077D`-`0x077F`, `0x0781`-`0x0783`, `0x0785`-`0x0787`, `0x0789`-`0x078B`, `0x078D`-`0x078F`) draw `tree:lowpoly:edge:light[:diag|:anti][:thin]:<w>:<h>:<d>`: a canopy block with round crowns on its outer faces and top, `diag` running as `/` and `anti` as `\` seen from above, `thin` the single line.
  `0x050C`, `0x050F` and `0x0512` draw `tree:lowpoly:clump:mid`.
  The trailing `<w>:<h>:<d>` is the box over its longest side (two decimals, from `shapes.csv` or the row's `min`/`max`): the mesh is drawn in those proportions, so its crowns are round once fitted and the fit does not turn it.
  `0x3F19` is a bin, not a bush, and stays on `bush:clump` until #2271.
- Kenney Nature Kit trees (issue #2326): the Kit's bark and dark leaves have no island-palette colour (bark drew salmon, dark leaves blue), so 19 trees and one bush draw `tree:lowpoly:round:<bark>:<leaf>`, `tree:lowpoly:pine[:<leaf>]` (needles in that leaf band) or `tree:lowpoly:clump:<leaf>`, the bark and leaf band read from the mean colour of each shape's picture.
  The rest (issue #2327): 12 more trees draw those generators, banded beside the #2326 ids whose pictures match; the palms `0x0595` and `0x3B13` draw `tree:lowpoly:palm:<olive|green>`, the agaves `0x3B0B` and `0x3B0A` `plant:agave` and `plant:agave:flower`, and the sapling `0x3B08` `plant:sapling` (`plants.rs`), colours sampled from each shape's picture.
  The standing stone `0x407C` keeps its Kit stone, tinted to the island's rock grey (it has no grey-green); the tunnel portal `0x05F1` keeps its modern-look cave dress (#1965).
- Power station stacks and transmission towers (issue #2216): `0x0316` and `0x0318` draw `tower:chimney` (near-white tiers, outside the palette range the modern look cuts windows into), the nine `0x05B3`-`0x05BB` towers `pylon:lattice`, from pictures of the shape.
- Substation pads (issue #2229): `0x05A7` and `0x05A8` draw `transformer`, a tank with bushings and four conductors, from a picture of the shape.
- Tall lattice structures (issue #2274): `0x4092` draws `crane:tower`, `0x4099` `mast:radio` and `0x402D` `tower:eiffel` (`towers.rs`), from pictures of the shape; the crane's jib runs along x, ending toward -x, because its box is long in z. The anchors `0x05A7`/`0x05A8` stay `transformer` (#2229).
- Playground props (issue #2275): `0x3F42` draws `swing:set` (tan A-frames, a top bar and three dark seats on hangers) and `0x404F` `seesaw` (a footing, a wedge pivot and a tilted plank with end handles), from pictures of the shape (`towers.rs`).
  The flat line figures `0x0459`-`0x045B` stay on `pylon`, whose zero-height box draws them flat like the game's.
- The rest of the MISCELLA props (issue #2291): `prop:coffin`, `prop:grave`, `prop:haystack`, `prop:beams:1`/`:2`, `prop:gun:bipod`, `prop:pool` and `prop:lean-to` (`props.rs`), slab tables read from the prop sheet; the gun on its bipod and the pool follow the larger views, and the sheet shows the readings hold.

## Keys

| Key | Default | Meaning |
|---|---|---|
| `id` | required | The shape id, as `0x` and four hex digits. |
| `min`, `max` | the shape's `shapes.csv` box, raised by its `lift`, a zero-thickness axis widened by 0.05 m each side | The box, in [I1] metres; both or neither, set only to override `shapes.csv`. A row with the `plane` key and a shape with no `shapes.csv` box must set them. |
| `class` | `"other"` | `plane`, `car`, `train`, `boat`, `building`, `ramp`, `person`, `tile` or `other`: the fallback colour of its box, flat quad or sprite. |
| `solid`, `pass_through`, `flat`, `sprite` | `false` | The collision and drawing flags. |
| `plane` | none | `"prop"` or `"jet"`: a clean-room plane model (issue #1850), dressed by `planes.toml`. "prop" is a shape whose walk turns a part by ROTZ on the propeller phase word 0x14 (`stuntreel sod-census --rot`). |
| `generator` | none | A named procedural mesh from stunt-core's `open_model_gen` (issue #1863). |
| `yaw` | 0 | Quarter turns about `+y` for the generator's mesh; needs a `generator`. |

A row leaves out a key that holds its default.

## Where a row goes

Each file opens with `group = "<file stem>"` and holds its rows in ascending id order.
`group_of` in [`python/stunt_reel/open_props.py`](../../../python/stunt_reel/open_props.py) decides a row's file from the row and its `shapes.csv` row, and `tests/test_open_props.py` fails for a row in any other file, naming the right one.
In order:

1. A row with `plane` goes in `planes.toml` here, the boxes `data/open/planes.toml` dresses.
2. A shape with a `shapes.csv` category goes by it, and a `crater` generator to `hills`: `flat piece` to `ground-water` (coast, lake and water generators), `ground-roads` (road, highway, runway and grey generators) or `ground-fill`; `hill` to `hills` (a tunnel generator to `structures`); `tree` to `nature`; `town block` and `building` lots to `buildings-lots`; other `building` to `buildings`; bridges, fences, walls, tunnels, towers and masts, water and docks, signs and small props, and stadiums to `structures`.
3. Any other row goes by class and generator: `boat` to `vehicles-water`; helicopters, balloons, airships, UFOs, the paraglider and class `plane` to `vehicles-air`; the MILITARY catalog to `vehicles-military`; `train` to `vehicles-rail`; `car` and other `vehicle:` generators to `vehicles-road`; `hill:` generators to `hills` and `tunnel:`, `stadium:` and `stonehenge:` generators to `structures`; class `building` to `buildings`; `letter:` generators to `actors-letters`; `building:`, `dock:`, `flat:` and `scenery:` generators to `actors-building`, `actors-dock`, `actors-flat` and `actors-scenery`; the rest to `actors`.

Find an id with `rg 'id = 0x3E57' data/open/props/`.
The loader refuses an id in two files, a file whose `group` is not its name, and rows out of id order.
A file stays under 24 KiB; past that it splits by kind into `<group>-<kind>.toml`, with `group_of` taught the split: `actors` keeps its `building:`, `dock:`, `flat:`, `ramp:`, `rock:` and `scenery:` rows in `actors-building.toml`, `actors-dock.toml`, `actors-flat.toml`, `actors-ramp.toml`, `actors-rock.toml` and `actors-scenery.toml`.

Look rows from #2289: 0x3F02-0x3F06 (towels), 0x3F09-0x3F0B (boulders) and 0x3F15 (hedge) were set from the game's shape pictures, colours and layout only, no geometry.
