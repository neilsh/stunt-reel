# The modern look: particles

How the modern look draws explosions, `SMOKE.BIN`'s smoke columns and the dust of ground impacts; [The modern look](modern-look.md) covers its geometry, light and fog, [The modern look: sky, time of day and lamps](modern-look-sky.md) its sky, dawn, dusk and lamps, and [Render the modern look](howto/render-the-modern-look.md) its commands and flags.

## Explosions

`--explosions` picks how an explosion draws; with every choice but `cels` it is lit 3D spheres of fire and smoke and spark streaks in true depth, in place of its cels ([#1741](https://github.com/neilsh/stunt-reel/issues/1741)).

| `--explosions` | Spheres |
|---|---|
| `textured-facets` (default) | 80 faces, each lit by its face's normal, the noise texture taken at the smooth sphere's normal so it varies across each facet |
| `spheres` | 320 faces, smooth |
| `faceted` | 80 faces, each lit and textured by its face's normal, one tone a facet |
| `cels` | none: the film's cels, as the modern look drew them before |

An explosion is an `OP_ANIMATE` whose bank word is the slot's animate word (selector `0x16`) and whose table holds more than one frame, as the stock explosion shapes' are ([`sod-animate.md` § 2](../research/playone-exe/sod-animate.md#2-frame-selection)); `SMOKE.BIN`'s smoke column (selector `0x10`) is not one: it is a [smoke column](#smoke-columns).
It is found whether or not the archive holds the cel the word picks, so the particles never blink where a demo archive lacks a cel (`stunt_core::scene::BlastDraw`, `scene/blast/mod.rs`).

**Age.**
The fire follows an age from 0 to 1: the word over 65536 while it rises; once it falls, the age rises on from the peak's at the rate that reaches 1 a tick after the fall's last, so a fireball never re-ignites as the word falls and is nearly burnt out when the slot goes (`blast_age`).
A scene's explosion is drawn at an age of at least 0.03 (`BLAST_FIRST_AGE`), so it shows on its first tick, when the word is 0; a slot that stays at word 0 keeps a small fireball, as the game keeps drawing its first cel.
A slot whose shape turns into the explosion starts new.
Each slot's age at every whole tick is worked out once a scene from the timeline sampled once a tick (`BlastWords`), and a fractional tick takes the line between its whole ticks', so a frame samples nothing more.

**Particles.**
An explosion is 60 fire spheres bursting from the anchor under drag (a closed form in the age), rising, swelling, cooling white to soot and shrinking with the square root of their fade; 30 smoke spheres born from age 0.25 to 0.6, rising, spreading and shrinking away from 0.7; and 24 spark streaks on ballistic arcs, gone by an age of 0.25 to 0.5 (`particles/mod.rs`).
The fire fades over ages 0.7 to 1, and from 0.7 the fire's and smoke's spread narrows by the square root of what is left, so an explosion stays one compact fireball to the end, as the game's twelve cels, `0x1F01` to `0x1F0C`, still hold fire colours in the last one.
Fire emits along a heat ramp, limb-darkened and mottled by seeded 3D value noise, its white core past bloom's bright pass; soot and smoke, a palette grey, take the sun and sky fill; all of it fogs, grades and vignettes like the rest (`particle_colour` in `mode13h.wgsl`).
Smoke and dust draw in their palette entry's colour that frame, so they follow the film's palette fades.
Fire and sparks take the film's brightness and saturation but not its night darkening (`film_light` in `mode13h.wgsl`), as the game keeps the fire entries, 216 to 219 ([the cels' colours](../research/playone-exe/sod-animate.md)), out of it ([`palette/mod.rs`](../crates/stunt-core/src/contracts/palette/mod.rs)); soot darkens with night too (`film_tone`), and the light the fire casts loses its colour with the film's saturation.
Each particle's draws hash its slot, its sprite and its index, so a tick draws the same alone or in a span.

**Solids.**
No sphere or spark ends inside a solid listed below or under the ground the grid samples, before any sphere moves behind an actor:

- The emitter stands at least 0.08 of the cel's side above the ground plane under the anchor, and from an anchor on that plane every particle launches into the half-space above it.
  From an anchor in the air a launch may also point down: the least share along the normal it can draw drops by the anchor's height over the ground divided by the explosion's reach, at most 1.
- The ground is the terrain's plane at each cell of a 9 by 9 grid 1.5 sides either way of the anchor; a sphere is held its radius above the planes of every cell its footprint covers.
- The solids are, within 1.5 sides of the anchor, each placement's collision boxes and cubes, a box or cube leading to a nested list that holds a plane standing for what it bounds; a placement whose lists give no box, a view-facing prop and each actor stand as their shape's extent box (an actor's through its matrix).
  A stand-in placement, a shadow-only actor and a shape with no extent stand for nothing.
- Some of those are not obstacles and are left out: a box that holds the anchor, moving or not, and a level box under 0.05 m tall whose top is no higher than a quarter of the side over the anchor, which is ground (shape `0x0795` is such a tile, 512 m wide).
  An explosion also passes through a box whose longest side is under a quarter of the cel's side (`BLAST_SMALL_SHARE`), so people beside an 8 m explosion and houses in a 128 m one do not stop its fire.
  The 0.05 m and the two quarter sides are chosen by hand.
- What blows up is left out, so the fire engulfs it: the slot's own shape, any actor within 0.5 m of the anchor, and an actor at rest (moved no more than a millimetre over the tick before) whose box, grown by a quarter of the side, holds the anchor.
  A moving actor farther than 0.5 m that does not hold the anchor is kept (if big enough, above), so a vehicle driving past an explosion pushes the fire aside.
- A sphere moves along its path from the emitter in four chords and stops where one first comes nearer a solid than its radius, so it cannot tunnel through a thin wall; a chord that starts nearer than that, as beside CTRY's pillar, stops only once it comes nearer still, so fire is thrown away from a wall instead of piling up at the emitter.
  It is then pushed out of each solid along its nearest face and held above the ground, three rounds, and last shrunk to its clearance from the nearest solid and the ground, or dropped when that is under a hundredth of the side.
- A spark whose arc, in 16 chords, meets a solid or goes under the ground is not drawn.

In INTRO at tick 2730 the camera truck driving past the explosion (slot 12, about 2 m off and moving 2.9 m/s) stays solid, so the fireball sits above its roof where the original draws the cels over it; what blows up there is slot 10's earlier shape, which the explosion replaces.
_Source: [The INTRO check](../work/2026-12/1741_modern-particles-production/journal.md#2026-12-04-particle-explosions-in-production)._

**Draw order and light.**
The spheres are opaque and drawn after the world's base and decal slices and before what the scenery walk places, so a prop, actor or unplaced sprite behind a sphere is hidden and a nearer one draws over it.
The game paints an actor that comes after the explosion in its walk over the cel ([the actors' paint order](../research/playone-exe/scene-walk-actors.md); [ADR 0085](adr/0085-the-modern-look-paints-actors-in-the-games-order.md)).
So under the film's own camera, whose paint order this is, each of an explosion's own spheres that would cover such an actor's box moves back behind it along the eye's ray, scaled by as much, so its outline on screen does not change (`behind` in `particles/mod.rs`); its fog and its overlap with other spheres can.
That takes the actors within one side of the anchor, with no half side of twice the side or more, shadows left out (`painted_solids`, `beside`); sparks, dust and chunks do not move, so they can still cross the actor, a smoke column's spheres do not move back either, and a prop painted after the explosion is not covered.
A sphere moved back can end under the ground, or behind a wall, a prop or an actor painted earlier that stands between its old and new places, and is then hidden there.
The sparks are drawn right after the spheres, depth-tested but writing no depth, so a sprite the scenery walk places covers them wherever it stands, and a nearer prop, actor or unplaced sprite covers them; `--sparks-over-sprites` draws them last instead, so a spark shows over a nearer sprite.
The fire lights the scene, from where it burns before any sphere moves back, as [#1715's cel light](modern-look.md#lighting-and-fog) does, from the fire spheres' centroid weighted by heat and area, 0.15 of that light's gain at a full fireball, coloured by the mean heat, reaching 4 sides; other sprites' cel lights are merged with it by strength over distance (`particle_lights`).
The particles cast no sun shadow.

**Spark blend.**
`--sparks` picks how a spark blends with what is behind it, and `--spark-width <SCALE>` (0.1 to 10, default 2.5) multiplies each streak's base width, 0.035 of the explosion's reach (`particles/mod.rs`) ([#1750](https://github.com/neilsh/stunt-reel/issues/1750)):

| `--sparks` | Spark |
|---|---|
| `hot` (default) | white-hot light at twice the brightness, added, so bloom's bright pass takes it |
| `added` | yellow-white light added to the colour, as #1741 drew it (at `--spark-width 1`, over the sprites) |
| `over` | premultiplied over at twice the added spark's coverage: a deep orange streak with a white core, hiding what is behind it |
| `halo` | a dark halo three times as wide blended over first (0.6 of the coverage), then the added light |

In the GPU test over a sand-coloured wall (`modern_particles.rs`), `halo` and `hot` differ from the background more than `added`, and `over` less (0.71 of `added` on lavapipe).
At the base width a spark is one or two pixels across at 640x400 at INTRO's and CTRY's camera distances, and the blends look much alike there; at 2.5 times it, `hot` shows on INTRO's sand.
_Source: [Spark blend options recorded](../work/2026-12/1750_spark-blend/journal.md#2026-12-05-spark-blend-options-recorded) and [Spark widths recorded](../work/2026-12/1750_spark-blend/journal.md#2026-12-05-spark-widths-recorded)._

**Seams left.** A sprite the scenery walk places draws without a depth test, as the original's walk orders it, so one standing behind the fire still draws over it and over its sparks; the sparks write no depth, so a prop, actor or unplaced sprite drawn behind a spark also covers it, where one behind a sphere is hidden; at 2.5 times the base width a spark reads as a soft streak rather than a fine one; a collision plane in a placement's top list bounds nothing and is skipped; a box that holds the anchor is left out whole.

## Smoke columns

`--smoke` picks how `SMOKE.BIN`'s smoke column draws: its cels, or a steady stream of smoke in place of them ([#1749](https://github.com/neilsh/stunt-reel/issues/1749)).

| `--smoke` | Smoke |
|---|---|
| `cels` | the film's cels, as the modern look drew them before |
| `particles` | opaque lit grey spheres in true depth (but see [over earlier actors](#smoke-columns)), as an explosion's smoke, on the `--explosions` style's sphere mesh (the smooth one with `--explosions cels`) |
| `billboards` (default) | soft lit grey discs facing the eye, blended over the scene (also moved [over earlier actors](#smoke-columns)) |

A smoke column is every `OP_ANIMATE` of one slot whose table holds `SMOKE.BIN`'s four cels, `0x1F11` to `0x1F14`, in any order, swept by the film clock (selector `0x10`), as each of `SMOKE.BIN`'s eleven sprites is ([`sod-animate.md` § 2](../research/playone-exe/sod-animate.md#2-frame-selection)); shape `0x7E49`'s eight-frame table on the same word is not one (`stunt_core::scene::SmokeDraw`, `scene/smoke.rs`).
Its puffs run from the lowest centre to the highest, the lowest being the column's foot, and its side is the larger of its height and its largest puff.

**Particles.**
A column has no age: its cels loop from the clock for as long as the slot stands.
Its smoke is 40 spheres, each rising over 200 ticks from the foot, lifted to a quarter of the foot puff's side above the ground, along the line through the puffs' centres, one sphere to each fortieth of the climb at a phase its draws give within it (`smoke_particles` in `particles/mod.rs`).
Each stretch between two puffs takes time in proportion to its length over its mean half side, so spheres stand closer where the column is thin and its foot does not thin out.
A sphere is 0.8 of the puffs' half side where it stands times a drawn 0.55 to 1 across, set off to the side by up to 0.7 of that half side and turning as it rises; it swells in over the first 0.02 of its life and shrinks away over the last 0.15, so none pops in or out as its age wraps.
Each sphere's draws hash its slot and its index, and its age is the tick over 200 plus its phase, so a tick draws the same alone or in a span.
Its grey and its light are an explosion's smoke's, and a column lights nothing.

**Solids.**
The ground and the solids are an explosion's ([above](#explosions)), taken round the foot at the column's side, with two differences: no actor stops smoke, moving or still, and no box is too small to.
So an aircraft flies through a column, and a roof that is an actor lets smoke through; placements and view-facing props still stop it.

A sphere's path stops only where its centre comes within a hundredth of the side of a solid, not within its radius, so the column rises past a solid beside it, thinning there, rather than piling up at its foot; the sphere is then pushed out, held above the ground and shrunk to its clearance as a fire sphere is.

The game also paints a column's cels over an actor that comes before its slot in the walk, as `twars2-f` 10639 shows with smoke over an aircraft's fin.
So under the film's own camera a column's sphere or disc that overlaps, on screen, the ball round the box of such an actor moves toward the eye along its ray until it stands in front of the box's nearest point, scaled by as much (`ahead` in `particles/mod.rs`).
The actors are those beside the column as an explosion's are, measured round its foot at its side.
It stays where it is when the move would cross one of the solids along the line to the eye (a box that holds the foot and flat ground boxes are not among them), reach the near plane, or bring it from behind an actor the walk paints after the slot to in front of it.
Terrain is not tested, so a disc behind a hill can move in front of it.
Explosions' spheres and dust do not move forward.

**Draw order.**
The spheres are drawn with an explosion's.
The discs are drawn after everything opaque and before the sparks, farthest centre first (a column's disc that [steps forward](#smoke-columns) keeps the place its old distance gave it), depth-tested and writing neither depth nor the planes; each is 1.5 times its sphere's radius either way, shaded as the front half of that sphere seen from the eye and lit as a smoke sphere is, its opacity falling to nothing at the rim and broken up by the spheres' noise (`smoke_card_colour` in `mode13h.wgsl`).
Under cel shading their opacity alone is drawn again, into the [ink lines'](modern-look-finishes.md) mask.

**Seams left.** No reference film places the column (shape `0x3A80`, or `GAME.RES`'s copy `0x010D`), though community films do, so the recordings put it into INTRO and CTRY in another slot's place; the discs are sorted by their centres alone, so two that overlap can swap order between frames.
_Source: [Smoke column styles recorded](../work/2026-12/1749_smoke-particles/journal.md#2026-12-05-smoke-column-styles-recorded)._

## Dust and debris

Where an actor hits the ground, or an explosion goes off on it, the modern look raises a ring of dust and throws small chunks; there is no flag to turn it off ([#2255](https://github.com/neilsh/stunt-reel/issues/2255)).

**Impacts.**
A film records no crash, so an impact is guessed from motion alone, once a scene, from the timeline sampled each whole tick (`stunt_core::scene::Impacts`, `scene/impact.rs`).
A slot that is not the view's hits the ground at a tick when the lowest corner of its shape's extent box, under the slot's rotation, is at most 1.5 m above the terrain under its origin, or below it; it fell at 3 m/s or more over the tick before; its fall is at least halved over the tick after; its velocity changes by 4 m/s or more; and it moves under 120 m/s either side, faster being a cut or a reused slot.
A slot hits again only once it has gone 50 ticks without meeting these tests.
A slot that draws another shape than the tick before, as an aircraft swapped for its wreck does, is no impact unless it also fell 0.5 m in that tick (`IMPACT_SWAP_FALL_METRES`).
A shape without geometry never hits: an explosion's slot raises its dust as an explosion.
An explosion raises dust when its anchor is within a quarter of its cel's side of the ground, over the explosion's own age.

**Look.**
A ring is 16 soft discs at full strength, drawn as a smoke column's discs are ([above](#smoke-columns)), born round the spot and rolling outward and a little up, swelling, and fading out over 75 ticks for an impact.
With it, as many chunks thrown every way on ballistic arcs bounce once, keeping 0.3 of their upward speed and half their outward speed, then rest and shrink away by 150 ticks for an impact (an explosion's discs and chunks run over the explosion's own age); half are the ground's colour darkened, half the smoke grey, drawn with the explosions' spheres.
An impact's strength is its velocity change over 15 m/s, held to 0.3 to 1; its size follows its shape's radius and its strength, and its count of discs and chunks is the full count times one half plus half its strength, rounded (10 of 16 at the weakest, all at full); an explosion's size follows its cel's side, at full strength.
A dust disc with a ground colour fades as the camera nears it, from full strength at 6 of its radii from the eye to clear at 2, so it does not wash the page; a smoke column's discs do not fade.
Each particle's draws hash its slot, its trigger and its index, so a tick draws the same alone or in a span (`particles/dust.rs`).

**Colour.**
The discs take the palette colour of what is drawn on the ground at the spot, lightened: a prop lying on the terrain there (a field, sand, a road) first, the last in the world mesh, else of the terrain patches level under it the one the walk paints last that frame (`FilmScene`'s `ground_colour`).
INTRO's sand is such a prop over a green patch, so the patch alone gave green dust on sand.

**Solids.**
The ground and the solids are an explosion's, taken round the spot as for an explosion 6 m across, leaving out what the explosion would engulf there, the slot that hit among it (`BlastSite::engulfs`), ground-like and anchor-holding boxes as for an explosion, but no box for being small; an explosion's own dust instead keeps the explosion's solids; each disc is pushed until half its radius is clear and each chunk its whole radius, then shrunk to fit.

**Seams left.** Gunfire (`0x0101` in INTRO) and thrown eggs (BOMB) count as impacts and raise small puffs, though not an egg that changes shape as it lands after falling under 0.5 m in that tick; a crash that swaps shape while falling under 0.5 m a tick, shallow however fast, raises no dust; BHCHASE's helicopter skims a field low enough to raise dust; a road or runway that is not a prop on the terrain takes the terrain's colour.
_Source: [Prototype options recorded](../work/2026-12/2255_impact-dust/journal.md#2026-12-10-prototype-options-b-ring-c-ring-debris-d-spray)._
