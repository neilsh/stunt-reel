# Open models

The look brief for open models: what a row's model must look like and how a new modelling stack starts.
Every open-model family plan cites this folder and says how its rows meet it; the [reviewer](../../.claude/agents/reviewer.md) checks diffs against it.
What an open model is: [GLOSSARY](../../GLOSSARY.md) **Open model**.

| Page | Holds |
|---|---|
| This README | Likeness, colour, three sample rows, one family first, evidence |
| [`provenance.md`](provenance.md) | Which values a row may take from the game, and how an exception is approved (#2507) |
| [`budget.md`](budget.md) | Load and size budget per pull request (#2510) |
| [`orientation.md`](orientation.md) | Which way a model lies in its box (#2511) |

Numbers a test checks live in `data/open/rules/*.toml` or the data they derive from, never in these pages; a page states the rule and links the test.
Per-family detail stays in the family's issue or work folder, not here.

## Likeness

A model is the same kind of object as the game shape, keeps its general dimensions and fits the same basic description, but it need not match the shape exactly.
A little different or more detailed is preferred: spend spare triangles on detail the game leaves out, rather than on copying its faces.
Avoid blocky models: an organic or curved subject (an animal, a rounded prop) does not take a plain box silhouette when its triangle budget allows more.
Other objects that are not boxy buildings prefer facets and angles (tapers, wedges, chamfers, angled planes) to stacked axis-aligned boxes.
Grade kind and silhouette, not sameness, with the #2272 rubric (two notes added by the #2559 sample): `wrong-look` is a clear miss in outline, a colour or pattern that tells what the object is, or a missing notable detail of the game shape; a different colour, layout or roof is not one when the kind reads the same.
Aircraft, vehicles and ships are judged by their parts, not their paint ([#3203](https://github.com/neilsh/stunt-reel/issues/3203)).
The blind grade adds `too-close`: ours reads as a copy (same masses, roofs and colours on the same parts) and `same-lettering` (the game's own words on a sign), each of which fails the row; only Neil's recorded answer waives `too-close`, while `same-lettering` takes a written reason (#2559).

A kind-based family's row says what, and the recipe says how: `kind` (a snake_case enum of the family), `seed` as a row field, and optionally family-specific fields such as `front`, `style`, `features`, `paint` and `trim`.
Choose family names and visual values by eye, never a part's place or size; no sign words, only the family's pictograms ([#2559](https://github.com/neilsh/stunt-reel/issues/2559)). _Source: [#2272 rubric](../../work/2026-12/2272_open-model-audit/rubric.md); the notes, `too-close` and the row contract: [#2559](https://github.com/neilsh/stunt-reel/issues/2559)._
A `plane` row may give sizes and places, as shares of its box or of a host part, chosen by eye (the owner accepted this for the plane rows, 2026-12-25, [#3621](https://github.com/neilsh/stunt-reel/issues/3621)).

The triangle budget a model may spend is `stunt_gen::budget` ([`recipe.rs`](../../crates/stunt-gen/src/recipe.rs)), from a shape's `tris` in [`shapes.csv`](../../data/open/shapes.csv) and its placement count, which adds a far version's `placed` in [`far-shapes.csv`](../../data/open/far-shapes.csv) to `near` ([ADR 0069](../adr/0069-open-models-draw-from-an-ordered-list-of-shape-packs.md)).

A prop whose parts would fill a film's view from inside can leave the view while the eye is in its `hide_inside` box ([Keys](../../data/open/props/README.md#keys)).

## Colour

Open models draw in the island palette: each scene entry below 200 keeps its lightness and takes the hue and chroma of the nearest anchor in [`data/open/palette.toml`](../../data/open/palette.toml), and a near-grey takes a cool blue-grey ([`island_palette.rs`](../../crates/stunt-core/src/island_palette.rs)).
So a colour can land on another hue than the one drafted.
A film's night, brightness and saturation fades apply after the recolouring, to the recoloured entry, so a fade never picks another anchor.

- The one yellow anchor is school-bus yellow (254, 217, 99), which holds scene entry 95 in the classic snap.
  The modern look draws each colour in the hue of its nearest anchor, so a colour whose nearest anchor is this one draws yellow and any other does not.
  Check each yellow on the prop sheet.
- The darkest browns and olives snap blue: entries 64-65 and 100-103 are dark and low in chroma, so their nearest anchor is the blue-grey road or asphalt; a brown, olive or bark ramp starts above them.
  The test `the_darkest_browns_snap_blue_on_the_island` ([`island_features.rs`](../../crates/stunt-scene/src/island_features.rs)) computes which entries of the brown and olive ramps (64-75, 100-127) snap blue from `palette.toml`; a palette change that moves them fails there, and this line moves with it.
- The modern look draws a pack model's own corner colours instead of a palette index, but still gives each the hue and chroma of its nearest anchor, so the same snaps apply ([modern look](../modern-look.md)).
- In a `stunt-gen` recipe, a face wholly in the swatch `SIGNAL_ORANGE` takes entry 202, the pennants' orange above the scene entries, and keeps its own colour in both looks ([#2952](https://github.com/neilsh/stunt-reel/issues/2952)).
- A face wholly in the swatch `SEA` takes entry 208, the island's water, which is also above the scene entries, so a coast tile meets the sea around it ([#3450](https://github.com/neilsh/stunt-reel/issues/3450)).
- Check every new colour on a prop sheet beside the game shape; a snap seen on a sheet but not yet tested goes on the family's issue, and joins this list with its test.
  The retro's other snaps (light olive to vivid green, grey-green, 64-67 and 102-108) have no test yet, so they are not rules here.
- A recipe takes a role's colour from [`swatch`](../../crates/stunt-gen/src/colour.rs).
  A local constant is allowed only for a per-prop likeness colour or a colour no role names, with a comment saying why.
  Variety comes from `swatch::X.darker(..)` or `.lighter(..)`, or from row values.
  A level face below the eye in a water-ramp blue (entries 136-143) draws as rippling water in the modern look unless its recipe names another ground for it ([ground](#ground)).
  Add a role when a second recipe needs it.

A face may also glow at night in a colour of its own, in the modern look alone ([modern look](../modern-look-sky.md#time-of-day)); its day colour is still the one above, and the light's colour snaps to nothing.
A `stunt-gen` recipe gives it with `Look::Emissive`; a pack's `[[asset]]` row names the materials of its `.glb` that glow, each in the file's `emissiveFactor` or the row's own sRGB `colour`:

```toml
emissive = [{ material = "windows", colour = [230, 160, 70] }]
```

- `activation = "always"` makes it glow by day too.
- A row that names a material the file lacks, or one with neither factor nor `colour`, fails to load; an `emissiveTexture` is ignored.
- A scene holds 120 distinct materials past the built-in ones, one glow on two kinds of [ground](#ground) or two [sheens](#sheen) counting as two; `stuntreel` warns when they do not all fit, and the faces of the rest lose their whole material: glow, windows, ground kind and sheen.

At night in the modern look, unless lamp light is turned off, a lamp near the eye lights the surfaces that face it ([lamps](../modern-look-sky.md#lamps)), so a lamp's own housing and pole can go dark and need a glow of their own.

A face has the modern look's windows only when it asks ([windows](../modern-look-finishes.md#building-windows)); a `stunt-gen` recipe asks with `Look::Windows`, and a palette entry brings none.

## Sheen

A face reflects the sun and sky only when it asks ([sheen](../modern-look-finishes.md#sheen)).
A `stunt-gen` recipe asks with `Model::sheen(sheen, matches_colour)`, which marks every face, at any slope, of every solid added so far whose colour matches.
Call it only where every such face is that material, before adding pieces that share the colour.
It joins a glow, a window or a ground kind; a window is drawn over it, so a building's glass keeps the window look and `Sheen::Glass` is for vehicles and aircraft.
Each new pairing takes one of the scene's [material slots](#colour).
The `vehicle` recipe's cars, vans, buses, trucks, racers and motorcycle, the helicopters `0x3E57`, `0x3E3E` and `0x3E12` and the bubble canopy of every `open_model_plane` plane name one, as does the street sweeper `0x4159`; the gate table `SHEEN_KINDS` lists the `stunt-gen` kinds that do.
`open_model_plane` sets the canopy's slot itself, as it has no `Model`.
An olive (military) `vehicle` row stays matt, and a recipe marks its own materials before adding lamps, signs or riders that share their colours.

## Ground

The modern look draws a level face of a scenery prop (`abs(normal.y) > 0.95`) by its colour ([ground materials](../modern-look-finishes.md#ground-materials)) unless its material names a kind: plain, grass, sand, tarmac or water.
A `stunt-gen` recipe names one with `Model::ground(kind, matches_colour)` ([`model.rs`](../../crates/stunt-gen/src/model.rs)), which marks every solid added so far whose colour matches (a solid painted face by face, per face), on its faces with `|normal.y|` above 0.1; the kind shows only on the level ones.
A face with a [sheen](#sheen) takes no ground pattern and no water, whatever it names.
Water is `GroundKind::Water` on faces painted `swatch::WATER` or `swatch::SEA`, and a blue paint on a roof or awning is `GroundKind::Plain`; the building recipe marks its own blue paints.
A face a recipe means as ground is marked too: grass as `Grass`, sand, dirt or clay as `Sand`, and a road or paving as `Tarmac`.
The building recipe marks a mass with `open_ground` (a lawn, plaza, patio or lot) by its colour: green as `Grass`, `SAND` and `DIRT` as `Sand`, any other as `Tarmac`.
`Model::ground_swatches` marks `swatch::GRASS`, `SAND`, `DIRT`, `ROAD` and `ASPHALT`, so call it only where every face in those colours is ground, since `DIRT` is also a vehicle paint.
A grey is marked only where the recipe calls the face paving, and a roof, wall, boat deck or hull is never marked.
A test fails a level face that would draw as water unmarked (`no_level_stunt_gen_face_draws_as_water_unmarked` in [`stunt_gen_gates.rs`](../../crates/stunt-scene/src/packs/stunt_gen_gates.rs)).

## Turning wheels

A wheel turns when its joint is on `ROLL_OPERAND`, a bank word of our own ([`wheel_roll.rs`](../../crates/stunt-core/src/scene/wheel_roll.rs)).
The angle comes from how far the actor drives across the axle, over the pivot's height above the model's lowest point, at most 1.5 turns a second.
All of a model's wheels share one level axle, `+x` for a model whose nose is `+z`.
A road wheel keeps its tyre and hub still and turns five holes on the hub ([`hub_holes`](../../crates/stunt-gen/src/parts/wheel.rs)); a spoked wagon wheel turns its spokes and hub inside a still rim.
`Model::try_decal_turning` turns a mark on a face that stays still, so that a round part need not turn to look as if it does.

## Three sample rows first

Every new open-model family (a new row set drawn by one recipe, template or generator kind) posts a sample before its other rows are drafted, including a family under a stack that already has its go.
The sample is three rows chosen to span the family: a common one, a mid one and an unusual one.
Each row is shown as our model beside the game shape on a prop sheet, and in film frames where films show the shape, drawn by `mise run open-compare -- --ids <ids>`; a row no film draws is listed as "not on screen in catalogued films" and gets its prop-sheet views alone; attach the PNGs to the issue and in the project thread.
The sample rows live on a draft PR: nothing merges, and no other row is drafted, until **Neil** records a go on the issue (a comment, or a message the coordinator cites); only then is the PR marked ready.
A change request from him is answered with a new sample of the same three rows, not by drafting on.
Whoever records his go, or a change request, on a sample messages the thread that owns the sample PR right away, naming the PR and quoting his words.
A thread whose sample is waiting posts its go card once, puts the PR number on the issue, and is then stopped or handed off.
Before he sees it, the sample gets one blind grade by a cheaper grader, Haiku at `xhigh` or dsh ([how-to](../howto/blind-grade-open-models.md#grade-a-new-familys-sample)): a row graded `too-close`, `wrong-kind` or `wrong-look` is redrawn, or shown with its grade and the reason to keep it.
After that grade and before the go card, a fresh Opus subagent critiques the sample's pictures, and the thread fixes what it finds, or says on the card why not (#3514).
A redrawn sample after a change request gets both steps again before it goes back to him.
The grade and the critique do not replace his go; his eye is still the gate, and after the go the family takes the normal path: blind grade, review, merge.
An approved row whose drawing changes after his go, for a later grade or any other reason, is shown to him again beside the approved picture and waits for a new go; the family's other rows do not wait for it.
Counter-example: PRs 2546 and 2549 merged 99 block-building rows before Neil saw their sheets; many were exact copies, and the #2559 redo took the rest of that day.

## One family first

A new model source (a kit or dataset), a new pack (`data/open/packs/<name>.toml` or `assets/packs/<name>/`) or a new recipe system ships one family first.
Its pull request reports a go/no-go on blind grades, load time (native and wasm, against what those ids draw today), bytes (wasm, rows, models) and upkeep (recipe lines, row keys, any bake step).
The second family waits for Neil's recorded go on the issue.

A new family under a stack that already has its go is not a new stack: the `stunt-gen` ports under #2514 follow that issue's order, and each still takes the sample step in § Three sample rows first.
New procedural families and reusable parts belong in [`crates/stunt-gen/`](../../crates/stunt-gen/README.md) and ship as `[[recipe]]` rows in [`data/open/packs/stunt-gen/`](../../data/open/packs/stunt-gen/); the legacy `open_model_gen` generators are soft-frozen per [ADR 0072](../adr/0072-new-procedural-open-models-consolidate-in-stunt-gen.md).

## Evidence

Each rule above and where it was decided or proved:

- **Likeness:** Neil, 2026-12-11, for the sand3d families (the tower family's [PR 2440](https://github.com/neilsh/stunt-reel/pull/2440) applies it); the #2272 audit graded 947 of 2,071 rows wrong (818 `wrong-look`, 129 `wrong-kind`; generator retro R1, #2506). _Source: [#2272 audit](../../work/2026-12/2272_open-model-audit/README.md)._
- **Avoid blocky models:** Neil, 2026-12-19: the horse `0x3B10` should be less blocky and we should avoid making objects blocky in general ([#2361 decisions](https://github.com/neilsh/stunt-reel/issues/2361#issuecomment-7874110024)); he also said, in the project thread that day, that he prefers facets and angles to boxy blocks.
- **Colour:** `the_darkest_browns_snap_blue_on_the_island`; the anchors and who picked each are in `palette.toml`'s header.
- **One family first:** generator retro R3 (#2508, Neil 2026-12-12); the example is the `stunt-gen` tree spike [#2449](https://github.com/neilsh/stunt-reel/issues/2449) and its [go](https://github.com/neilsh/stunt-reel/issues/2449#issuecomment-7644227284); the counter-example is sand3d, five templates in one day, then paused (#2508).
- **Three sample rows:** retro 2026-12-17 item 3 (Neil chose "sample three rows first"), [#2740](https://github.com/neilsh/stunt-reel/issues/2740); the counter-example is PRs 2546 and 2549, 99 block-building rows merged before Neil saw their sheets, redone in #2559.
- **Go relay and waiting sample:** project retro 2026-12-21, [#2915](https://github.com/neilsh/stunt-reel/issues/2915): PR 2874 got Neil's go on its samples and its branch had no new commit for about ten hours after.
- **Opus critique before the card:** project retro 2026-12-24, [#3514](https://github.com/neilsh/stunt-reel/issues/3514): Neil had been asking for an Opus review thread by thread.
- **Grade the sample first, show a changed row again:** retro 2026-12-23, [#3230](https://github.com/neilsh/stunt-reel/issues/3230): blind grades run after Neil's go called approved rows copies or wrong, and they were redrawn (PRs 3073, 3110 and 3112); in PR 3126 he kept a flagged one.

What an open-model pull request attaches (prop sheet beside the game shape, `mise run open-model-stills`, film frames where films show the shape, a final Opus grade, with Haiku or dsh allowed on earlier rounds and Sonnet never (#2509, #2739)) is in [Write a stunt-gen recipe family § 9](../howto/write-a-stunt-gen-recipe.md#9-grade-blind-then-attach-the-evidence); the grade itself is blind, by [Blind-grade an open-model PR](../howto/blind-grade-open-models.md), and the reviewer blocks a pull request without it, except a new family's three-row sample on a draft PR with no recorded go, which needs only its sample round (§ Three sample rows first).
