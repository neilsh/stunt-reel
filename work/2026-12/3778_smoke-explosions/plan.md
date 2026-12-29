# Smoke and explosions in the modern look: plan

Base `7733dc4`.
Covers [#3778](https://github.com/neilsh/stunt-reel/issues/3778), [#3784](https://github.com/neilsh/stunt-reel/issues/3784), [#3842](https://github.com/neilsh/stunt-reel/issues/3842) and [#3843](https://github.com/neilsh/stunt-reel/issues/3843).
Mode 13h draws none of this code: every change is to the modern look's particles.

## What is wrong

The triage guessed one shared cause.
There is none.
Rendering the reported frames with `--explosions cels --smoke cels` puts the smoke and fire where the original has them, so the film data, the anchors and the sizes are right and the particle rules are not.
Switching the rules off one at a time gave these causes:

| # | Fault | Frames |
|---|---|---|
| 1 | A smoke column's foot is a small puff under a wide one, its spheres start at size 0, climb at an even speed and start at random phases, so the foot is thin and gaps open | `amcrisis-ac2` 3741, `collage4-josh` 3158, `collage5-col5-1` 266, `collage5-col5-6` 1167, `szilla-szpromo` 254 |
| 2 | Things that are not obstacles count as solids: a flat ground tile 512 m wide (shape `0x0795`, height 0), a box or moving actor that holds the anchor, 605 small boxes round a 128 m explosion, an aircraft flying through a column | `twars2-f` 10639, `unknown-the` 10440 and 20967, `intruder-intrud3` 6700, `windstrm-twiste2` 12046, `pittjet-pittjet2` 8669, `britain-bob2` 12597 |
| 3 | An explosion's age is 0 on its first tick, so nothing draws, and reaches 1 before the slot goes; its fire also fades from age 0.5, where the game's cels stay fiery to the last | `szilla-szpromo` 1223, `boz-end3` 22001, `intruder-intrud2` 6590 |
| 4 | Every particle launches into the half-space above the anchor, also from an anchor in mid-air | `boz-end3` 3137 |
| 5 | Fire, soot and sparks are constant colours times the fade of a smoke grey, so they stay orange in a grey film and go nearly black at night, where the game's fire (entries 216 to 219) stays bright | `britain-bob1` 2102, `boz-end3` 3137 |
| 6 | The game paints an actor that comes after the explosion in its walk over the whole cel; our spheres stand in true depth and swallow it | `collage5-col5-7` 408 |
| 7 | A slot that changes shape and is placed 0.3 m lower in the same tick reads as a 15 m/s fall, so a false impact raises a cloud of grass-green dust | `twars2-j` 8097 (slot 20, tick 8085) |
| 8 | Dust discs right in front of the camera tint the whole fireball green | `amcrisis-ac` 12992 |

## What the trial showed

The trial is [`switches/DBG_OFF.diff`](switches/DBG_OFF.diff); it applies on `7733dc4` with `git apply`.
Each fix is on by default and `DBG_OFF=<name>[,<name>]` turns it off: `column`, `flat`, `holds`, `small`, `actors`, `age`, `down`, `front`, `shape`, `near`.
The colour change of fault 5 has no switch.
It is for reading and comparing, not for committing: it copies the old `blast_age`, logs to a file, and has names no lint would pass.

All 21 reported frames were rendered on lavapipe as original, `7733dc4` and trial.
Most come out right or nearer the original.
These still differ:

- `amcrisis-ac` 12992: the green tint goes, but the lower balls still end above the grass.
  The two explosions stand on the ground there, and the game's flat cel reaches below its anchor, over the ground; our fire stays above the ground on purpose.
- `twars2-f` 10639: the column is whole but goes behind the aircraft's fin, where the game paints it over the wing.
- `intruder-intrud3` 6700: the fire no longer floats, but the saucer hides its lower half, which the game paints over the saucer; only a strip shows.
- `intruder-intrud2` 6590: the missing fire draws, and floods more of the frame than the original's.
- `boz-end3` 22001: a fireball now draws, smaller and darker than the original's, because the game's cel rewinds to its bright middle as the word falls and ours goes on ageing.
- `szilla-szpromo` 1223: the fire of the first tick draws, but the smoke round it nearly hides it.
- `windstrm-twiste2` 12046: the fire is in place, but a round green dust cloud stays on the grass (slice 5, step 3).
- `intruder-intrud3` 7360: the orange centres #3784 reports there are the saucer's own lamps showing through smoke, and they show with the cels too; not an explosion colour.

`INTRO` 2718 to 2751 and `CTRY` 881 and 892 look as before or nearer the original, and INTRO's camera truck is drawn whole.
`BOMB` 3400, 3444, 3466 and 3477 and `CTRY` 871 were checked on an earlier cut of the trial, before the sparks and the fire's light took the film's fades; by day those two changes are the identity.

Tests on the trial: `stunt-core` `scene` 153 passed and 2 failed, `stunt-render` `particles` 21 passed, GPU `modern_` 220 passed and 1 failed.
The three failures assert what slices 2 and 3 change on purpose, and each slice says how to change them.
Frame time, `mise run parity` and the web player were not measured.

## Slices

Five PRs, one sub-issue each.
Slices 1 to 4 edit the same functions, so build them one at a time in this order; slice 5 can go at any time but not beside one of them.
Slice 3 also edits `mode13h.wgsl`, so do not build it beside #3844, #3776 or #3818.

Every slice:

- writes the failing test first;
- renders its frames before and after with the original on the left, and posts the pictures in the project thread, not on GitHub, where they show a film's own shapes ([`NOTICE.md`](../../../NOTICE.md));
- renders `INTRO` 2718, 2729, 2740, `CTRY` 871, 881 and `BOMB` 3400, 3466, 3477 too, and says what moved;
- rewrites the paragraphs of [`docs/modern-look-particles.md`](../../../docs/modern-look-particles.md) named below in place;
- shows that Mode 13h does not move: `cels_and_mode_13h_are_untouched_by_the_explosions` passes, with `cels_and_mode_13h_are_untouched_by_the_smoke` and `mode13h_is_untouched_by_the_dust`.

### Slice 1: smoke columns whole, and what counts as a solid

`model-tier:medium`, faults 1 and 2.

1. In `smoke_particles` (`crates/stunt-render/src/particles/mod.rs`), draw the phase as `(i + draw) / COLUMN_SPHERES`, one sphere to each fortieth of the climb, and swell over the first 0.02 of a life in place of 0.12.
2. In `Column::at`, let each stretch between two puffs take time in proportion to its length over its mean half side (the trial's `covered`), so spheres stand closer where the column is thin.
   Work the times out once in `Column::new`, not at every call.
3. In `blast_solids` and `BlastSite` (`crates/stunt-core/src/scene/blast/mod.rs`), leave out:
   - a box lying flat (its up axis `|y| > 0.99`) and under 0.05 m tall whose top is no higher than the anchor plus a quarter of the side: it is ground.
     The trial had no height limit, so a thin deck or awning overhead would have let smoke through; the limit is untried, so check that the frames of fault 2 still come right;
   - any box or actor that holds the anchor, moving or not, listed collision boxes included;
   - for an explosion only, a solid whose longest side is under a quarter of the cel's side.
     Give `BlastSite` a field for that share, 0 for smoke and for impact dust.
     So people beside an 8 m explosion, and houses in a 128 m one, no longer stop its fire.

   The trial filtered the list in `frame.rs`, for explosions and smoke only; inside `blast_solids` the first two rules also reach impact dust, which is untried, so render one impact of `BOMB` too.
   `the_bounds_leave_out_no_placement_that_gives_a_solid` compares with `every_record_solids`, which needs the same filter, and the test file's `BlastSite` literals need the new field.
4. Give a smoke column no actors as solids (`actors: &[]` in `FilmScene::smoke`): no actor, moving or still, stops smoke, so remove the parameters this leaves unused.
   A roof that is an actor lets smoke through; placements still stop it.

Tests: a column with a narrow foot has a sphere in each tenth of its height at every tick of its loop; one `blast_solids` test for each kind left out, and one that a wall 1 m from the anchor and a truck driving past 2 m away stay, and one that a thin flat panel above the anchor stays.
Run `nothing_rises_through_a_roof_over_the_column` unchanged: a roof is over 0.05 m tall.

Docs: Solids (both), the explosions' Seams left (its last point), Particles of Smoke columns, and its Seams left, which says that no local film places a column; the community films do.

Frames: those of faults 1 and 2.

### Slice 2: explosions that start on time, burn to the end and burst downward

`model-tier:medium`, faults 3 and 4.
Blocked by slice 1.

1. Hold `BlastDraw::age` to at least 0.03 where `FilmScene::blasts` sets it, so the first tick draws.
   A slot that stays at word 0 then keeps a small fireball, as the game keeps drawing its first cel.
   Leave `particles_ruled` as it is, so `nothing_is_drawn_before_or_after_the_explosion` still holds.
2. In `blast_age`, drop the rising step's rate: past the peak the age climbs at `(1 - top) / span`, reaching 1 a tick after the fall's last.
3. In `particles_ruled`, fade the fire over ages 0.7 to 1 in place of 0.5 to 0.95, and scale the fire's and the smoke's spread by the square root of `1 - (age - 0.7) / 0.3`, held to 0 to 1, so late spheres stay together as they shrink.
4. In `Frame`, let a launch's share along `up` go below 0 by the anchor's height over the ground divided by `REACH` times the side, held to 0 to 1: `rise` draws from `lo - below` to 1, `lo` being 0 for spheres and 0.2 for sparks.
   Take the height before the emitter is lifted.

Tests: `the_age_rises_on_after_the_word_falls_and_ends_by_the_last_tick` and `the_cached_age_never_falls_between_whole_ticks` end on CTRY's last tick at 0.974, not 1; only that last assertion of each changes, with the first test's name, and that the age never falls still passes.
Add: an anchor on the ground launches nothing downward, an anchor half a side up does, and the ground still stops it.

Docs: Age, Particles, and the first point of Solids; and the header of `particles/mod.rs`, which says particles fly only into the half-space above.

Frames: `szilla-szpromo` 1223, `boz-end3` 3137 and 22001, `intruder-intrud2` 6590, `pittjet-pittjet2` 8669.

This changes how a stock explosion ends: it stays a compact fireball for its last third, where today it breaks into separate balls and smoke.
The original's cels do the same (counted in this trial from the twelve cels `0x1F01` to `0x1F0C`: 39 to 70 % of each cel's drawn pixels are entries 216 to 219).

### Slice 3: fire takes the film's colour (#3784)

`model-tier:medium`, fault 5.
Blocked by slice 2.

1. In `particle_colour` (`mode13h.wgsl`), pass the fire's colour through `film_light` and the soot through `film_tone`.
   The trial multiplied the soot by `modern.film.x`, which leaves it a brown tint in a grey film.
2. Pass the colours of `spark_colour`, `spark_over_colour` and `spark_hot_colour` through `film_light`, and stop scaling a spark's alpha by the fade.
3. Desaturate the light the fire casts by the film's saturation, in `particle_lights`, so fire does not light a grey film orange.
   The trial did it in the shader's `sprite_light`, which would desaturate the cels' lights twice, since they come from the faded palette.
4. Remove `smoke_fade`, `day_luma` and `look.z`'s fade if nothing else reads them; say so in the struct's comment.
   `smoke_grey_fades_with_the_scene_in_the_island_palette` reads both: keep what it asserts of the index and drop its fade part.

This reverses one part of [#3497](https://github.com/neilsh/stunt-reel/issues/3497): fire no longer darkens with night, only with the film's brightness.
That rule was judged against our own render; the original keeps entries 216 to 219 out of the night darkening (`split` in [`palette/mod.rs`](../../../crates/stunt-core/src/contracts/palette/mod.rs)), as `boz-end3` 3137 shows, and dims them only with brightness.
At `CHASEP1` 6711, #3497's own frame, the film's palette puts them at a fifth of day (52 of 252), and the trial's fire is brighter than main's; compare it with the original before merging, which the trial did not do.
Soot and smoke still darken with night.

Tests: `a_night_fade_darkens_the_fire_in_the_island_palette` becomes two: night alone leaves the fire as by day, and half brightness halves it, both within a small tolerance.
Use an age before 0.25, when no smoke is born, since smoke still darkens at night.
Add that no saturation gives grey fire, grey sparks and a grey light on a wall.
`a_faded_out_film_leaves_a_late_explosion_s_soot_black` stays.

Docs: the fade sentences of Particles.

Frames: `britain-bob1` 2102, `boz-end3` 3137, `CHASEP1` 6711.

### Slice 4: an actor painted after the explosion stands in front of it (#3842)

`model-tier:medium`, fault 6.
Blocked by slice 1; build it after slice 3.

1. Give `BlastDraw` a `front`: the extent boxes of the actors after the explosion's in `SceneFrame::paint_order`, not shadow-only, within one side of the anchor, and no half side over twice the cel's.
2. In `ParticleGpu::prepare`, move each of an explosion's own spheres that would cover one of those boxes behind it, along the eye's ray, and scale it by the same factor, so its picture on screen does not change.
   A smoke column's spheres, dust, chunks and sparks do not move, so they can still cross the actor.
   The trial does this in the closure over `frame.blasts`; make it a function with its own test.
3. Work the fire's light out from the spheres before the move, so the light does not jump.
   The trial did not do this.

Tests: a sphere over a front actor ends wholly behind it with the same angle across; one beside it, one already behind it, and one round the eye do not move; an actor painted before the explosion is not in `front`.

Risk: a sphere moved back can go under ground or behind a wall that stands close behind the actor, and is then hidden.
It did not happen at `collage5-col5-7` 408; look for it in the other frames.
A prop painted after the explosion is not covered.

Docs: Draw order and light, and line 44 of [`site/guides/drawing.md`](../../../site/guides/drawing.md), which says particle explosions are hidden by what stands nearer.
[ADR 0085](../../../docs/adr/0085-the-modern-look-paints-actors-in-the-games-order.md) holds the order; add no new rule there.

### Slice 5: no dust from a shape change, and none in the lens (#3843)

`model-tier:medium`, faults 7 and 8.

1. In `ImpactMotions::new` (`crates/stunt-core/src/scene/impact.rs`), a slot must draw the same shape the tick before, or its motion is no impact.
   An aircraft that swaps to its wreck in the tick it lands would lose its dust: list the impacts this drops over the local films and the community films with a capture, render a few, and if any is a real crash, ignore a shape swap only when the slot also fell under 0.5 m that tick.
2. In `ParticleGpu::prepare`, multiply a dust disc's opacity by `smoothstep(2, 6, distance / radius)`.
   Only dust discs, those with a colour of their own: a smoke column near the camera keeps its strength.
3. Not tried: at `windstrm-twiste2` 12046 an explosion 2.3 m up with an 8 m cel raises a round green cloud on the grass, which the original does not show.
   Raise no dust when the anchor is over a quarter of the side above the ground, in place of the whole side, in `Burst::of_blast`; check that INTRO, CTRY and BOMB keep theirs, and leave this step out if they do not.
   `only_an_explosion_near_the_ground_raises_dust_and_only_while_it_burns` puts its low explosion 3 m up with an 8 m cel; lower each `blast(3.0, …)` there to 1 m, the ones in the age loop too, and give the high one's message the new limit.

Tests: a slot that falls 0.3 m in the tick its shape changes is no impact, and is one with its shape kept; a disc at two radii is clear and at six is at full strength; a smoke disc at two radii is not faded.

Docs: Impacts and Look of Dust and debris.

Frames: `twars2-j` 8097, `amcrisis-ac` 12992, `windstrm-twiste2` 12046.

## Left out

- The band of sea missing at `boz-end3` 22001 is also missing with `--explosions cels --smoke cels`; it gets its own issue.
- The saucer's lamps glowing through smoke at `intruder-intrud3` 7360, also with the cels; its own issue.
- Ink outlines drawn over smoke, seen at `szilla-szpromo` 1223 and `unknown-the` 20967: [#3783](https://github.com/neilsh/stunt-reel/issues/3783).
- Fire and smoke the game paints over an actor that stands nearer (`intruder-intrud3` 6700, `twars2-f` 10639): the reverse of slice 4; its own issue.
- Fire below the ground line (`amcrisis-ac` 12992): keeping fire out of the ground is the modern look's rule, not a fault.
- Fire hidden in the smoke round it on its first tick (`szilla-szpromo` 1223) and fire wider than the cel close to the camera (`intruder-intrud2` 6590): differences of 3D spheres from a flat cel.
- Rewinding our explosion with the falling word (`boz-end3` 22001): the age was made one-way on purpose, so a fireball never re-ignites.
