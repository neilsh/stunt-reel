# Journal

## 2026-12-21 - Continue PR #2893, road vehicles

PR B implements the approved 41-row road-vehicle portion of issue #2523.
Its manifest matches the approved IDs.
The remaining 27 IDs in the issue plan are outside this PR.

Neil confirmed `0x4140` as a pickup and specified the `0x4105` backhoe with a rear digging arm and no front bucket.
The recipe rows preserve both directions.
Neil approved a new hand-picked school-bus yellow anchor for `0x414F` in the project thread on 2026-12-21.
Neil later directed that `0x4134` be represented as a postal truck.
The original game render is a black limousine, so the new van recipe intentionally follows Neil's direction rather than that shape.
Sol recommended an upright white delivery body with restrained blue trim, keeping `0x4134`'s original bounds and omitting copied source markings.

The first seeded stripe test for `0x4136` and `0x4137` failed because both seeds selected the same random branch.
`Cx` now carries the row seed, the stripe height uses its low bit, and `same_kind_striped_vans_vary_by_row_seed` passes.

An Antigravity/Helium review and an independent blind Opus round found geometry and livery defects.
Sol advised on their bounded corrections, including the placement of `0x4158`'s two red stripes and the combine, van, awning, dozer, pickup-lamp and door geometry.
The current pass updates those designs; final sheets and grades will be recorded after rerendering.

The project data root is read-only in this session.
Stills and comparisons are rendered from a scratch copy of the available capture and archive data.

The final22 anonymous sheet covers the 41 PR-B ids (seed 252322).
Fresh Opus xhigh graded 37 `ok` and four `wrong-look`: `0x413F`, `0x4118`, `0x3E47` and `0x410E`.
Raw key and grades are saved as `final22-blind-key.csv` and `final22-blind-grades.csv`.
These are not accepted as final: review and any source-supported corrections are still pending.
The grader read `0x4113`'s faceted load as either a mixer drum or a boat-like hull, but marked it `ok`; the approved description remains a cement truck.

Final23 (seed 252323: 40 `ok`, 1 `wrong-look`) and final24 (seed 252324: 36 `ok`, 3 `wrong-look`, 2 `wrong-kind`) are saved as raw key and grades.
In a later round, not saved, Neil superseded the postal truck: `0x4134` is a black limo, `0x4136` carries a generic postal emblem and `0x4137` is plain.

## 2026-12-22 - Finish PR #2893 (cloud thread)

Rendered the 41 PR-B ids at the head (merge of main `e6487b633`) and graded them blind: `final25` is 38 `ok`, 3 `wrong-look`.
`0x4158` has no number and `0x3E47` no red cross by the plan's lettering and emblem rule, and `0x3E36` is a lowboy where the game's bed is a rigid straight deck (`0x3E4F`, the same kind, graded `ok`); all three are waived in the PR body.
Neil's directions of the unsaved round (`0x4134` black limo, `0x4136` generic postal emblem, `0x4137` plain) graded `ok`.
`open-model-stills` rendered all five fixed ticks.

Neil's pinned comments on the 41-row prop sheet (2026-12-22): fix `0x3E36` (now `truck` `flatbed`: one thick dark rigid deck on the full chassis with a rear tandem; `0x3E4F` stays a lowboy), use a red cross on `0x3E47` (the `mark` feature draws a red cross on its white panel; this replaces the plan's no-red-cross rule), make the police rows black and white (`0x413F`, `0x4143` trim black), make `0x4143` a police wagon rather than a sedan (kind `wagon` with `light_bar`, black lower doors; the Crown Victoria `cruiser` sedan feature tried first was removed), give the `0x413F` van a wider black band with a white cab door, and the red marks floating in air on `0x4158` (its stripes stopped at the windows and now lie on the deck, roof and hood).
`final26` graded all 41 `ok` after the first set of those changes and `final27` (41 `ok`) after the police wagon and the van's band; the three `final25` waivers are gone.

## 2026-12-22 - PR C: rail and special rows (cloud thread)

Ten new kinds in `recipes/vehicle/rail.rs` (locomotive, coach, box_car, caboose) and `special.rs` (dragster, formula, motorcycle, cart, cage_wagon, saucer), written by Ember from piece tables and reviewed against the before sheet of the game shapes.
Blue and navy rows (0x4102, 0x4103, 0x410B, 0x411F, 0x4145, the saucers' fins) take slate for their level faces, as in PR B; darker blues also snap into the water ramp, so those rows shade with slate.
The three brown saucers (0x4172-0x4174) have different boxes (2, 4 and 8 wide) but one design, so they set `front = "n"`; otherwise the longer side picked a different nose per row.
The legacy `vehicle:ufo` and `vehicle:caboose` arms are retired with the rows' `generator` lines (no row names them any more); the other rail and motorcycle arms stay for rows outside PR C (#2838).
Review fixes (same day): the 0x4103 and 0x411D bands now lie on the straight hull (z to .78, half inside it) and 0x4103's `skirt` feature, not the trim colour, picks the tall red band with the silver skirt; the saucers' fins are wedges rooted in the hull (four small pads graded `wrong-look`: "oval raft, blue pads"); the sand3d 0x4145 row, its GLB and `rows/car.toml` are removed (the car template stays as the how-to's worked example, without rows); `vehicle:sports` is retired with its four rows' generator lines.
Neil's comments on the PR C sheet (2026-12-22), each a deliberate departure from the game shape where the two differ:

- `0x401C`: open between black bars, no end walls.
- `0x4046`: a platform cart with a push handle at its tail.
- Dragsters: after Neil's three top-fuel photos (needle chassis, thin front wheels, front wing, exposed engine; tall strut wing on the `wing` row).
- `0x4103`: after an Amtrak locomotive photo (silver, blue wedge cab, red stripe); the `skirt` feature became `wedge_cab`.
- `0x411D`: after a green-and-yellow hood diesel photo, with the photo's two-axle trucks where the game draws three axles.
- Cabooses: after a wooden caboose photo (overhanging roof, green-framed windows, railed platforms, roof walks); the cupola stays off-centre as the game has it.
- `0x416D`: the `0x416B` car with its roof doors open over a missile (`missile` feature, replacing `dome`); its prop box took the shape's true half-width, 0.55 (`data/open/shapes.csv`), from 0.37.

No logo, lettering or number from any photo is modelled.
Round 9 (not saved) graded five rows `wrong-look`, which added the swept saucer wings, `0x410A`'s door and roof flaps on the open car; round 10 (not saved) then graded the three finned saucers `too-close`, so the finned saucer became a sixteen-sided hull with a chrome rim, stub wings with upright tip fins, twin guns and thrusters, and `final30` graded it `ok`.

Neil's later comments (2026-12-22), after `final30`:

- `0x401C`: after a carved circus wagon photo, with bars on all sides as Neil asked (corner figures, roof scrollwork, flags, spoked wheels).
- `0x4170`: Neil asked for a better motorcycle and said it need not follow the game closely; now a red cruiser with a helmeted rider.

Round 12 (not saved) graded the cart `too-close`; it took a steel rim, casters and an upright hoop handle.
Round 13 (not saved) passed the cart and graded `0x416B`, `0x416D` and `0x4160` `too-close` and the two slab dragsters `wrong-look`, on designs rounds 10 to 12 had passed or barely changed; the box cars took ribs and `0x4160` portholes, the dragsters were left as Neil's photos have them, and `final31` graded all 27 `ok`.
