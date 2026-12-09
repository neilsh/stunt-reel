# Render the modern look

`--look modern` lights the film in RGB against its sun, with a sky fill, hazes distance blue-grey and fogs it toward the horizon sky, through pipelines and shader entry points beside the parity ones; `--look mode13h` is the default.
It is for showing a film, not for scoring one: `--out-dir` refuses it, since the render store holds Mode 13h renders that are scored, except with `--at-ticks`, which writes stills instead ([Render quick stills of a film](render-quick-stills.md)); and `stuntreel shape-views` stays on the Mode 13h look.
The film and its flags are those of [Render a film in the native engine](render-a-film.md#watch-it).

```bash
stuntreel --look modern <film and flags>
stuntreel --look modern --headless <film and flags> --video film.mp4
stuntreel --look modern --headless <film and flags> -o still.png
stuntreel --look modern --no-grade --no-vignette --no-bloom --no-detail <film and flags>
stuntreel --look modern --sun-shadows <film and flags>
stuntreel --look modern --no-antialias <film and flags>
stuntreel --look modern --smoke cels <film and flags>
stuntreel --look modern --explosions cels <film and flags>
stuntreel --look modern --scenery-detail 1 <film and flags>
```

| Flag | Default | What it does |
|---|---|---|
| [`--no-grade`](#grade-vignette-and-bloom) | on | grade: more saturation and contrast, a warm shift |
| [`--no-vignette`](#grade-vignette-and-bloom) | on | vignette: darker corners |
| [`--no-bloom`](#grade-vignette-and-bloom) | on | bloom: the sun's glow and near-white surfaces bleed light |
| [`--no-detail`](#surface-detail) | on | detail: ground materials by colour family; ripples, a sun glint and a sky reflection on water; windows on grey building walls |
| [`--clouds`](#clouds) | off | a drifting cloud layer in the sky, and its shadows on lit surfaces |
| [`--sun-shadows`](#sun-shadows) | off | buildings, terrain, polygon trees and actors cast shadows from the film's sun |
| [`--no-antialias`](#antialiasing) | antialiased | leaves polygon edges jagged |
| [`--smoke`](#smoke-columns) | `billboards` | how `SMOKE.BIN`'s smoke column draws: the film's `cels`, or a stream of smoke as `particles` or `billboards` |
| [`--explosions`](#explosions) | `textured-facets` | how explosions draw: `textured-facets`, `spheres` or `faceted` particles, or the film's `cels` |
| [`--scenery-detail N`](#scenery-detail) | 32 | draws the scenery at `N` times `PLAYONE`'s level of detail; 1 is `PLAYONE`'s |

Each is refused without `--look modern`.
To render it larger than 320x240, see [Render at 2× or 4×](render-a-film.md#render-at-2-or-4).

## Geometry

The modern and diagnostic looks draw every vertex where it projects, so on a large page an edge moves a page pixel at a time, where the Mode 13h look moves each vertex to the 320x200 pixel `PLAYONE` puts it on (`ModernUniform::raster` in `camera.rs`, `unsnapped` in `mode13h.wgsl`).
Lines, outlines, a block's size and the back-face test's one-pixel threshold keep their Mode 13h sizes as a style.
So a line is one Mode 13h pixel wide scaled to the page, never a hair on a large one, and FXAA smooths its edges ([`lines.rs`](../../crates/stunt-render/tests/gpu/lines.rs)).
An `OP_BLOCK` (a distant stand-in, such as BOMB's far town) changes shape by its colour ([#1700](https://github.com/neilsh/stunt-reel/issues/1700)).
A block in a vivid colour (at full brightness, its brightest channel 0.9 or more and its HSV saturation 0.85 or more: the palette's pure hues, not its greys or sky blues) that is neither pre-shaded nor a shadow is a lamp: a round blob of radius `h + 1` Mode 13h pixels, `h` the parity square's half-side, whose centre takes white as an `OP_DOT` lamp's does but without the flicker, so with bloom on a bright one's core glows.
Any other block is a mass: the parity square with its corners rounded to half its half-side, its outer half Mode 13h pixel mixed up to 0.3 toward the horizon's colour on top of the distance fog (a wider or stronger rim reads as a pale frame on blocks a few pixels across) (`modern_outside_sphere`, `block_lamp_core`, `block_rim_fog` and the `BLOCK_*` constants in `mode13h.wgsl`).
An `OP_DOT` (a lamp, as on LAND's runway) is the exception: where the other looks plot its one pixel, the modern look draws a round disc 1.5 Mode 13h columns in radius within 50 m, shrinking to 0.75 from 100 m out ([#1693](https://github.com/neilsh/stunt-reel/issues/1693)): its inner 0.35 an opaque core up to half white at the centre so bloom haloes it, and round it a glow over the finished scene, fading out by the rim, unless the scene hides its core or it lies in a decal ([#1722](https://github.com/neilsh/stunt-reel/issues/1722)).
The white mix flickers by a tenth at 1.5 Hz of film time, out of step between lamps (a shape's copies share them), repeatable per tick, and the lamp fogs like a line (`lamp_clip`, `lamp_core`, `fs_modern_lamp_glow` and the `LAMP_*` constants in `mode13h.wgsl`, `renderer/lamps.rs`).
An `OP_ANIMATE` sprite (an explosion's `EXP1`–`EXP8` cels, the smoke column's puffs, a community billboard) is the other: where the Mode 13h and diagnostic looks fill its texels as square runs, the modern look draws it as one quad sampling its cel, laid over the scene ([#1697](https://github.com/neilsh/stunt-reel/issues/1697)).
Its art is filtered from the 4x4 nearest texels with Gaussian weights, the colour over 0.5 of a texel and the coverage over 0.7, so it upscales without hard texel steps, and its silhouette within the cel feathers over about a texel while solid art, smoke included, stays opaque; an isolated texel fades almost away.
A texel takes 12% white in proportion to how fiery it is (its chroma from 0.15 to 0.45, or its Rec. 709 luma from 0.75 to 0.90, whichever counts more), so with bloom the white cores clear the bright pass and glow while orange fire mostly stays under it and mid-grey smoke takes no white at all.
It takes no sun, fill, sun shadow, surface detail or highlight, but fogs, grades and vignettes like the rest (`sprite_colour` and the `SPRITE_*` constants in `mode13h.wgsl`, the atlas in `sprite_atlas.rs`).
Its cels cross-fade instead of stepping ([#1718](https://github.com/neilsh/stunt-reel/issues/1718)): with `p` the frame count times the bank word that picks the frame, the drawn frame shows alone half way through its share of `p`, and before or past that it fades with the previous or next frame by up to half, so at a frame switch both sides show the two cels half and half (`cel_blend` in `scene/sprite.rs`).
The two cels' colour, glow and coverage are mixed before the white, fog and finish, and the light below follows the drawn cel alone (`sprite_light.rs`).
A sprite on the film clock (selector `0x10`) loops, so its last frame fades with its first; on any other selector nothing fades before the first frame's middle or past the last frame's, and a frame whose neighbour the film lacks (`CTRY.ALL` holds 3 of its explosion's 12) does not fade.
The fraction comes from the tick's bank word, so a sprite on the film clock fades in whole-tick steps, and a tick fades the same every time.
A sprite the scenery walk places keeps its place in the draw order; any other is drawn after everything else, hidden by what is nearer but writing no depth, and a ground shadow is not drawn over a sprite where its cel shows.
The index plane takes the drawn cel's nearest texel's index, or under a fade the other cel's where the drawn cel's is transparent, the feathered fringe included.
On a page or window wider than 4:3, other than a 16:10 page, they draw edge to edge with the view widened to match (Hor+): [Render at 2× or 4×](render-a-film.md#render-at-2-or-4).

## Scenery detail

The scenery's `SP_1NODE`s draw a coarse stand-in, such as a city block of `OP_BLOCK` squares, beyond a split distance and their subtree's own models within it ([`lod.md`](../../research/playone-exe/lod.md)).
The modern look multiplies each positive split distance by `--scenery-detail`, 32 by default, four times the community `si-8x` patch's factor ([`lod.md` § 4.6](../../research/playone-exe/lod.md#46-what-the-modern-looks-detail-factor-reaches)), except as below; at the default lens a gate keeps its subtree to about twice its split distance in depth ([`lod.md` § 2](../../research/playone-exe/lod.md#2-where-ds0x22a4-comes-from)), so BOMB's far-town blocks, split distance 100, draw their houses to about 6,400 m rather than as blocks ([#1738](https://github.com/neilsh/stunt-reel/issues/1738)); the Mode 13h and diagnostic looks keep `PLAYONE`'s (`scaled_split` and `place_props` in `world/scenery/mod.rs`).
A film's archive can lack a node's finer models (`BOMB.ALL` lacks its lighthouse's), so a node whose subtree has more of the shapes directly behind it missing from the archive than placed keeps `PLAYONE`'s split distance and its stand-in: BOMB's lighthouse keeps its stand-in, since `BOMB.ALL` lacks its finer models.
Rendering from the game's `RES` files (`--game`) treats every shape in them as placeable; that has not been rendered at 8 or 32.
On the whole BOMB film, 8 (the default before 32) drew 18% slower than 1 on lavapipe at 640x480 in a cloud session.

## Lighting and fog

A facet takes `min(SUN * lambert + fill, 1)` per channel of its palette colour at full brightness: the fill is a hemisphere term, brighter facing up than facing down and tinted toward the sky, so a wall turned from the sun keeps about four fifths of its colour where it once fell to half (`ModernUniform::SUN`, `FILL_UP`, `FILL_DOWN` and `FILL_TINT` in `camera.rs`).
A Gouraud ramp (`GVPOLY`) is smooth: the fragment blends the palette entries either side of its fractional index where Mode 13h steps by whole entries; a flat polygon is one index and stays a single colour, faceted from its neighbours.
Polygons whose colour already carries `OP_SHADES` light keep their palette colour, ramp smoothed, with no sun and no fill, so the sun lights nothing twice, and so do facet-less lines, which have no normal to light; a letterbox, on a page taller than 4:3, is the Mode 13h look's.
Two exceptions: an explosion's light (below) reaches such polygons too, and an actor's Gouraud polygon in the grey/white ramp (palette 32–63) or the slate grey/steel group (144–159) also takes a highlight: Blinn–Phong against the sun about the `OP_SHADES` normals its corners were shaded by, interpolated across the polygon, in the sun's colour and capped at white, its outline along with it (`modern_specular` and its `SPECULAR_*` constants in `mode13h.wgsl`, [#1476](https://github.com/neilsh/stunt-reel/issues/1476)).
Scenery, other colours and flat polygons take no highlight, nor does a pixel whose interpolated normal is turned from the sun.
An `OP_SPHERE`, such as a tree crown, is a round disc at the page's resolution, not the Mode 13h look's disc of 320x200 pixels: it is centred on the sphere's projected centre, at the projected radius unfloored, so it grows smoothly as it nears, and it is lit as a sphere seen along the view axis, its top brighter under a high sun, and darkened toward its limb, to three quarters of its light at the edge (`modern_disc`, `modern_light_normal` and `sphere_rim` in `mode13h.wgsl`); a sphere of a pre-shaded colour and a sphere's shadow keep their flat colour.
An `OP_PERFDISK` disc not in a pre-shaded colour is lit about its own plane ([#1701](https://github.com/neilsh/stunt-reel/issues/1701)).
A disc at least 8 m in radius (LOCATION's ground circle, `0x07C6`, or a cloud's puffs), or a disc drawn as scenery within 15 degrees of level and at least 2.5 m in radius, is lit as a flat facet.
Any other disc is an actor's, such as a wheel's tyre and hub: over its outer 12% of radius (wider where that is under a pixel and a half) its normal tilts outward and its light falls to 0.7 at the edge, so it reads as rounded, and it takes a Blinn–Phong sun highlight, weak and broad on a dark disc (luma under 0.2, a tyre) and stronger and tighter on any other (a hub); FXAA smooths its edge (`modern_perfdisk_light` and its `DISC_*` constants in `mode13h.wgsl`).
Under a high sun a wheel, which stands upright, takes little direct light, so it shows darker than its palette colour.

An open model from a pack (Kenney's) draws in its own colours, not the palette index it snaps to in the Mode 13h look ([#1950](https://github.com/neilsh/stunt-reel/issues/1950)): each corner keeps its material colour times its texture at the corner's own texture point, given the hue and chroma of its nearest island anchor at its own lightness, a near-grey a cool blue-grey (`IslandPalette::recolour`), and its authored normal, unless a primitive of the model has none, when the whole model lights by its facets (`load_glb` in `prop_assets.rs` fills `OpenModelMesh::corner_colours` and `corner_normals`; `push_fitted_mesh` copies them into `SodVertex::true_colour` and `smooth_normal`).
An actor's triangle interpolates its corner colours; a world prop, drawn in the terrain pass, takes its first corner's colour, as that pass has no interpolator left; both light by the interpolated corner normals, so a curved body shades smoothly.
Its outline keeps the palette colour, and its shadow its shadow colour.
The colour maps of most Kenney kits `data/open/prop_assets.toml` maps (`Textures/colormap.png`) are swatches of flat colour or a vertical gradient, so per-corner colour keeps them without a texture lookup.
A painted face, whose texture area spans at least a texel on both axes (Blocky Characters' faces and clothes), instead takes its texture's mean on every corner, flat (`sample_painted_face`); the diagnostic look keeps the facet normals.

Before the fog, distance takes an aerial haze ([#1759](https://github.com/neilsh/stunt-reel/issues/1759)): a mix toward a blue-grey (the horizon colour halfway to sky entry 228, warmer toward the sun) by `0.4 * (1 - exp(-max(d - 300 m, 0) / 2500 m))`, falling toward 60% of that with height above y = 0 by `exp(-height / 1200 m)`, and fading out as the fog takes over (`modern_atmosphere` and its `HAZE_*` constants in `mode13h.wgsl`).
Polygons, sprites and particles take it; sparks and shadow masks, which add light or scale it, take the fog's fade only.

An explosion lights what is round it ([#1715](https://github.com/neilsh/stunt-reel/issues/1715)): up to 8 `OP_ANIMATE` sprites a frame whose cels have fiery texels are each a point light at the sprite's centre, always on in the modern look and in no other.
Its strength is 1.5 times the cel's emissive share (each texel weighted by how fiery the sprite rule above counts it, its chroma from 0.15 to 0.45 or its luma from 0.75 to 0.90, over all the cel's texels, transparent ones included) and its colour the weighted mean of those texels at unit luma, both under the frame's palette, so the light swells and fades with the explosion's cels and with a palette fade, fire lights warm, and mid-grey smoke lights nothing.
It reaches 4 times the sprite's side, falling off as `(1 - (d / reach)^2)^2`, and a facet takes it by its lambert toward the light, times its unlit palette colour, on top of the sun and fill and past their cap, so a fireball can light a wall above its palette colour, up to white; a pre-shaded polygon takes it about its facet, and a shadow, a facet-less line and a sprite take none.
The 8 kept are the strongest for their distance from the eye, a tie to the earlier sprite, and they cast no shadow (`sprite_light.rs`, `sprite_light` in `mode13h.wgsl`).
With [particle explosions](#explosions) an explosion's light comes from its fire instead, and its cels give none; `--explosions cels` keeps this cel light.

The fog is measured to the point each pixel shows on its facet's plane (`modern_surface_point` in `mode13h.wgsl`); a pre-shaded polygon, an `OP_PERFDISK` or `OP_SPHERE` disc, a shadow and a facet-less line take the interpolated position.

## Explosions

`--explosions` picks how an explosion draws; with every choice but `cels` it is lit 3D spheres of fire and smoke and spark streaks in true depth, in place of its cels ([#1741](https://github.com/neilsh/stunt-reel/issues/1741)).

| `--explosions` | Spheres |
|---|---|
| `textured-facets` (default) | 80 faces, each lit by its face's normal, the noise texture taken at the smooth sphere's normal so it varies across each facet |
| `spheres` | 320 faces, smooth |
| `faceted` | 80 faces, each lit and textured by its face's normal, one tone a facet |
| `cels` | none: the film's cels, as the modern look drew them before |

An explosion is an `OP_ANIMATE` whose bank word is the slot's animate word (selector `0x16`) and whose table holds more than one frame, as the stock explosion shapes' are ([`sod-animate.md` § 2](../../research/playone-exe/sod-animate.md#2-frame-selection)); `SMOKE.BIN`'s smoke column (selector `0x10`) is not one: it is a [smoke column](#smoke-columns).
It is found whether or not the archive holds the cel the word picks, so the particles never blink where a demo archive lacks a cel (`stunt_core::scene::BlastDraw`, `scene/blast/mod.rs`).

**Age.**
The fire follows an age from 0 to 1: the word over 65536 while it rises; once it falls, the age rises on from the peak's at the last rising step's rate, or at the rate that reaches 1 a tick after the fall's last, whichever is faster, so a fireball never re-ignites as the word falls and has burnt out when the slot goes (`blast_age`).
A slot whose shape turns into the explosion starts new.
Each slot's age at every whole tick is worked out once a scene from the timeline sampled once a tick (`BlastWords`), and a fractional tick takes the line between its whole ticks', so a frame samples nothing more.

**Particles.**
An explosion is 60 fire spheres bursting from the anchor under drag (a closed form in the age), rising, swelling, cooling white to soot and shrinking with the square root of their fade; 30 smoke spheres born from age 0.25 to 0.6, rising, spreading and shrinking away from 0.7; and 24 spark streaks on ballistic arcs, gone by an age of 0.25 to 0.5 (`particles.rs`).
Fire emits along a heat ramp, limb-darkened and mottled by seeded 3D value noise, its white core past bloom's bright pass; soot and smoke, a palette grey, take the sun and sky fill; all of it fogs, grades and vignettes like the rest (`particle_colour` in `mode13h.wgsl`).
Each particle's draws hash its slot, its sprite and its index, so a tick draws the same alone or in a span.

**Solids.**
No sphere or spark ends inside a solid listed below or under the ground the grid samples:

- The emitter stands at least a quarter of the cel's side above the ground plane under the anchor, and every particle launches into the half-space above that plane.
- The ground is the terrain's plane at each cell of a 9 by 9 grid 1.5 sides either way of the anchor; a sphere is held its radius above the planes of every cell its footprint covers.
- The solids are, within 1.5 sides of the anchor, each placement's collision boxes and cubes, a box or cube leading to a nested list that holds a plane standing for what it bounds; a placement whose lists give no box, a view-facing prop and each actor stand as their shape's extent box (an actor's through its matrix).
  A stand-in placement, a shadow-only actor and a shape with no extent stand for nothing, and a placement's or prop's extent box that holds the anchor is ground the explosion stands on and is left out.
- What blows up is left out, so the fire engulfs it: the slot's own shape, any actor within 0.5 m of the anchor, and an actor at rest (moved no more than a millimetre over the tick before) whose box, grown by a quarter of the side, holds the anchor.
  A moving actor farther than 0.5 m is never left out, so a vehicle driving past an explosion pushes the fire aside.
- A sphere moves along its path from the emitter in four chords and stops where one first comes nearer a solid than its radius, so it cannot tunnel through a thin wall; a chord that starts nearer than that, as beside CTRY's pillar, stops only once it comes nearer still, so fire is thrown away from a wall instead of piling up at the emitter.
  It is then pushed out of each solid along its nearest face and held above the ground, three rounds, and last shrunk to its clearance from the nearest solid and the ground, or dropped when that is under a hundredth of the side.
- A spark whose arc, in 16 chords, meets a solid or goes under the ground is not drawn.

In INTRO at tick 2730 the camera truck driving past the explosion (slot 12, about 2 m off and moving 2.9 m/s) stays solid, so the fireball sits above its roof where the original draws the cels over it; what blows up there is slot 10's earlier shape, which the explosion replaces.
_Source: [The INTRO check](../../work/2026-12/1741_modern-particles-production/journal.md#2026-12-04-particle-explosions-in-production)._

**Draw order and light.**
The spheres are opaque and drawn after the world's base and decal slices and before what the scenery walk places, so a prop, actor or unplaced sprite behind a sphere is hidden and a nearer one draws over it.
The sparks are drawn right after the spheres, depth-tested but writing no depth, so a sprite the scenery walk places covers them wherever it stands, and a nearer prop, actor or unplaced sprite covers them; `--sparks-over-sprites` draws them last instead, so a spark shows over a nearer sprite.
The fire lights the scene as #1715's cel light does, from the fire spheres' centroid weighted by heat and area, 0.15 of that light's gain at a full fireball, coloured by the mean heat, reaching 4 sides; other sprites' cel lights are merged with it by strength over distance (`particle_lights`).
The particles cast no sun shadow.

**Spark blend.**
`--sparks` picks how a spark blends with what is behind it, and `--spark-width <SCALE>` (0.1 to 10, default 2.5) multiplies each streak's base width, 0.035 of the explosion's reach (`particles.rs`) ([#1750](https://github.com/neilsh/stunt-reel/issues/1750)):

| `--sparks` | Spark |
|---|---|
| `hot` (default) | white-hot light at twice the brightness, added, so bloom's bright pass takes it |
| `added` | yellow-white light added to the colour, as #1741 drew it (at `--spark-width 1`, over the sprites) |
| `over` | premultiplied over at twice the added spark's coverage: a deep orange streak with a white core, hiding what is behind it |
| `halo` | a dark halo three times as wide blended over first (0.6 of the coverage), then the added light |

In the GPU test over a sand-coloured wall (`modern_particles.rs`), `halo` and `hot` differ from the background more than `added`, and `over` less (0.71 of `added` on lavapipe).
At the base width a spark is one or two pixels across at 640x400 at INTRO's and CTRY's camera distances, and the blends look much alike there; at 2.5 times it, `hot` shows on INTRO's sand.
_Source: [Spark blend options recorded](../../work/2026-12/1750_spark-blend/journal.md#2026-12-05-spark-blend-options-recorded) and [Spark widths recorded](../../work/2026-12/1750_spark-blend/journal.md#2026-12-05-spark-widths-recorded)._

**Seams left.** A sprite the scenery walk places draws without a depth test, as the original's walk orders it, so one standing behind the fire still draws over it and over its sparks; the sparks write no depth, so a prop, actor or unplaced sprite drawn behind a spark also covers it, where one behind a sphere is hidden; at 2.5 times the base width a spark reads as a soft streak rather than a fine one; a collision plane in a placement's top list bounds nothing and is skipped; a placement standing over the anchor is left out whole.

## Smoke columns

`--smoke` picks how `SMOKE.BIN`'s smoke column draws: its cels, or a steady stream of smoke in place of them ([#1749](https://github.com/neilsh/stunt-reel/issues/1749)).

| `--smoke` | Smoke |
|---|---|
| `cels` | the film's cels, as the modern look drew them before |
| `particles` | opaque lit grey spheres in true depth, as an explosion's smoke, on the `--explosions` style's sphere mesh (the smooth one with `--explosions cels`) |
| `billboards` (default) | soft lit grey discs facing the eye, blended over the scene |

A smoke column is every `OP_ANIMATE` of one slot whose table holds `SMOKE.BIN`'s four cels, `0x1F11` to `0x1F14`, in any order, swept by the film clock (selector `0x10`), as each of `SMOKE.BIN`'s eleven sprites is ([`sod-animate.md` § 2](../../research/playone-exe/sod-animate.md#2-frame-selection)); shape `0x7E49`'s eight-frame table on the same word is not one (`stunt_core::scene::SmokeDraw`, `scene/smoke.rs`).
Its puffs run from the lowest centre to the highest, the lowest being the column's foot, and its side is the larger of its height and its largest puff.

**Particles.**
A column has no age: its cels loop from the clock for as long as the slot stands.
Its smoke is 40 spheres, each rising over 200 ticks from the foot, lifted to a quarter of the foot puff's side above the ground, along the line through the puffs' centres, from a phase its draws give (`smoke_particles` in `particles.rs`).
A sphere is 0.8 of the puffs' half side where it stands times a drawn 0.55 to 1 across, set off to the side by up to 0.7 of that half side and turning as it rises; it swells in over the first 0.12 of its life and shrinks away over the last 0.15, so none pops in or out as its age wraps.
Each sphere's draws hash its slot and its index, and its age is the tick over 200 plus its phase, so a tick draws the same alone or in a span.
Its grey and its light are an explosion's smoke's, and a column lights nothing.

**Solids.**
The ground and the solids are an explosion's ([above](#explosions)), taken round the foot at the column's side.
A sphere's path stops only where its centre comes within a hundredth of the side of a solid, not within its radius, so the column rises past a solid beside it, thinning there, rather than piling up at its foot; the sphere is then pushed out, held above the ground and shrunk to its clearance as a fire sphere is.

**Draw order.**
The spheres are drawn with an explosion's.
The discs are drawn after everything opaque and before the sparks, farthest centre first, depth-tested and writing neither depth nor the planes; each is 1.5 times its sphere's radius either way, shaded as the front half of that sphere seen from the eye and lit as a smoke sphere is, its opacity falling to nothing at the rim and broken up by the spheres' noise (`smoke_card_colour` in `mode13h.wgsl`).

**Seams left.** No film in the local corpus places the column (shape `0x3A80`, or `GAME.RES`'s copy `0x010D`), so the recordings put it into INTRO and CTRY in another slot's place; the discs are sorted by their centres alone, so two that overlap can swap order between frames.
_Source: [Smoke column styles recorded](../../work/2026-12/1749_smoke-particles/journal.md#2026-12-05-smoke-column-styles-recorded)._

## Shadows

An actor's shadow keeps `PLAYONE`'s shape and place, its shape flattened onto the ground under it ([`hero-shadow.md`](../../research/parity/aircraft/hero-shadow.md)), but where the Mode 13h look fills it in index 0, black, the modern look darkens what is under it to half (`SHADOW_DARKEN` in `shadow.wgsl`), with a soft edge that goes from 10% to 90% of the change over 1 to 2 Mode 13h pixels (1.89 at 320x240 and 1.69 at 1280x960 in `modern_shadow.rs`'s GPU test).
The main pass writes a shadow to the planes alone, so the index, layer and shape planes hold it as a Mode 13h page does; a mask pass then draws the frame's shadows into one mask against the main pass's depth, so overlapping shadow polygons, of one actor or of two, darken once, and a body that hides its shadow keeps its colour; two passes over the box round the shadows filter the mask with a tent of taps half a Mode 13h pixel apart, along x then along y, the second multiplying the colour after the grade and vignette and before the antialiasing pass (`renderer/shadow.rs`).
The mask also marks the pixels of each actor that casts a shadow, which no shadow darkens, and under them the filter reads the shadow's whole footprint, hidden or not, so a plane standing on its shadow keeps its wheels' colour, with no lit fringe in the shadow round them.
Anything else beside a visible part of a shadow, such as a prop, a sprite or an actor that casts none, can still take about 1 to 2 Mode 13h pixels of the filtered darkening, and so can the outlines the main pass strokes over a shadow.
The mask carries the share of the shadow the fog leaves, so a far shadow fades with its ground, and a frame with no shadow runs none of these passes.

### Sun shadows

`--sun-shadows` casts shadows from the film's sun, the direction film variable 13 sets ([`light.md` § 1.4](../../research/playone-exe/light.md#14-how-high-the-films-set-the-sun) lists how high the vault films set it), in place of the flat shadow above: the main pass still writes an actor's flat shadow to the planes, but the mask and filter passes do not run, so it darkens nothing.
Before each frame three square depth maps are drawn from the sun, each the power of two at or above four texels a page row, 1024 to 2048 texels across (1024 up to 256 rows, 2048 above and in a window), orthographic and reaching 30, 150 and 750 m either side of a centre half that far ahead of the camera, their texels fixed in the world so edges hold still as the camera moves (`SunShadows` in `camera.rs`, `vs_sun_depth` in `mode13h.wgsl`).
A prop or actor without disc rims whose box lies outside a map is not drawn into it.
They hold what the frame draws: the world's base and decal slices in view, props and actors; lines, discs, spheres (so a tree's round crown), blocks, sprites and the flat shadows cast nothing, and neither does a hill outside the view.
A lit facet keeps `mix(0.6, 1, direct)` of its colour, where `direct` rises from 0 at a grazing sun to 1 from a lambert of 0.25 and is cut by how much the maps hide the point (a 3x3 filtered lookup in the nearest map that holds it, blended into the next over each map's outer fifth and faded out at the far map's edge): a wall turned from the sun and the ground in a cast shadow take the same 0.6 share.
A lit sphere's disc looks up the point each pixel shows on the sphere, not its centre, so a shadow's edge can cross a crown (`sphere_surface_point` in `mode13h.wgsl`).
An `OP_PERFDISK` disc not in a pre-shaded colour takes a cast shadow like any lit facet, so LOCATION's ground circle carries the stones' shadows; a pre-shaded disc has no facet and takes none.
A pre-shaded polygon (an actor's Gouraud polygon, a `SHADE*` fill), whose colour already carries the sun, darkens only in a cast shadow, to the same 0.6 share about its facet, outline included, and its highlight goes out there; a line with no facet (a `ZLINETO`) takes no cast shadow.
Under a sun below about 3 degrees the maps are not drawn and the flat shadows darken as without the flag.
On lavapipe at 1280x960 a frame of the prototype took about 30% longer with them on, over a `CTRY` and a `LOCATION` span.
_Source: [Why the owner found CTRY's plane and LOCATION's canyon odd](../../work/2026-12/1478_modern-sun-shadows/journal.md#2026-12-02-why-the-owner-found-ctrys-plane-and-locations-canyon-odd)._

## Sky

The sky is a smooth gradient, not the Mode 13h look's bands: each pixel's view ray is placed on `PLAYONE`'s band edges (edge `j` is the point `1024 j` out and `2048 - 128 j` up, so a ray's elevation gives a continuous `j`) and takes the blend of palette entries `224 + j`, the zenith colour straight up.
At and below the horizon (edge 14's elevation, about 1 degree up) and in an orthographic view it is the horizon colour, index 238, the colour distance fogs to, so fog and sky meet with no seam (the haze fades out as the fog reaches it), a low sun's glow included; PLAYONE's `0xD0` ground fill is not drawn.
The gradient follows the view's elevation, so it matches the bands on the view's centre column and differs from their straight edges under pitch.
The sun is a soft glow toward its colour (index 239) rather than the hard disc: strongest, 0.9 of the way to the sun colour, within 1 degree of the sun and gone beyond 5, and it tints only the sky above the horizon (`ModernUniform::GLOW_INNER_DEGREES`, `GLOW_OUTER_DEGREES`, `GLOW`).
The sky entry points are `fs_sky_modern` and `fs_sky_modern_plane` in the modern section of `mode13h.wgsl`; the plane still holds the Mode 13h sky's index, so picking and the layer plane are unchanged.

### Clouds

`--clouds` ([#1761](https://github.com/neilsh/stunt-reel/issues/1761)) adds a cumulus layer at 1,500 m (`ModernUniform::CLOUD_HEIGHT`) to every film alike, off by default; with it off the page is byte-identical to one rendered without the flag.
A sky ray meets the layer, and three octaves of value noise, the largest a 1,200 m cell (`CLOUD_CELL`), give the cover there; the layer drifts with the film tick, so a tick draws the same sky (`[I4]`).
A cloud is white on its sunward side and grey where thick, and fades into the horizon colour from 3 km out and away by 30 km, so the horizon stays the fog's colour; water's sky reflection takes the clouds too (`modern_clouds` in `mode13h.wgsl`).
Each facet point, lit or pre-shaded, looks up the same cover along the sun's direction and loses up to 30% of its colour under the thickest cloud (`CLOUD_SHADOW`, `modern_cloud_shadow`); flat shadows, lines and sprites take none.
A film's own `OP_PERFDISK` cloud puffs are drawn as before, beside the layer, and take no cloud shadow.

## Antialiasing

The modern look smooths polygon edges by default with an FXAA pass over the finished colour, after the grade and vignette (FXAA 3.11 quality preset 12 at its published defaults, over Rec. 709 luma, in `post.wgsl`).
It reads only the view rectangle, so the bars, the rows below `--viewport-rows` and the credits, painted after it, are untouched, and so are the planes; thin lines and outlines soften a little, and an edge whose luma contrast is under a sixth of its brighter side's luma, or under 1/12 in all, is left as it is, so two colours of similar brightness keep a hard edge.
`--no-antialias` turns it off: with `--no-bloom` too, no post pass is built and the scene is drawn straight into the page; the other looks refuse it.

## Grade, vignette and bloom

Three finishes sit on top, grade, vignette and bloom, each on unless its `--no-` flag is given; with all three off the page is byte-identical to one rendered without them (with `--no-antialias`, or before the antialiasing pass).

The grade raises saturation and contrast about mid-grey a little and warms the colour a touch, in the target's sRGB values (`ModernUniform::GRADE_SATURATION` 1.10, `GRADE_CONTRAST` 1.05, `GRADE_WARM` 0.010, added to red, 0.35 of it to green, taken from blue).
The vignette darkens toward the corners by `1 - VIGNETTE * smoothstep(VIGNETTE_START, VIGNETTE_END, r)`, `r` the distance from the centre of the rectangle the scene is drawn into (the frame, or its top `--viewport-rows` rows headless) over its half-diagonal; `VIGNETTE` is 0.25, from 0.5 to 1.0 (`ModernUniform`).
Both are applied to every modern fragment, the sky included, in `modern_finish` in the modern section of `mode13h.wgsl`; any letterbox bars are neither graded nor vignetted, and the planes are unchanged.

Bloom lets the sun's glow and near-white surfaces bleed light past their edges, in the same post pass chain as the antialiasing (`renderer/post.rs`, `post.wgsl`).
A bright pass takes the finished colour, graded, with the vignette undone so a bright corner still blooms, weighted by `smoothstep` of its Rec. 709 luma from `BLOOM_THRESHOLD_LOW` (0.86) to `BLOOM_THRESHOLD_HIGH` (0.90): the sky gradient and the horizon grey that distance fogs to (index 238, about 0.82) take nothing, the sun glow's core and palette whites such as entries 60 to 63 take nearly all.
It is blurred by the dual-filter chain of Jimenez (SIGGRAPH 2014): 13-tap downsamples, the first level a quarter of the page (`BLOOM_FIRST_DIVISOR`, 4) and each later level half the last, until a level is at most `BLOOM_LEVEL_ROWS` (32) rows tall, then tent upsamples summed back up, so on a page over 128 rows tall the halo is roughly the same share of the picture, within a factor of two, at any size.
The sum, times `BLOOM_INTENSITY` (0.5) over the number of levels and vignetted like the rest, is added to each pixel after FXAA.
A pixel the halo does not reach gains exactly 0 and is byte-identical to the page with `--no-bloom`, with FXAA on or off; the bars, the rows below `--viewport-rows` and the planes are untouched, and with `--no-bloom` no bloom pass is built.

## Surface detail

Surface detail, not a finish, has their rules: on by default, and with `--no-detail` the page is byte-identical to one without it.
The sky, actors and the planes are unchanged; of walls, only vertical prop facets in mid greys change ([windows](#building-windows)), building walls and a few others.

### Ground materials

Surface detail gives the ground a material chosen by the lit base colour's family (`ground_material` in `mode13h.wgsl`), as a colour multiplier applied before the fog mix, so distance fades it.
It takes the terrain layer and a prop facet turned within about 18 degrees of straight up (`abs(normal.y) > 0.95`), which includes roofs and flat-topped props; water facets take the water detail instead (below).

- Green (grass, fields): hue patches of about 160 m between yellow-green and blue-green at unchanged luma, a brightness swell with them, clumps of about 6 m and a fine speckle.
- Warm (sand, dirt): wind ripples of 1.3 m, warped, with dune-scale shading of about 70 m and a speckle.
- Grey (tarmac, concrete, rock): a fine aggregate of 0.3 m and stains of about 18 m.
- Blue: nothing.

A non-blue terrain facet steeper than about 18 degrees (fully by about 32) also takes warped strata keyed on height and a mottling.
The pattern shows at `GROUND_AMP` (0.33, a third softer than the prototype) times `ModernUniform::DETAIL_SCALE` (2.0) times one minus the fog mix; it changes brightness and hue only, with no relief lighting.
Each octave fades out where its cells are under about 2 px, so far ground does not shimmer.
It is keyed on the ground point the pixel shows (`modern_surface_point` in `mode13h.wgsl` intersects the pixel's ray with the facet's plane), not the interpolated vertex position; so the material stays fixed to the terrain as the camera moves; its strength still varies with distance and fog, and the GPU test sees the same ground point from two camera positions 20 m apart along one view ray agree within 1.5%.
The ground materials are static.

### Building windows

On a building's walls surface detail draws a grid of windows ([#1763](https://github.com/neilsh/stunt-reel/issues/1763)), so a city no longer reads as a field of grey boxes (`modern_windows` and the `WINDOW_*` constants in `mode13h.wgsl`).
A wall is a lit (not pre-shaded) scenery prop facet within about 6 degrees of vertical (`abs(normal.y) <= 0.1`) drawn in the grey ramp's palette entries 36 to 58.
That leaves out the slate greys (144-159, `LAND`'s hangars), entries 160-166, the ramp's darkest entries (32-35, the side of `LOCATION`'s oil platform) and its near-whites (59-63, `BOMB`'s church spire), which a rule on any neutral grey (the brainstorm prototype's) put windows on, in a sweep of 38 stills across the seven reference films; entries 36-58 also take in `LOCATION`'s bridge piers and its oil derrick's legs, which show a faint grid.
The panes lie on world-space cells 3.2 m wide and 3.6 m tall, starting one floor above world height 1 m, since a wall does not know where its building stands, so no wall below world height 4.6 m takes windows: the lowest floor of a building standing near height 0 stays blank, but one on raised ground does not.
Each pane is a dark glass tint mixed with the sky reflected about the wall, varied per cell, and scaled by one minus the fog mix; where a cell spans under about 12 pixels the grid fades toward its mean colour, gone by about 3, so far walls do not shimmer.
The grid is static, so a tick renders the same every time.

### Water ripples, glint and sky reflection

On water surface detail draws moving ripples and a sun glint instead (`modern_detail`).
Water is the ocean, plus any terrain or prop facet within about 18 degrees of level (`abs(normal.y) > 0.95`) whose unlit palette colour is in the blue family (`water_colour`: blue over red by more than 0.08 and not under green), so rivers and lakes take it; a blue flat roof would too, though none showed in a sample of 17 frames across the seven reference films.
The ripples are three octaves of the same noise as a height field over the world's x and z, cells of 11 m, 4 m and 1.5 m, each drifting in its own direction at 0.4 to 1 m a second; each octave fades out by cell size as the ground materials do, and their slope tilts the water's normal.
A ripple facing the eye brightens the water and one facing away darkens it, by about 3% RMS at `DETAIL_SCALE` 2, past 11% at about 1 water point in 1,000 (a numpy sample of the shader's noise), scaled by one minus the fog mix.
They move with the film tick (`ModernUniform::detail[2]`, 50 a second, `[I4]`), not the wall clock, so a tick renders the same page every time, in `-o` stills and `--video` frames alike, and interactive playback's fractional ticks move them smoothly.
All water also mixes toward the sky colour along the rippled reflection (`modern_sky_ray`), by Schlick Fresnel up to `WATER_REFLECT` (0.8) times one minus the fog mix, so it lightens toward the horizon; a reflection below the horizon is lifted just above it.
The glint is a Blinn-Phong highlight at half strength on the rippled normal at half its slope (`GLINT_SLOPE`), mixed toward the sun colour (index 239) before the fog mix, so it fades only by the fog; the ripples break it into a streak.
The sun it reflects stands on the camera's heading at 15 degrees up (`ModernUniform::GLINT_SUN_ELEVATION_DEGREES`, `GLINT_ON_HEADING`), not at the film's sun: in `CTRY.FLM`, `INTRO.FLM` and `LOCATION.FLM` variable 13 is `0x002D` (`LOCATION` sets 0 between ticks 1415 and 1779), whose sun stands within about a quarter of a degree of the zenith, so its mirror glint lies under the eye and never shows in a level view.
The streak therefore lies on the camera's heading, about 15 degrees below the horizon, and shows wherever the view takes in the water there; it moves with the camera's heading as the view turns, so a steeply pitched view looks past it.
