# The modern look

How `--look modern` draws a film, part by part; [Render the modern look](howto/render-the-modern-look.md) gives the commands and flags.
The finishes, shadows and surface detail are in [The modern look: shadows, finishes and detail](modern-look-finishes.md), and particle explosions and smoke columns in [The modern look: particles](modern-look-particles.md).

## Geometry

The modern and diagnostic looks draw every vertex where it projects, so on a large page an edge moves a page pixel at a time, where the Mode 13h look moves each vertex to the 320x200 pixel `PLAYONE` puts it on (`ModernUniform::raster` in `camera.rs`, `unsnapped` in `mode13h.wgsl`).
Lines, outlines, a block's size and the back-face test's one-pixel threshold keep their Mode 13h sizes as a style.
So a line is one Mode 13h pixel wide scaled to the page, never a hair on a large one, and FXAA smooths its edges ([`lines.rs`](../crates/stunt-render/tests/gpu/lines.rs)).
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
On a page or window wider than 4:3, other than a 16:10 page, they draw edge to edge with the view widened to match (Hor+): [Render at 2× or 4×](howto/render-a-film.md#render-at-2-or-4).

## Rotors and propellers

The game turns a rotor or propeller by film var 10 a tick, about 20 to 40 of 256 steps in the 250-tick spans measured on LOCATION's helicopter and TRAINTNL's and INTRO's propeller planes, so its arms jump about 28° to 56° a tick and strobe in a smooth clip; the modern look draws each one as a blur instead ([#2254](https://github.com/neilsh/stunt-reel/issues/2254)), and the Mode 13h and diagnostic looks keep the arms.
A spinner is a rigid set of an actor's triangles that a turn of bank word `0x14` moves: two decodes a few steps apart that lay the shape out alike give its axis, pivot and radius, with no per-shape table; a set reaching 5 cm or less from its axis is dropped, and a shape no tried pair lays out alike keeps its arms (`find_spinners` and `pose_spinners` in `scene/spinner.rs`).
Its triangles leave the actor's opaque draw and are drawn after everything opaque, depth-tested and writing no depth: a disc of the spinner's main colour, 0.3 opaque at full speed before a radial profile of up to 1.15 times that, denser at the hub and in a ring just inside the tips and fading to 0 at the rim, and the blades smeared back over their mean turn a tick, about 3° between copies (8 to 64 copies), the copies' opacities summing to 0.5 (`rotors.rs`; `vs_modern_rotor` and `rotor_disc_profile` in `mode13h.wgsl`).
Both are lit by the sun and fill on the face toward the eye, and fog and finish like the rest.
The speed is var 10's change averaged over the 16 ticks before the frame (reading low before tick 16), since INTRO holds var 10 still for 5 ticks at 3167; the blur fades in from the solid arms between 4 and 16 steps a tick.
A blade drawn as a screen-space line leaves the opaque draw but takes no smear, so only the disc shows it.

## Scenery detail

The scenery's `SP_1NODE`s draw a coarse stand-in, such as a city block of `OP_BLOCK` squares, beyond a split distance and their subtree's own models within it ([`lod.md`](../research/playone-exe/lod.md)).
The modern look multiplies each positive split distance by `--scenery-detail`, 32 by default, four times the community `si-8x` patch's factor ([`lod.md` § 4.6](../research/playone-exe/lod.md#46-what-the-modern-looks-detail-factor-reaches)), except as below; at the default lens a gate keeps its subtree to about twice its split distance in depth ([`lod.md` § 2](../research/playone-exe/lod.md#2-where-ds0x22a4-comes-from)), so BOMB's far-town blocks, split distance 100, draw their houses to about 6,400 m rather than as blocks ([#1738](https://github.com/neilsh/stunt-reel/issues/1738)); the Mode 13h and diagnostic looks keep `PLAYONE`'s (`scaled_split` and `place_props` in `world/scenery/mod.rs`).
A film's archive can lack a node's finer models (`BOMB.ALL` lacks its lighthouse's), so a node whose subtree has more of the shapes directly behind it missing from the archive than placed keeps `PLAYONE`'s split distance and its stand-in: BOMB's lighthouse keeps its stand-in, since `BOMB.ALL` lacks its finer models.
Rendering from the game's `RES` files (`--game`) treats every shape in them as placeable; that has not been rendered at 8 or 32.
Above 1, the factor reaches only to the fog's end: a node only the scaled split distance reaches keeps its finer models only if the camera path passes within 8,000 m plus half its extent (`MODERN_DETAIL_REACH`, pinned to `ModernUniform::FOG_END` by a test), since past that every pixel draws in the fog colour and the finer models could change only a silhouette against the sky ([#2458](https://github.com/neilsh/stunt-reel/issues/2458)).
On 120 stills (20 each of five films on open models and of `BOMB` with `BOMB.ALL`), 112 were unchanged and the rest differed in at most 346 horizon pixels at 640x480 ([`lod.md` § 4.6](../research/playone-exe/lod.md#46-what-the-modern-looks-detail-factor-reaches)).
On the whole BOMB film, 8 (the default before 32) drew 18% slower than 1 on lavapipe at 640x480 in a cloud session.

## Lighting and fog

A facet takes `min(SUN * lambert + fill, 1)` per channel of its palette colour at full brightness: the fill is a hemisphere term, brighter facing up than facing down and tinted toward the sky, so a wall turned from the sun keeps about four fifths of its colour where it once fell to half (`ModernUniform::SUN`, `FILL_UP`, `FILL_DOWN` and `FILL_TINT` in `camera.rs`).
A dawn or dusk [time of day](#time-of-day) changes the sun's direction, strength and colour and the fill's colour.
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
The colour maps of most Kenney kits the open-model tables map (`Textures/colormap.png`) are swatches of flat colour or a vertical gradient, so per-corner colour keeps them without a texture lookup.
A painted face, whose texture area spans at least a texel on both axes (Blocky Characters' faces and clothes), instead takes its texture's mean on every corner, flat (`sample_painted_face`); the diagnostic look keeps the facet normals.

Before the fog, distance takes an aerial haze ([#1759](https://github.com/neilsh/stunt-reel/issues/1759)): a mix toward a blue-grey (the horizon colour halfway to sky entry 228, warmer toward the sun) by `0.4 * (1 - exp(-max(d - 300 m, 0) / 2500 m))`, falling toward 60% of that with height above y = 0 by `exp(-height / 1200 m)`, and fading out as the fog takes over (`modern_atmosphere` and its `HAZE_*` constants in `mode13h.wgsl`).
Polygons, sprites and particles take it; sparks and shadow masks, which add light or scale it, take the fog's fade only.

An explosion lights what is round it ([#1715](https://github.com/neilsh/stunt-reel/issues/1715)): up to 8 `OP_ANIMATE` sprites a frame whose cels have fiery texels are each a point light at the sprite's centre, always on in the modern look and in no other.
Its strength is 1.5 times the cel's emissive share (each texel weighted by how fiery the sprite rule above counts it, its chroma from 0.15 to 0.45 or its luma from 0.75 to 0.90, over all the cel's texels, transparent ones included) and its colour the weighted mean of those texels at unit luma, both under the frame's palette, so the light swells and fades with the explosion's cels and with a palette fade, fire lights warm, and mid-grey smoke lights nothing.
It reaches 4 times the sprite's side, falling off as `(1 - (d / reach)^2)^2`, and a facet takes it by its lambert toward the light, times its unlit palette colour, on top of the sun and fill and past their cap, so a fireball can light a wall above its palette colour, up to white; a pre-shaded polygon takes it about its facet, and a shadow, a facet-less line and a sprite take none.
The 8 kept are the strongest for their distance from the eye, a tie to the earlier sprite, and they cast no shadow (`sprite_light.rs`, `sprite_light` in `mode13h.wgsl`).
With [particle explosions](modern-look-particles.md#explosions) an explosion's light comes from its fire instead, and its cels give none; `--explosions cels` keeps this cel light.

The fog is measured to the point each pixel shows on its facet's plane (`modern_surface_point` in `mode13h.wgsl`); a pre-shaded polygon, an `OP_PERFDISK` or `OP_SPHERE` disc, a shadow and a facet-less line take the interpolated position.

## Sky

The sky is a smooth gradient, not the Mode 13h look's bands: each pixel's view ray is placed on `PLAYONE`'s band edges (edge `j` is the point `1024 j` out and `2048 - 128 j` up, so a ray's elevation gives a continuous `j`) and takes the blend of palette entries `224 + j`, the zenith colour straight up.
At and below the horizon (edge 14's elevation, about 1 degree up) and in an orthographic view it is the horizon colour, index 238, the colour distance fogs to, so fog and sky meet with no seam (the haze fades out as the fog reaches it), a low sun's glow included; PLAYONE's `0xD0` ground fill is not drawn.
The gradient follows the view's elevation, so it matches the bands on the view's centre column and differs from their straight edges under pitch.
The sun is a soft glow toward its colour (index 239) rather than the hard disc: strongest, 0.9 of the way to the sun colour, within 1 degree of the sun and gone beyond 5 (12 at a dawn or dusk [time of day](#time-of-day)), and it tints only the sky above the horizon (`ModernUniform::GLOW_INNER_DEGREES`, `GLOW_OUTER_DEGREES`, `GLOW`).
The sky entry points are `fs_sky_modern` and `fs_sky_modern_plane` in the modern section of `mode13h.wgsl`; the plane still holds the Mode 13h sky's index, so picking and the layer plane are unchanged.

### Clouds

`--clouds` ([#1761](https://github.com/neilsh/stunt-reel/issues/1761)) adds a cumulus layer at 1,500 m (`ModernUniform::CLOUD_HEIGHT`) to every film alike, off by default; with it off the page is byte-identical to one rendered without the flag.
A sky ray meets the layer, and three octaves of value noise, the largest a 1,200 m cell (`CLOUD_CELL`), give the cover there; the layer drifts with the film tick, so a tick draws the same sky (`[I4]`).
A cloud is white on its sunward side and grey where thick, and fades into the horizon colour from 3 km out and away by 30 km, so the horizon stays the fog's colour; water's sky reflection takes the clouds too (`modern_clouds` in `mode13h.wgsl`).
Each facet point, lit or pre-shaded, looks up the same cover along the sun's direction and loses up to 30% of its colour under the thickest cloud (`CLOUD_SHADOW`, `modern_cloud_shadow`); flat shadows, lines and sprites take none.
A film's own `OP_PERFDISK` cloud puffs are drawn as before, beside the layer, and take no cloud shadow.

### Time of day

`--sun film|dawn|dusk` ([#2253](https://github.com/neilsh/stunt-reel/issues/2253)) sets the modern look's time of day; the default, `film`, keeps the film's own sun (variable 13).
`dawn` and `dusk` move the sun to 10 degrees up, toward `+x` at dawn and `-x` at dusk, keeping the film sun's `z` component, at strength 0.55, and colour it (pink-gold at dawn, orange at dusk); the sky fill is dimmer and bluer, the zenith deeper, and the horizon warm toward the sun's bearing, a tint the sky, the haze and the fog share so they still meet with no seam (`modern_tod_sky` in `mode13h.wgsl`).
The sun glow reaches 12 degrees and the grade's warm shift rises (`ModernUniform::with_sun_preset`); sun shadows and the clouds' shadows follow the moved sun; the water glint stays on the camera's heading (`GLINT_ON_HEADING`).
The palette and pre-shaded polygons keep the film's light, and the Mode 13h look is unchanged.
At dusk 40% of window panes, hashed per cell, glow warm, and the lamps' core and glow take 1.5 times their share of white, capped at white (`LIT_WINDOWS`, `DUSK_LAMPS`).
Under the film's own sun the same share of windows lights once its night term (`|variable 13| - 0x2000`) reaches `0x2000`, where `PLAYONE` turns its lights on; a film whose sun never gets there draws its windows as before `--sun` existed.
Neil picked these from prototype clips. _Source: [2026-12-10: prototype clips of three dusk looks and two dawn looks](../work/2026-12/2253_time-of-day/journal.md#2026-12-10-prototype-clips-of-three-dusk-looks-and-two-dawn-looks)

Faces in palette entries 213 and 214, which `PLAYONE` switches from greys to night lights at that night term ([palette fade § 3.1](../research/playone-exe/palette-fade.md#31-night-term-var-13)), glow as lights ([#2484](https://github.com/neilsh/stunt-reel/issues/2484), `modern_night_light`): each fades toward its night colour (amber for 213, white for 214) with a quarter of white mixed in, unshaded by the sun but still fogged and graded, by a share that rises smoothly from 0 at a night term of 0 to 1 at `0x2000` (smoothstep, `night_lights`), not `PLAYONE`'s step; `dusk` turns them fully on.
Under the film's own sun or `dawn`, a film whose night term stays 0 draws byte-identical to before this rule; LOCATION, whose night term reaches `0x160b` (variable 13 up to `0x360b`), draws them about three quarters lit there, where `PLAYONE` still shows grey.
Neil chose the smooth fade and the dusk lights on 2026-12-12. _Source: [#2484](https://github.com/neilsh/stunt-reel/issues/2484)_
