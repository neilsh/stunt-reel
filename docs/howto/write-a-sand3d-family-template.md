# Write a sand3d family template

A family is one template, `assets/packs/sand3d/templates/<family>.py`, drawing every prop id of one kind (cars, houses, towers), and one rows file, `assets/packs/sand3d/rows/<family>.toml`, naming each id and its parameters.
This guide takes you from a family's ids to a merged pull request; [Bake the sand3d pack](bake-the-sand3d-pack.md) covers the bake itself, and [`templates/car.py`](../../assets/packs/sand3d/templates/car.py) is the worked example.

## 1. What you are making

- **The box contract.** The bake calls your head function as `<family>(L=, W=, H=, budget=, **params)`, in millimetres.
  Your model must fill exactly W across x, L along y and H up z, its lowest vertex at z = 0; the bake fails a model off its box by more than 0.1 % or off the ground by more than 0.5 mm.
- **You own orientation.** The loader never turns a sand3d model to fit its box (ADR 0069); only a row's `yaw` (0 or 2) turns it.
  sand3d's +Y becomes the game's -z; the game's road vehicles face +z (checked on the car sheet's front views, as its [aircraft](../../research/parity/aircraft/hero-aircraft-orientation.md) do), so `car.py` draws its front at -Y.
  Check one id on the sheet (section 9) before writing them all.
- **`budget`** is the most triangles the model may hold (section 5).
- **`seed`** is the prop id; use it for repeatable variation, never `random`.

## 2. Look first

```bash
mise run sand3d-rows -- --family F --list        # the family's ids, comma-separated
mise run prop-sheet -- --ids <ids> --out build/scratch/F-today.png
mise run open-compare -- --ids <ids> --out-dir build/scratch/F-frames
```

`--list` reads the family's generator names from `FAMILIES` in [`sand3d_rows.py`](../../python/scripts/sand3d_rows.py); add your family's names there first.
An id with no `tris` in `data/open/shapes.csv` is left out, since it has no budget.
Look at the right half of each sheet cell (the game shape) and write one line per group of ids: what it is, its outline, its colours, any markings a person would name it by (a red cross, a roof sign, camouflage).
Those lines become your styles and parameters.
When the game shape is itself a handful of simple solids (the trees: spheres, pyramids, tapered trunks), measure the pieces off its faces instead of drawing them by eye: export it (`stuntreel export-gltf --archive SUPERSET.ALL --shape 0x.. --out build/scratch/0x...glb`), read each face's corners and colour, and write them in fractions of the box; where the shape floats its crown over a bare floor (the game's far trees), add a trunk down to the floor, as `rows/tree.toml`'s header describes.
When the ids share no handful of styles (the house lots: lawns, yards, hedges, barns, slabs; the tower lots: plazas, wedge towers, gravestones, tents), copy `house` or `tower` instead: each row lists its pieces, read from the game shape's sheet, and the template draws each kind of piece into its box (`tower` also shares out the budget its other pieces leave among its shafts' windows).

## 3. Pick a reference template

Copy the structure of the template nearest yours:

| Template | Shows how to |
|---|---|
| `car` | build styles as tables of side-view outlines; wheels; optional extras (stripe, camouflage, emblem, roof items) |
| `house` | lay a varied family out as a list of pieces per row (a kind and a box in fractions), when no handful of styles covers its shapes; roofs, outlines (`plan`, `side_x`, `side_y`) |
| `tower` | add kinds of piece of your own (`tower`, a windowed shaft with a lobby and roof kit; `tower_plan`, a shaped shaft banded with windows) to the shared lot pieces, and share what the row's other pieces leave of the budget among them, spending it on detail in a fixed order |
| `tree` | draw a family whose game shapes are built of spheres, pyramids and thin triangles from pieces measured off those shapes' faces; share what its other pieces leave of the budget among its balls, biggest finer first; a row too big for its budget comes already cut (its hidden balls dropped, or a many-ball crown listed as one `crown` hull); let the seed nudge each piece, so a model is the game's kind without being its copy |
| `boat` | draw a family of a few kinds as a table of pieces per kind (each a box in fractions and a colour role), so a row names its kind and colours; a lofted hull in bands of colour, deckhouses, sails, spars |

