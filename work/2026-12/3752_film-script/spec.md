# Films as text: design

Issue: [#3752](https://github.com/neilsh/stunt-reel/issues/3752).
Neil decided on 2026-12-27 to go ahead with a TOML script format.
The issue body holds the design he saw; this page completes it with the rules a builder needs, and says where a trial changed it.

## What it is for

Neil describes a film, Claude writes it as a TOML script, and `stuntreel` turns the script into a playable `.FLM`.
The same tool turns an existing film into a script, so Claude can change it.

- A film made from a description plays in our player, native and web, on open models, with no retail game file.
- A change such as "move the crash later" is one small edit.
- A mistake gives a message that names the scene and the item.

Left out: a graphical editor or timeline; byte-for-byte round trips of exported films; the original DOS player, which needs an `.ALL` for the new film; sound without the user's own copy of the game; sets of scenery shared between scenes.

## Approaches

| Approach | Gives | Costs |
| --- | --- | --- |
| **A. A Rust crate, `stunt-script` (chosen)** | One program for players and authors; reuses `FlmDocument`; can run in the web player later | The throwaway Python trial is rewritten |
| B. Port the trial into `python/stunt_reel` | Working code soonest | A second `.FLM` encoder, and Python to install for authors |
| C. Python export, Rust build | Less to rewrite | The coordinate and angle rules live twice |

TOML was picked over JSON (no comments, and `serde_json` keeps the last of two items with one name) and KDL (no `serde` support in the official crate).

## What the trial of 2026-12-28 showed

The throwaway builder and `stuntreel` at `870d11e` were run together on a fresh cloud container.

- The example below built to 21,724 bytes and drew its chase, bullets, truck and explosion with `--open-models` on the free player kit's island.
- **The three films that ran out of slots did so for one reason.**
  The trial builder would not reuse a slot at the tick its last user left, so a cut that swapped every prop needed both sets at once.
  With that one comparison changed, `PREV.FLM`, `BOZTRLR.FLM` and `PART1.FLM` all build.
  In a sample of 105 corpus films, as the trial exported them (without smoke and other animated props), no scene needs more than 56 slots at one tick, explosions and bullets included.
- **Reusing a slot in one slice would make the new object fly in from the old one's place**, because `interpolate_trajectory` blends whatever holds the same slot in two slices.
  Hence the two-slice boundary under [Slices](#slices).
- The trial wrote `max_obj` 63, which hides slot 63 from the scene walk (`flm.md` § 3.3); the real builder writes 64.
- The trial's propeller counter passed 65,535 after 2,730 ticks (55 s) and would run backwards for one key.
- **Models are smaller than life.**
  The Sopwith Camel is 2.8 m wide here, so the issue's first example, with its camera 60 m off, showed a speck.
  The example is reframed and `list models` prints sizes.

## The script, version 1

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

This is the committed example, `tests/fixtures/film_script_barn_run.toml`.

### Top level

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

### Units

- Metres as `[east, north, up]`; `up` is height above sea level, not above the ground.
- Degrees: heading 0 is north and 90 east; a positive pitch is nose up; a positive bank is right wing down.
- Seconds from the start of the scene.
  Event times are rounded to the film's 50 Hz tick first and checked after, so two cuts 0.003 s apart are at one time.
  Curves use the times as written.
  A time may be a mark's name instead of a number.

### A scene

| Field | Rule |
| --- | --- |
| `length` | Required, at least one tick (0.02). |
| `origin` | The place its positions are measured from; without one, the middle of the island. A camera, actor or explosion with `at` or `path` may name its own `origin`. |
| `marks` | Name to seconds, from 0 to `length`. |
| `cuts` | Required rows `[t, camera]`; the first is at 0. |
| `cameras`, `actors` | Name to item. An actor's name must be in `cast`. |
| `guns` | `{ from, start, stop, per_second }`; `per_second` is above 0 and at most 20, and `start` is not after `stop`. A bullet leaves at `start` and every `1 / per_second` after it, up to and including `stop`; the actor must be there throughout. |
| `explosions` | `{ t, size, at }` with `[east, north, up]` and an optional `origin`, or `{ t, size, on }` for where that actor is, or was when it left, at `t`. `size` is 1 to 8, the game's eight explosions. |
| `sounds` | Rows `[t, name]`. A sound that loops plays on past the scene; another sound on its channel replaces it. |
| `captions` | Rows `[t, line]`, `[t, line, line]`, or `[t]` to clear. A caption ends with its scene. Printable ASCII only, since the game's font draws nothing else. |
| `brightness`, `colour` | 0 to 1, default 1. |
| `sun` | The sun's angle from straight up, -360 to 360, default 0; 90 is on the horizon, and rows from 170 to 190 pass through midnight. Dusk starts at 45, lamps come on at 90 and it is fully dark at 135. |
| `gear` | Landing-gear angle, from 0 to below 360, default 0. |
| `spin` | Propeller angle, 0 or more; rows never fall, and rise by at most 36,000 degrees a second. Without it propellers turn at 1,687.5 degrees a second. |

`brightness`, `colour`, `sun`, `gear` and `spin` each take a number or rows `[t, value]`.
Rows are in time order: each row's time is later than the one before, in `cuts`, `captions`, paths, angles and values alike.
`sounds` alone may repeat a time, once for each channel; `guns` and `explosions` may be in any order.
Event times (`cuts`, `sounds`, `explosions`, `captions`, `enter`, guns' `start`) lie in 0 to below `length`; `leave`, `stop` and the times of value and path rows may equal it.

### Cameras and actors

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

Cameras add `watch = "actor"`, which aims at the actor's origin and so excludes `heading` and `pitch`; `zoom`, a number or rows, from 0.05 to 7.99, default 1; and `inside = true`, which looks out of the actor named by `on`, takes no offsets, angles or `watch`, and needs that actor in the scene for every shot the camera has.

Actors add `enter` and `leave`, by default the start and end of the scene; `enter` is before `leave`.
Before it enters, an actor's position is where its script puts it at that time.
After it leaves, its position stays where it was, so a camera watching or fixed to it holds.
A shot whose camera watches, follows or rides an actor that is not there for the whole shot is a warning.

Curves between rows are monotone cubic (Fritsch–Carlson), so they never overshoot a row; before the first row and after the last they hold.
The same curve serves paths, angles, zoom and the scene values.

## The tool

| Command | What it does |
| --- | --- |
| `stuntreel script check film.toml` | Reports every problem found, and writes nothing |
| `stuntreel script build film.toml -o film.flm` | Checks, then writes the film |
| `stuntreel script export film.flm -o film.toml` | Writes a script from a film |
| `stuntreel script list models`, `list sounds` | Prints ids, names and, for models, sizes |

Errors and warnings go to stderr, one per line, as `error: scene attack, camera wide, watch: no actor called "cammel"`.
Any error gives exit status 1 and leaves the output file as it was; warnings alone give 0.
A TOML or field error is reported alone, with its line, since nothing after it can be trusted.
A model or sound id in neither list is a warning, because community films bring their own.
Previews use the stills and video options `stuntreel` has.

## The crate

`crates/stunt-script` takes text and returns a film.
It reads no file, clock or environment, under the same `clippy.toml` bans as `stunt-scene`, and builds for `wasm32`.
The names a writer can use come in as an argument, so the command supplies them from `data/open/` and `research/formats/audio/sounds.csv`.
It depends on `stunt-core`, `serde`, `toml`, `thiserror` and `glam`, and in the last step `schemars`.

## Building

### Coordinates

East, north and up `(e, n, u)` become DOS `(x, y, z) = (-e, -u, -n)` in 16.16 fixed point; past ±32,767 m is an error.
Heading, pitch and bank `(h, p, b)` become the file's words `[rz, rx, ry] = [b, p, 180 - h]`, each `round(degrees × 65536 / 360)` modulo 65536.
Both `create` and `interp` carry them in that order: `FlmPlayer` reads both so and draws the reference films right.
`flm.md` §§ 3.3 and 3.4 and `flm_slice.ksy` give `interp` as `rx, ry, rz`; the building step settles and corrects them.
The limit on positions holds for computed ones too, such as a rider's.

### Slices

A scene's times become ticks.
A **boundary** is a tick where something starts or stops: the scene's ends, cuts, every enter and leave (bullets and explosions included), sounds, captions, a wrap of the propeller's word, and each tick where the sun's word reaches, leaves or passes a multiple of 65,536 (see Variables).

- At a boundary the builder writes two slices.
  The closing one carries the ticks since the last slice and the state just before; the opening one lasts 0 ticks and holds the destroys, creates, `view_obj`, sounds, captions and the state just after.
  The film's first boundary has only the opening slice, which also sets `max_obj` to 64, and its last only the closing one.
- Between boundaries it writes a slice every 5 ticks from the scene's start, and at each row of `brightness`, `colour`, `sun`, `gear`, `spin` and `zoom`.
- The opening slice sets a finished explosion's animate word to 0 before it destroys the slot, because `create` does not clear it and the next object there would inherit it.
- At a scene's start a caption left from the scene before is cleared before any new one is set.
- Every slice writes variables 10, 12, 13, 14, 15 and the view slot's zoom.

An actor with `at` and constant angles is created with its pose and takes no `interp`; every other actor is created with flags `0x1F`, a still one with `0x07`, and a camera with `0x19`.
Every actor casts a shadow.

### Slots

- Cameras use slots 0 and 1, each shot the one the shot before did not view through, across scenes too.
- Actors that some camera looks out of are placed first, each in the lowest slot of 2 to 7 free for its whole life, passing over any slot already given that the shot just before or just after one of its own views through, across scenes too.
- Everything else follows in the highest slot of 63 down to 2 free for its whole life.
- Within each of those two groups the order is by start tick, then longest life; ties go to actors by name, then bullets, then explosions, those two in the script's order.
- So every cut changes `view_obj`, which is what marks a cut, except between two shots in a row from inside one actor: there the view does not change.
- A slot freed at a tick can be taken at that tick.
- With none free the error names the scene and the time: `scene attack, 3.5 s: too many things at once (a film holds 62 beside its cameras, or fewer when an actor with a camera inside enters late)`, or for the 2 to 7 range `too many actors with a camera inside at once (a film holds 6, or fewer when shots go from one to another)`.

### Variables

| Field | Variable | Value |
| --- | --- | --- |
| `zoom` | the camera's slot | 8192 × zoom |
| `spin` | 10 | 256 to the turn, so degrees × 256 / 360; before it would pass 65,280 a boundary subtracts whole turns. By default 24 a tick from the scene's start |
| `gear` | 12 | degrees × 65536 / 360, modulo 65536 |
| `sun` | 13 | degrees × 65536 / 360, modulo 65536, with one exception below |
| `brightness`, `colour` | 14, 15 | 32768 × value |

The player blends the sun's word as unsigned, so a slice that borders a multiple of 65,536 writes the end of the side it is on.
Take `W = round(degrees × 65536 / 360)`, before the modulo, at each tick of the scene.
A multiple of 65,536 is written as 65,535 when `W` at the neighbouring tick is below it, and as 0 otherwise; the closing slice's neighbour is the tick before, the opening slice's the tick after.
Where `W` passes a multiple between two ticks, the boundary is the later tick: its closing slice writes the old side's end and its opening slice the true value.

### Effects

- A bullet is shape `0x101`, leaving the actor's origin along its nose at 92.8 m/s, and lives until it reaches sea level, 100 ticks have passed or the scene ends.
  It is created with flags `0x1F` and the actor's angles at that tick, which it keeps.
  None leaves an actor at or below sea level, or at the scene's end.
- An explosion of size `n` is shape `0x104 + n`, created with flags `0x23` and rotation words `[0, 0, 0]`, whose animate word rises 2,048 a tick (at most 65,535) for 32 ticks.
- A sound's flag byte is the gain's index × 4, plus `0x10` for channel 1 and `0x80` for a loop.

2,048 a tick is the commonest rate in the corpus.
Bullet speeds in films vary; 92.8 is the median in `INTRO.FLM`.
The 100 ticks are our choice: at 20 a second they keep one gun to about 40 slots.

## Exporting

A film stores positions, so the exporter works out what was meant.
It reads the `FlmDocument` into the state after each slice, keeping each `create`, then:

1. **Shots and scenes.**
   A shot starts where `view_obj` changes, or where the view slot moves over 5 m in a slice of 0 ticks.
   A scene starts at a shot start where, in that 0-tick slice, a drawn object other than a bullet keeps its slot and shape and moves over 0.5 m.
   Where the view slot holds no live object, as in 28 films, the camera holds its last pose, or the player's own fallback (`FlmPlayer::evaluate_slice`) when it has had none.
   The player uses its fallback on every such slice; the export differs on purpose, because a script cannot say "no camera".
2. **Lives.**
   An actor is one slot drawing one shape without a break.
   A `create` on the slot, or a move of over 0.5 m in a 0-tick slice, ends one life and starts another.
   In 258 of 406 films something jumps so inside a shot.
   Shapes `0x101` and `0x105` to `0x10C` are bullets and explosions, not actors.
3. **Tolerance.**
   At each tick an actor's path may be off by `0.012 × distance to the camera / zoom` metres, kept within 0.12 to 20; a camera's by the same rule on its nearest actor within 30 m, kept within 0.06 to 2.
4. **Paths.**
   Rows start as the two ends; the sample furthest outside its tolerance is added until none is.
   One row becomes `at`.
5. **Relations, longest-lived actors first.**
   An item within a median 60 m of a moving actor whose life covers its own is `on` it when its offset in the actor's full frame stays within tolerance (at least 0.15 m) of the median and its relative angles within 3 degrees; else `follow` when the same holds of the offset in the heading-only frame.
   A camera's angles must hold within 1.5 degrees for `on`.
6. **Aim.**
   A camera whose aim stays within 1.6 degrees of one actor becomes `watch`, unless it pitches past 80 degrees.
7. **Angles.**
   A heading within 4 degrees of the direction of travel is left out.
   Others are fitted like paths, to 2 degrees for actors and `0.7 / sqrt(max(1, zoom))` for cameras.
8. **Guns.**
   Bullets first seen within 6 m of one actor and less than 40 ticks apart are one `guns` entry.
9. **Values.**
   Variables 13, 14 and 15 are fitted to 0.02 of their range, and zoom to 3%; 10 to 18 degrees, 12 to 7.2 degrees.
   Variable 10 is unwrapped by whole turns so that it never falls, and `spin` is left out when it matches the default.
   Variable 13 is unwrapped within a scene by taking the nearest turn at each slice of 0 ticks, then the scene is shifted by the whole turns that keep it within -360 to 360 and put its first value nearest 0; when none keep it there, it is clamped and counted as dropped.
10. **Names.**
    Cast names come from the model list; two slots drawing one model get `_2`, `_3`.
    Scenes are `scene1` on and cameras `cam1` on.
    Positions are grouped into places at least 1,000 m apart, named by compass sector (`north_east`, or `middle` within 2,500 m).
    A time two or more events share becomes a mark.
    Each scene gets a comment with its place in the original, its length, shots, models and effects.

What a script cannot hold is dropped and counted on stderr: smoke and other animated props, an actor's missing shadow (the actor stays, and casts one), variable 11, bullets with no gun, values clamped to the format's ranges, caption characters outside ASCII, and `before` records.
A film with no slices, or one `FlmDocument` cannot read, is refused with the reason.

The trial exporter did this for the 10 vault films and 60 community films, and each vault film's median on-screen position error was 0.2 to 2.5 pixels of 320, over the actors it matched.
Its reading of a `create`'s fixed angles is wrong (it takes the third word as pitch, where the player takes heading), so do not copy it.

## Rights and repo rules

- A decision record comes first, because [`docs/SPEC.md`](../../../docs/SPEC.md) § 2.1 covers playing films and excludes the game's authoring screens.
- Tests use scripts and films we write.
  A script exported from a game or community film is that film's content: none is committed or hosted.
- Round trips of real films run only where the corpus is.
- The build reads our open-model data only, never game vertices or faces.

## Order of work

1. Decision record and format reference page.
2. Script types, loading, checks, and `script check` and `script list`.
3. Compiler and `script build`, with the example film.
4. `script export`.
5. A JSON Schema made from the types, and the how-to guide.

## Risks

- A path through few rows can swing where the writer did not expect; stills are the check.
- Loose requests such as "make the chase tenser" have not been tried, only precise edits.
- The exporter's thresholds were tuned on the vault films.

## Calls made here, easy to change

- Export comes after build, as the issue orders it.
- A caption ends with its scene, so moving a scene cannot leave a caption behind.
- Compass words (`heading = "north"`), which the trial read, are left out: one way to write an angle.
- Bullets fly at one speed.
