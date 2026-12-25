# The modern look

How `--look modern` draws a film, part by part; [Render the modern look](howto/render-the-modern-look.md) gives the commands and flags.
The finishes, shadows and surface detail are in [The modern look: shadows, finishes and detail](modern-look-finishes.md), and particle explosions and smoke columns in [The modern look: particles](modern-look-particles.md).
The sky, clouds, time of day and lamps are in [The modern look: sky, time of day and lamps](modern-look-sky.md).

## Geometry

The modern and diagnostic looks draw every vertex where it projects, so on a large page an edge moves a page pixel at a time, where the Mode 13h look moves each vertex to the 320x200 pixel `PLAYONE` puts it on (`ModernUniform::raster` in `camera.rs`, `unsnapped` in `mode13h.wgsl`).
Lines, outlines, a block's size and the back-face test's one-pixel threshold keep their Mode 13h sizes as a style.
So a line is one Mode 13h pixel wide scaled to the page, never a hair on a large one, and FXAA smooths its edges ([`lines.rs`](../crates/stunt-render/tests/gpu/lines.rs)).
The game's shapes are outlined on every filled polygon but a disc; terrain is not outlined in this look.
Our own models, as actors or placed props, and the open island's city and roads have no `PLAYONE` pixels to give back, so they keep an outline only where a part is at most 1.5 page pixels wide, where it would break up into dots without one, and never on a decal ([#3518](https://github.com/neilsh/stunt-reel/issues/3518)).
For a shape drawn per frame the width is that of each outlined edge's own triangle as it lands on the page (`wide_on_page` in `mode13h.wgsl`); for a placed prop it is that of the narrowest triangle at each corner, carried in bits 1 to 7 of `SodVertex::decal_tie` and foreshortened as that face is (`width_code` in `outline.rs`, `outline_width` and `is_dropped_outline` in `mode13h.wgsl`).
A kept line is still one Mode 13h column wide, so a distant wire or pole looks thicker than it is.
The renderer tells a shape of ours apart by its lack of a decode record, and a world prop by its run's `authored` flag or by lying in no run (`outlines_all` in `outline.rs`, `is_our_prop` in `mesh.rs`).
An `OP_BLOCK` (a distant stand-in, such as BOMB's far town) changes shape by its colour ([#1700](https://github.com/neilsh/stunt-reel/issues/1700)).
A block in a vivid colour (at full brightness, its brightest channel 0.9 or more and its HSV saturation 0.85 or more: the palette's pure hues, not its greys or sky blues) that is neither pre-shaded nor a shadow is a lamp: a round blob of radius `h + 1` Mode 13h pixels, `h` the parity square's half-side, whose centre takes white as an [`OP_DOT` lamp's](modern-look-sky.md#lamps) does but without the flicker, so with bloom on a bright one's core glows.
Any other block is a mass: the parity square with its corners rounded to half its half-side, its outer half Mode 13h pixel mixed up to 0.3 toward the horizon's colour on top of the distance fog (a wider or stronger rim reads as a pale frame on blocks a few pixels across) (`modern_outside_sphere`, `block_lamp_core`, `block_rim_fog` and the `BLOCK_*` constants in `mode13h.wgsl`).
An `OP_DOT` (a lamp, as on LAND's runway) is one exception: the modern look draws it as a round glowing disc, and at night a world or scenery lamp lays a pool of light ([Lamps](modern-look-sky.md#lamps)).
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
The modern look multiplies each positive split distance by `--scenery-detail`, 32 by default, 4x the community `si-8x` patch's ([`lod.md` § 4.6](../research/playone-exe/lod.md#46-what-the-modern-looks-detail-factor-reaches)), except as below; at the default lens a gate keeps its subtree to about twice its split distance in depth ([`lod.md` § 2](../research/playone-exe/lod.md#2-where-ds0x22a4-comes-from)), so BOMB's far-town blocks, split distance 100, draw their houses to about 6,400 m rather than as blocks ([#1738](https://github.com/neilsh/stunt-reel/issues/1738)); the Mode 13h and diagnostic looks keep `PLAYONE`'s (`scaled_split` and `place_props` in `world/scenery/mod.rs`).
A film's archive can lack a node's finer models, so a node whose subtree has more of the shapes directly behind it missing from the archive than placed keeps `PLAYONE`'s split distance and its stand-in, as BOMB's lighthouse does with `BOMB.ALL`.
Rendering the game's `RES` files (`--game`) treats all their shapes as placeable; that has not been rendered at 8 or 32.
Beyond the fog's end, 8,000 m plus half its extent from the camera path (`MODERN_DETAIL_REACH`, pinned to `ModernUniform::FOG_END`), a node keeps its stand-in unless `PLAYONE`'s own split distance reaches it: every pixel there draws in the fog colour, so the swap changes only fogged silhouettes against the sky, in 8 of 120 stills and at most 346 pixels at 640x480 ([#2458](https://github.com/neilsh/stunt-reel/issues/2458)).
On the whole BOMB film, 8 (the old default) drew 18% slower than 1 on lavapipe at 640x480 in the cloud.

## Lighting and fog

The default [cel shading](modern-look-finishes.md#cel-shading) leans this light toward flat tones; the rest of this section is the light under `--no-cel`.

A facet takes its palette colour at full brightness times its light, the sun by the facet's lambert plus a sky fill, capped at 1 per channel.
The fill is a hemisphere term, brighter facing up than facing down and tinted toward the sky.
The light is measured channel by channel against what level ground takes, so level ground takes its palette colour under a high sun, without the sky's tint, and walls and slopes turned from the sun take distinct shades below it; a slope facing the sun can still clip ([#3148](https://github.com/neilsh/stunt-reel/issues/3148); `modern_sun_fill` in `mode13h.wgsl`; `ModernUniform::SUN`, `FILL_UP`, `FILL_DOWN`, `FILL_TINT`, `LEVEL_LOW_SUN` and `LEVEL_SUN_GAIN` in `camera.rs`).
Level ground takes `0.92 + 0.4 * sin(elevation)` of its colour, at most all of it, so a film's low or set sun still dims the scene.
Under a sun nearly overhead a wall takes about three fifths of its colour.
A dawn or dusk [time of day](modern-look-sky.md#time-of-day) is not measured against level ground: it keeps its sun and fill as they stand.
A Gouraud ramp (`GVPOLY`) is smooth: the fragment blends the palette entries either side of a fractional index where Mode 13h steps by whole entries; a flat polygon is one index and stays a single colour, faceted from its neighbours.
The game's pre-shaded polygons are relit (below); other colours that already carry `OP_SHADES` light keep their palette colour, ramp smoothed, with no sun and no fill, and so do lines with no facet and no paint ramp, which have no normal to light; a letterbox, on a page taller than 4:3, is the Mode 13h look's.
Two things reach those too: an explosion's light (below), and an actor's Gouraud polygon in the grey/white ramp (palette 32–63) or the slate grey/steel group (144–159) also takes a highlight: Blinn–Phong against the sun about the `OP_SHADES` normals its corners were shaded by, interpolated across the polygon, in the sun's colour and capped at white, its outline along with it (`modern_specular` and its `SPECULAR_*` constants in `mode13h.wgsl`, [#1476](https://github.com/neilsh/stunt-reel/issues/1476)).
Scenery, other colours and flat polygons take no highlight, nor does a pixel whose interpolated normal is turned from the sun.
An open-model face with a [sheen](modern-look-finishes.md#sheen), flat or not, actor or scenery, takes a highlight of its own and a reflection of the sky instead.
An `OP_SPHERE`, such as a tree crown, is a round disc at the page's resolution, not the Mode 13h look's disc of 320x200 pixels: it is centred on the sphere's projected centre, at the projected radius unfloored, so it grows smoothly as it nears, and it is lit as a sphere seen along the view axis, its top brighter under a high sun, and darkened toward its limb, to three quarters of its light at the edge (`modern_disc`, `modern_light_normal` and `sphere_rim` in `mode13h.wgsl`); a sphere of a pre-shaded colour and a sphere's shadow keep their flat colour.
An `OP_PERFDISK` disc not in a pre-shaded colour is lit about its own plane ([#1701](https://github.com/neilsh/stunt-reel/issues/1701)).
A disc at least 8 m in radius (LOCATION's ground circle, `0x07C6`, or a cloud's puffs), or a disc drawn as scenery within 15 degrees of level and at least 2.5 m in radius, is lit as a flat facet.
Any other disc is an actor's, such as a wheel's tyre and hub: over its outer 12% of radius (wider where that is under a pixel and a half) its normal tilts outward and its light falls to 0.7 at the edge, so it reads as rounded, and it takes a Blinn–Phong sun highlight, weak and broad on a dark disc (luma under 0.2, a tyre) and stronger and tighter on any other (a hub); FXAA smooths its edge (`modern_perfdisk_light` and its `DISC_*` constants in `mode13h.wgsl`).
Under a high sun a wheel, which stands upright, takes little direct light, so it shows darker than its palette colour.

The game's pre-shaded polygons (`GVPOLY` planes and vehicles, `SHADE*` fills) are lit from the frame's sun, not from the light baked into them ([#3151](https://github.com/neilsh/stunt-reel/issues/3151)), under the film's own sun too.
Each filled one keeps its paint as a run of the palette, from its `base` to the highest step its shade reaches (31 or 15, two fewer for `SHADE*` on base `0x10`, ending at entry 255), and the pixel takes the entry 0.5 of the way along it plus the rest by its lambert, between two entries and never past the run's end (`modern_ramp_paint` in `mode13h.wgsl`).
The lambert is about the corner's authored normal, or the facet where there is none, and the sun and sky fill, clouds and explosions then light it like any facet, and the highlight as above, so the sun counts twice, once in the paint and once in the light.
Its outline is relit the same way.
A disc, sphere, block, line or dot in a pre-shaded colour, a scenery prop and an `open_model_plane` aircraft keep their baked colour.
Until then the blend between entries also ran past a run's end, so a fully lit corner took the next run's first colour.

An open model from a pack (Kenney's) draws in its own colours, not the palette index it snaps to in the Mode 13h look ([#1950](https://github.com/neilsh/stunt-reel/issues/1950)): each corner keeps its material colour times its texture at the corner's own texture point, given the hue and chroma of its nearest island anchor at its own lightness, a near-grey a cool blue-grey (`IslandPalette::recolour`), and its authored normal, unless a primitive of the model has none, when the whole model lights by its facets (`load_glb` in `prop_assets/glb.rs` fills `OpenModelMesh::corner_colours` and `corner_normals`; `push_fitted_mesh` copies them into `SodVertex::true_colour` and `smooth_normal`).
A `stunt-gen` recipe's corner colours take their anchor's hue the same way, except that a face wholly in the swatch `SIGNAL_ORANGE` or `SEA` keeps that colour (`snap_recipe_mesh` in `prop_assets/snap.rs`).
An actor's triangle interpolates its corner colours; a world prop, drawn in the terrain pass, takes its first corner's colour, as that pass has no interpolator left; both light by the interpolated corner normals, so a curved body shades smoothly.
Its outline keeps the palette colour, and its shadow its shadow colour.
The colour maps of most Kenney kits the open-model tables map (`Textures/colormap.png`) are swatches of flat colour or a vertical gradient, so per-corner colour keeps them without a texture lookup.
A painted face, whose texture area spans at least a texel on both axes (Blocky Characters' faces and clothes), instead takes its texture's mean on every corner, flat (`sample_painted_face`); the diagnostic look keeps the facet normals.
A film's night, brightness and saturation variables darken and grey a corner's own colour as they do the palette's scene entries (`film_tone` in `mode13h.wgsl`, [#3495](https://github.com/neilsh/stunt-reel/issues/3495)), so a fade darkens the model's paint with the picture.

Before the fog, distance takes an aerial haze ([#1759](https://github.com/neilsh/stunt-reel/issues/1759)): a mix toward a blue-grey (the horizon colour halfway to sky entry 228, warmer toward the sun) by `0.4 * (1 - exp(-max(d - 300 m, 0) / 2500 m))`, falling toward 60% of that with height above y = 0 by `exp(-height / 1200 m)`, and fading out as the fog takes over (`modern_atmosphere` and its `HAZE_*` constants in `mode13h.wgsl`).
Polygons, sprites and particles take it; sparks and shadow masks, which add light or scale it, take the fog's fade only.
A space backdrop takes neither haze nor fog, so a film's outer space stays black ([#3433](https://github.com/neilsh/stunt-reel/issues/3433)): an actor's shape at least 1,500 m long with at least 60% of its filled area black (palette index 0, 1 or 128), such as the 8.5 km black boxes some community films hang round a scene.
`is_space_backdrop` in `backdrop.rs` picks them when the renderer is made; the objects in front of one keep their haze and fog.

An explosion lights what is round it ([#1715](https://github.com/neilsh/stunt-reel/issues/1715)): up to 8 `OP_ANIMATE` sprites a frame whose cels have fiery texels are each a point light at the sprite's centre, always on in the modern look and in no other.
Its strength is 1.5 times the cel's emissive share (each texel weighted by how fiery the sprite rule above counts it, its chroma from 0.15 to 0.45 or its luma from 0.75 to 0.90, over all the cel's texels, transparent ones included) and its colour the weighted mean of those texels at unit luma, both under the frame's palette, so the light swells and fades with the explosion's cels and with a palette fade, fire lights warm, and mid-grey smoke lights nothing.
It reaches 4 times the sprite's side, falling off as `(1 - (d / reach)^2)^2`, and a facet takes it by its lambert toward the light, times its unlit palette colour, on top of the sun and fill and past their cap, so a fireball can light a wall above its palette colour, up to white; a pre-shaded polygon takes it about its facet (times its ramp paint, for a relit one), and a shadow, a line with no facet or paint ramp and a sprite take none.
The 8 kept are the strongest for their distance from the eye, a tie to the earlier sprite, and they cast no shadow (`sprite_light.rs`, `sprite_light` in `mode13h.wgsl`).
With [particle explosions](modern-look-particles.md#explosions) an explosion's light comes from its fire instead, and its cels give none; `--explosions cels` keeps this cel light.

The fog is measured to the point each pixel shows on its facet's plane (`modern_surface_point` in `mode13h.wgsl`); a pre-shaded polygon, an `OP_PERFDISK` or `OP_SPHERE` disc, a shadow and a facet-less line take the interpolated position.