The head function is the table of contents ([guidelines](https://github.com/Sandflow-ai/sand3d/blob/main/docs/guidelines.md) §1): it asserts its enum params, cuts the box, calls one function per sub-assembly and returns an `s3d.assembly` (`car` turns it with `s3d.transform`, since its styles face +Y); `house`, `tower`, `tree` and `boat` instead loop over pieces (the row's, or its kind's), drawing each into its box.
Keep a template short: a style is a row of numbers in a table, not a new branch of code; `car.py`, with nine styles and four optional extras, runs to about 330 lines.

## 4. The parts library

Everything is placed by cutting boxes, never in world millimetres.
[`parts/box.py`](../../assets/packs/sand3d/parts/box.py)'s `Box(w, l, h, x, y, z)` is a box whose bottom centre is at (x, y, z); it has two methods:

```python
body, cabin = box.split("z", 0.55, 0.45)  # bottom to top; "x" and "y" run - to +
walls = box.inset(dx=10, dy=10)  # shrunk each side; dz comes off the top only
```

| Part (module) | Fills its box with |
|---|---|
| `block` (`solid`) | a plain box |
| `prism` (`solid`) | an outline in box fractions pushed through the box: `along="x"` takes a side view (u -Y to +Y, v up), `along="y"` a front view |
| `cylinder_in`, `cone_in` (`solid`) | a round solid stretched to the box; `n` facets, a multiple of 4 |
| `wheel`, `wheel_pairs` (`wheel`) | tyres about x; a pair per axle, flush with the box's sides and floor |
| `gable`, `hip`, `pyramid`, `flat_parapet` (`roof`) | roofs |
| `window_band`, `pane_grid` (`window`) | glass slabs on a box's faces |
| `door` (`door`) | a slab on one face |
| `ball`, `solid`, `leaf` (`tree`) | a ball of 16, 20 or 80 triangles stretched to its box; the convex hull of given corners; a thin flat leaf through three or four corners |
| `hull`, `deckhouse`, `junk_sail`, `spar` (`hull`) | a hull lofted from a pointed plan outline, its bow at -Y, one solid per band of colour (such as bottom, topsides and deck); walls with a window band and a roof; a battened sail; a square rod between two points, its corners clamped into a box (an oar, a gun barrel) |
| `piece`, `fraction`, `check`, `cost` (`lot`) | a row's piece of a given kind (block, roofs, sheds, round, cone, mound, outlined `plan`, `side_x`, `side_y`) in its box in fractions, its checks and its rough triangle cost |

Every part takes `colour=` (a swatch name or `#rrggbb`) and builds inside its box; `block`, `cylinder_in`, `cone_in` and the roofs fill it exactly, and `prism` fills each axis its outline spans from 0 to 1, so a template's size flows from L, W and H alone.

**Do:** cut sub-boxes and hand each to a part; derive every size from the box; import parts as `from parts.solid import block`.
**Don't:** place anything at absolute millimetres (a real-world size such as `tower`'s 3.5 m storey may set a count or a height, clamped so the part stays inside its box); read a file, the environment or the clock; import anything but `sand3d`, `math`, `dataclasses`, `typing` and the pack's own modules; use a relative import; call a round verb (`cylinder`, `cone`, `sphere`, `revolve`, `loft`, ...) outside a `with s3d.facets(n):` block (or import one by name); call `facets` at module level.
`tests/test_sand3d_parts.py` refuses each of those but the first, because the bake's staleness hash covers only a program and the pack modules it imports.

A new part goes in `parts/` with the same contract (box in, one object or a list out).
Editing a part restales every row of every template importing it, so batch such edits into one bake.

## 5. Budget

The bake hands each model `budget`: ten times the game shape's triangles clamped to 200-2,000, cut to `max(60, 100000 // near)` for a shape with `near` near placements on the island, never below the game's own count.
`style.facets_for(budget)` gives the facets per turn for round parts: 4 below 300 triangles, 8 below 1,000, else 12.
Drop detail by tier (`if budget >= 300: parts += lamps(...)`), never by decimating.
The Rust gate `every_sand3d_model_is_within_its_triangle_budget` is the check; the [resolution guide](https://github.com/Sandflow-ai/sand3d/blob/main/docs/guides/resolution.md) says what each verb costs.

## 6. Colour

Use [`parts/style.py`](../../assets/packs/sand3d/parts/style.py)'s swatches or a `#rrggbb` per id, through `paint` (one `s3d.material` per part, before any copy; [guidelines](https://github.com/Sandflow-ai/sand3d/blob/main/docs/guidelines.md) §7).
The palette has no true yellow: draw a yellow as ochre (`"ochre"`).
Open models draw in the island's own palette, so a colour can land on a different hue (a sage green drew as khaki or blue-grey); check each on the sheet and pick the nearest that reads right.
The gate `every_sand3d_colour_is_near_the_island_palette` refuses a colour too far from every palette entry.

## 7. sand3d rules

Follow sand3d's [guidelines](https://github.com/Sandflow-ai/sand3d/blob/main/docs/guidelines.md) §1-§7 and its [API](https://github.com/Sandflow-ai/sand3d/blob/main/docs/api.md); the parts use `box`, `extrude`, `poly`, `cylinder`, `cone`, `hull`, `scale`, `at`, `facets`, `material` and `smooth`, and `car.py` adds `assembly` and `transform`.
For natural forms read [trees-vegetation](https://github.com/Sandflow-ai/sand3d/blob/main/docs/guides/trees-vegetation.md) and [organic-forms](https://github.com/Sandflow-ai/sand3d/blob/main/docs/guides/organic-forms.md); for colour, [surface-colour-weathering](https://github.com/Sandflow-ai/sand3d/blob/main/docs/guides/surface-colour-weathering.md).

## 8. Parameters a picture decides

Each look parameter is an enum (`Literal[...]`) or a colour, with a default, and the head function asserts each enum; a pieces template such as `house` takes a list of pieces instead, each a kind, its box fractions and a colour, and asserts each kind and fraction.
The docstring lists every parameter with what in the game shape's picture decides it; that docstring and the sheet are all whoever fills the rows reads.
Prefer an enum over a number: "style van" is easy to read off a picture, "cabin 0.62" is not.

Scaffold the rows, then fill them:

```bash
mise run sand3d-rows -- --family F             # a row per id: seed and the template's defaults
```

Hand a Haiku agent the docstring, the sheet image and the id order of its cells, about 20 ids a call, and ask for one `params = { ... }` line per id with a few words of what the vehicle is; put those words as a comment above each row.

## 9. Bake and gate loop

```bash
mise run bake-sand3d -- --family F
cargo test -p stunt-scene --lib -- sand3d      # box, ground, budget, palette, pack total
mise run prop-sheet -- --ids <ids> --out build/scratch/F.png
mise run check                                 # once, before committing
```

Read a failure's message: the bake's extent error prints the model's and the box's sizes in glTF order (W, H, L), and the gate's names an axis in that order; a ground error means the lowest vertex is off z = 0, above or below; a budget error, a round part outside the facets tier you meant.
A row that fails twice on the same thing goes to an Opus session.

## 10. Grade and evidence

A model keeps the game shape's general dimensions and fits the same basic description (the same kind of object, recognisable), but it need not match the shape exactly; a little different or more detailed is fine, so grade silhouette and kind, not sameness (Neil, 2026-12-11); `wrong-look` stays the rubric's clear miss in outline, colour family or pattern, not a lack of exact sameness.
An Opus agent grades every row `ok`, `wrong-look`, `wrong-kind` or `unsure` from sheets of a few rows each, so each cell stays legible, naming the game shape before ours; fix parameters, or the template, until each row is `ok` or listed in the pull request with why it stays. _Source: [#2272 rubric](../../work/2026-12/2272_open-model-audit/rubric.md)._
A model need not copy the game's shape in detail: keep its kind, overall outline and colour family, and spend spare budget on detail the game leaves out (windows, a roof kit); tell the grader that more detail than the game is wanted, not a miss (Neil's choice for the tower family, [PR 2440](https://github.com/neilsh/stunt-reel/pull/2440)).
The pull request posts, as PNGs in its project thread and never committed: the family sheet (ours beside the game), today's sheet, `open-compare`'s film frames (naming ids no film shows), and `mise run open-model-stills`; its body carries `mise run open-model-score -- --vault-only` totals before (the base's `data/open/packs/sand3d.toml` swapped in) and after, the island's placed-triangle total and the pack's deflated size, the grade table, `bake-sand3d -- --verify --only <2 ids>` saying `same`, and `Waived: R9 propeller/gear/rotor (D3)` until those parts exist.

## 11. Gotchas

- The extent check measures vertices, not Blender's bounds; a turned part's bounds overstate it.
- A regular n-gon with a corner on +X spans its full diameter on both axes only when n is a multiple of 4.
- A slanted part can poke below z = 0 at a corner; the ground gate catches it.
- Pack modules run on Python 3.13 under the bpy wheel: no `lazy` imports, no `stunt_reel`.
- An unused parameter fails lint (ARG); a parameter every row leaves at its default is a sign it is not needed.
- `prop-sheet --packs` and `--packs-dir` only change the labels: the sheet draws the GLBs `data/open/packs/sand3d.toml` names, so bake a row (`bake-sand3d -- --only`) before you judge it on the sheet.
- Open models draw in the island palette: a neutral grey or white shows as a cool blue-grey, a grey-green as olive or blue-grey (`#587a5a` draws olive, `#849484` blue-grey), and dark browns such as `#783818` as red; check each new colour on the sheet.
- A 16-triangle ringed ball cannot take lumps: pushing its corners out makes shards; turn each ball instead, so neighbouring lobes do not line up into a square plan (found building the Rust `tree` template, #2449).
- A light olive (luma over 120) snaps to vivid grass green once the canopy shades it; draft it about 12% darker (#2449).
- A game shape's box can reach past its faces, to lines the game draws (an aerial, a wire): `0x06B8`'s faces stop at half its height, so its row adds a thin mast to the top; read each piece's fractions against the box, not the faces' extent.
- A parameter named like a part you import (`boat`'s `hull` colour beside `parts.hull.hull`) hides the part inside the head function: import the part under another name.
- A stripe, emblem or lamp must stay inside the box: inset the body it sits on (`car.py` narrows the body to `body_w` for its stripes and camouflage, and shortens it by `LAMP` at each end for its lamps).

## 12. Worked example: `car`

[`templates/car.py`](../../assets/packs/sand3d/templates/car.py) draws 21 ids with nine styles.
`STYLES` holds each style's numbers: wheel size and axles, the lower body's side outline, the cabin's trapezoid, trim blocks (a truck's cargo box, a racer's wing) and the lamps' band.
`car()` cuts the box into the vehicle and a band above it for a roof item, then calls `wheels`, `lower_body`, `cabin`, `trim_block`, `lamps`, `side_band`, `patches`, `emblems` and `roof_items`, each filling a box cut from the vehicle's; the whole turns a half turn so its front faces -Y.
Its rows, [`rows/car.toml`](../../assets/packs/sand3d/rows/car.toml), show the parameters a picture decided for each id.
