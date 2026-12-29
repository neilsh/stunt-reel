# The film script format

A film script is a TOML file that describes a film: scenes, their cameras and actors, and what happens when.
This page holds the rules of format version 1, under [ADR 0084](adr/0084-films-can-be-written-as-toml-scripts.md).
`stuntreel script check`, `build`, `export` and `list` read and write it.
[Write a film script](howto/write-a-film-script.md) walks through making one, and [a JSON Schema](../crates/stunt-script/schema/film-script.schema.json), generated from the script types, lets an editor complete and check the fields.
The words script, script scene, mark and place are defined in [the glossary](../GLOSSARY.md#film-scripts).

## Example

```toml
format_version = 1
title = "Barn run"
order = ["attack"]

[places]          # metres east and north of the middle of the island
field = [3180, -2560]

[cast]
camel = "Sopwith Camel 0x7F19"
truck = "grey tow truck 0x4150"

[sounds]
bang = { sample = "Explosion#7 0xC319", gain = 0.6, channel = 1 }

[scenes.attack]
length = 8
origin = "field"
marks = { hit = 5.5 }
cuts = [[0, "chase"], [3, "wide"]]
guns = [{ from = "camel", start = 3.5, stop = "hit", per_second = 8 }]
explosions = [{ t = "hit", size = 3, at = [0, 0, 1] }]
sounds = [["hit", "bang"]]

[scenes.attack.cameras.chase]
follow = "camel"
ahead = -7
up = 1.5
watch = "camel"

[scenes.attack.cameras.wide]
at = [7, 9, 1.5]
watch = "truck"
zoom = 1.2

[scenes.attack.actors.truck]
at = [0, 0, 0.5]
heading = 90
leave = "hit"

[scenes.attack.actors.camel]
path = [[0, 0, -160, 30], [5, 0, -25, 6], [6, 0, 10, 8], [8, 0, 70, 35]]
```

This example draws one warning: the `wide` camera watches the truck, which leaves before that shot ends.

## Top level

| Field | Rule |
| --- | --- |
| `format_version` | Required, `1`. Any other value, or none, is refused before the rest is read. |
| `title` | Required text. A film has no title field, so it is for people. |
| `order` | Required, at least one scene name. A scene named twice plays twice. A scene not named is a warning. |
| `places` | Name to `[east, north]`. |
| `cast` | Actor name to model text. Only the id at its end is read: `0x` and one to four hex digits, not `0x0`. |
| `sounds` | Name to `{ sample, gain, channel, loop }`. `sample` ends in an id as in `cast`; `gain` is 0.22, 0.36, 0.6 or 1.0 (default 1.0); `channel` is 0 or 1 (default 0); `loop` defaults to false. |
| `scenes` | Name to scene. |

Unknown fields are errors everywhere.

## Units

- Metres as `[east, north, up]`; `up` is height above sea level, not above the ground.
- Degrees: heading 0 is north and 90 east; a positive pitch is nose up; a positive bank is right wing down.
- Seconds from the start of the scene.
  Event times are rounded to the film's 50 Hz tick first and checked after, so cuts at 1.000 s and 1.003 s are at one time.
  Curves use the times as written, so marks and the rows of paths and values are held to 0 to `length` as written.
  A time may be a mark's name instead of a number.

## A scene

| Field | Rule |
| --- | --- |
| `length` | Required, at least one tick (0.02). |
| `origin` | The place its positions are measured from; without one, the middle of the island. A camera, actor or explosion with `at` or `path` may name its own `origin`. |
| `marks` | Name to seconds, from 0 to `length`. |
| `cuts` | Required rows `[t, camera]`; the first is at 0. |
| `cameras`, `actors` | Name to item. An actor's name must be in `cast`. |
| `guns` | `{ from, start, stop, per_second }`; `per_second` is above 0 and at most 20, and `start` is not after `stop`. A bullet leaves at `start` and every `1 / per_second` after it, up to and including `stop`; the actor must be there throughout. A bullet leaves along the actor's nose at 92.8 m/s and lives until it reaches sea level, 2 s have passed or the scene ends. None leaves at the scene's end, or from an actor at or below sea level. |
| `explosions` | `{ t, size, at }` with `[east, north, up]` and an optional `origin`, or `{ t, size, on }` for where that actor is, or was when it left, at `t`. `size` is 1 to 8, the game's eight explosions. |
| `sounds` | Rows `[t, name]`. A sound that loops plays on past the scene; another sound on its channel replaces it. |
| `captions` | Rows `[t, line]`, `[t, line, line]`, or `[t]` to clear. A caption ends with its scene. Printable ASCII only. |
| `brightness`, `colour` | 0 to 1, default 1. |
| `sun` | The sun's angle from straight up, -360 to 360, default 0; 90 is on the horizon, and rows from 170 to 190 pass through midnight. Measured from straight up either way, dusk starts at 45, lamps come on at 90 and it is fully dark at 135. |
| `gear` | Landing-gear angle, from 0 to below 360, default 0. |
| `spin` | Propeller angle, 0 or more; rows never fall, and rise by at most 36,000 degrees a second. Without it propellers turn at 1,687.5 degrees a second. |

`brightness`, `colour`, `sun`, `gear` and `spin` each take a number or rows `[t, value]`.
Rows are in time order: each row's time is later than the one before, in `cuts`, `captions`, paths, angles and values alike.
`sounds` alone may repeat a time, once for each channel; `guns` and `explosions` may be in any order.
Event times (`cuts`, `sounds`, `explosions`, `captions`, `enter`, guns' `start`) lie in 0 to below `length`; `leave`, `stop` and the times of value and path rows may equal it.

## Cameras and actors

Position, exactly one of:

- `at = [e, n, u]`: stands still.
- `path = [[t, e, n, u], ...]`: at least one row, times increasing.
- `on = "actor"`: fixed to the actor and turned by all its angles.
- `follow = "actor"`: fixed to the actor and turned by its heading only.

`right`, `ahead` and `up` are offsets in metres for `on` and `follow` only; a negative `right` is left.
An actor cannot hang on itself, directly or round a loop.

Angles are `heading`, `pitch` and `bank`, each a number or rows `[t, degrees]`:

- With `on` they are relative to the actor, and default to 0.
- With `follow` they are absolute; a missing `heading` is the actor's.
- `heading = "path"` with `on`, `follow` or `at` is an error.
- With `path`, a missing `heading` or `heading = "path"` is the direction of travel.
  Standing still, it is the direction of the nearest movement in time, or 0 if there is none.
- With `at`, a missing `heading` is 0.
- A missing `pitch` or `bank` is 0.

Angle rows are taken as written, so 350 to 370 turns 20 degrees and 350 to 10 turns back 340.

`on`, `follow`, `watch` and a gun's `from` name actors of the same scene.

Cameras add `watch = "actor"`, which aims at the actor's origin and so excludes `heading` and `pitch` (`bank` keeps its meaning above); `zoom`, a number or rows, from 0.05 to 7.99, default 1; and `inside = true`, which needs `on`, looks out of that actor, takes no offsets, angles or `watch`, and needs that actor in the scene for every shot the camera has.

Actors add `enter` and `leave`, by default the start and end of the scene; `enter` is before `leave`.
Before it enters, an actor's position is where its script puts it at that time.
After it leaves, its position stays where it was, so a camera watching or fixed to it holds.
A shot whose camera watches, follows or rides an actor that is not there for the whole shot is a warning.

Curves between rows are monotone cubic (Fritsch–Carlson), so they never overshoot a row; before the first row and after the last they hold.
The same curve serves paths, angles, zoom and the scene values.

## Limits

- A film lasts at most an hour, and the player must be able to hold it: a long film with much in it is refused.
- Every number is finite, and every position, computed ones such as a rider's included, is within 32,767 m of the middle of the island on each axis.
- A film holds 62 things at once beside its cameras: actors, bullets and explosions.
  It holds fewer when an actor with a camera inside enters late.
- It holds 6 actors with a camera inside at once, or fewer when shots go from one to another.

## Commands

| Command | What it does |
| --- | --- |
| `stuntreel script check film.toml` | Reports every problem found, and writes nothing |
| `stuntreel script build film.toml -o film.flm` | Checks, then writes the film |
| `stuntreel script export film.flm -o film.toml` | Writes a script from a film |
| `stuntreel script list models`, `list sounds` | Prints ids, names and, for models, width, height and length |

What is wrong with a script goes to stderr, one line each, as `error: scene attack, camera wide, watch: no actor called "cammel"`.
Any error gives exit status 1 and leaves the output file as it was; warnings alone give 0.
A TOML or field error is reported alone, with its line.
A model or sound id in neither list is a warning, because community films bring their own.
What only building can tell, such as a rider's position past the limit or too many things at once, is reported once the rest passes.
All four commands take `--open-models DIR` for an open-model folder other than `data/open`.

Building needs no game files.
Preview the film with the stills and video options `stuntreel` has, such as `stuntreel film.flm --open-models --look modern --at-ticks 100,200 --out-dir stills`, or open it in the web player.
A tick is 1/50 s.

## Exporting

A film stores positions, so `script export` works out what was meant.
The script builds into a film that looks like the original, not the same bytes.
What the script cannot hold is printed, counted, as `warning: dropped 12 smoke columns`.
A film that cannot be read, has no slices or runs over an hour is refused, and nothing is written.
A script that does not build as it stands is still written, with a warning.

- **Scenes and shots.**
  A shot starts where the view changes or the camera jumps more than 5 m in an instant, and a scene where something in the picture also jumps more than 0.5 m.
- **One thing or two.**
  An actor is one slot drawing one shape until it moves more than 0.5 m in an instant or in a `create`.
  A `create` that leaves it where it was is the same actor: some films issue one in every slice for a running explosion.
  An explosion whose animate word falls starts over, so it is another one.
- **Paths and angles** are cut down to few rows.
  An actor may be off by 0.012 of its distance to the camera, divided by the zoom, kept within 0.12 to 20 m; a camera by the same rule on the nearest actor within 30 m, kept within 0.06 to 2 m.
  A heading within 4 degrees of the direction of travel is left out.
- **Relations.**
  A moving actor or camera that keeps one offset from a moving actor, within a median 60 m, becomes `on` it, or `follow` when only the heading holds.
  Of two actors, the shorter-lived hangs on the longer-lived one.
  A camera that stays within 1.6 degrees of one actor becomes `watch`, unless it rides `on` an actor or pitches past 80 degrees.
  A view from an actor becomes a camera `inside` it.
- **Effects.**
  Bullets first seen within 6 m of one actor, less than 0.8 s apart, are one gun.
  A build keeps each explosion for 32 ticks, so where a film makes more than it could then hold, the later ones are dropped.
- **Names.**
  Models take their names from the model list, a second of one kind as `_2`; scenes are `scene1` on and cameras `cam1` on.
  Places are at least 1,000 m apart and named by compass sector.
  A time two or more events share becomes a mark.
  A comment over each scene says which part of the film it was.

A script exported from a game or community film is that film's content, so none is committed or hosted.
