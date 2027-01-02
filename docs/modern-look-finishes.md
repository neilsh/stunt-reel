# The modern look: shadows, finishes and detail

How the modern look shadows, smooths, grades and details a film; [The modern look](modern-look.md) covers its geometry, light and fog, [The modern look: sky, time of day and lamps](modern-look-sky.md) its sky, dawn, dusk and lamps, and [Render the modern look](howto/render-the-modern-look.md) its commands and flags.

## Shadows

An actor's shadow keeps `PLAYONE`'s shape and place, its shape flattened onto the ground under it ([`hero-shadow.md`](../research/parity/aircraft/hero-shadow.md)), but where the Mode 13h look fills it in index 0, black, the modern look darkens what is under it to half (`SHADOW_DARKEN` in `shadow.wgsl`), with a soft edge that goes from 10% to 90% of the change over 1 to 2 Mode 13h pixels (1.89 at 320x240 and 1.69 at 1280x960 in `modern_shadow.rs`'s GPU test).
The main pass writes a shadow to the planes alone, so the index, layer and shape planes hold it as a Mode 13h page does; a mask pass then draws the frame's shadows into one mask against the main pass's depth, so overlapping shadow polygons, of one actor or of two, darken once, and a body that hides its shadow keeps its colour; two passes over the box round the shadows filter the mask with a tent of taps half a Mode 13h pixel apart, along x then along y, the second multiplying the colour after the grade and vignette and before the antialiasing pass (`renderer/shadow.rs`).
The mask also marks the pixels of each actor that casts a shadow, which no shadow darkens, and under them the filter reads the shadow's whole footprint, hidden or not, so a plane standing on its shadow keeps its wheels' colour, with no lit fringe in the shadow round them.
Anything else beside a visible part of a shadow, such as a prop, a sprite or an actor that casts none, can still take about 1 to 2 Mode 13h pixels of the filtered darkening, and so can the outlines the main pass strokes over a shadow.
The mask carries the share of the shadow the fog leaves, so a far shadow fades with its ground, and a frame with no shadow runs none of these passes.

### Sun shadows

`--sun-shadows` casts shadows from the film's sun, the direction film variable 13 sets ([`light.md` § 1.4](../research/playone-exe/light.md#14-how-high-the-films-set-the-sun) lists how high the vault films set it), in place of the flat shadow above: the main pass still writes an actor's flat shadow to the planes, but the mask and filter passes do not run, so it darkens nothing.
Before each frame three square depth maps are drawn from the sun, each the power of two at or above four texels a page row, 1024 to 2048 texels across (1024 up to 256 rows, 2048 above and in a window), orthographic and reaching 30, 150 and 750 m either side of a centre half that far ahead of the camera, their texels fixed in the world so edges hold still as the camera moves (`SunShadows` in `camera/modern.rs`, `vs_sun_depth` in `mode13h.wgsl`).
A prop or actor without disc rims whose box lies outside a map is not drawn into it, and neither is an instanced prop; the world's streamed slices go into all three.
They hold what the frame draws: the world's base and decal slices in view, props and actors; lines, discs, spheres (so a tree's round crown), blocks, sprites and the flat shadows cast nothing, and neither does a hill outside the view.
A lit facet in a cast shadow keeps 0.6 of its light, scaled by how much the maps hide the point (a 3x3 filtered lookup in the nearest map that holds it, blended into the next over each map's outer fifth and faded out at the far map's edge) and faded in from a lambert of 0 to 0.25, so a facet turned from the sun draws as without the flag ([#3148](https://github.com/neilsh/stunt-reel/issues/3148)).
At dawn and dusk, whose light is not measured against level ground, a facet turned from the sun darkens to the same 0.6 share.
The lookup stands 2.5 texels off its facet, which keeps a facet from shadowing itself, and one lying closely under another face that the view culls.
A lit sphere's disc looks up the point each pixel shows on the sphere, not its centre, so a shadow's edge can cross a crown (`sphere_surface_point` in `mode13h.wgsl`).
An `OP_PERFDISK` disc not in a pre-shaded colour takes a cast shadow like any lit facet, so LOCATION's ground circle carries the stones' shadows; a pre-shaded disc has no facet and takes none.
A pre-shaded polygon (an actor's Gouraud polygon, a `SHADE*` fill), which its light, its baked colour or the game's shade already dims ([the pre-shaded rule](modern-look.md)), darkens further in a cast shadow, to the same 0.6 share about its facet, an actor's or a decal's outline included, and its highlight goes out there; at dawn and dusk a relit one with a facet also darkens, and loses highlight, where its lit normal turns from the sun; a fragment with neither a facet nor a face under it (a freestanding `ZLINETO` line, or a relit polygon with none) takes neither.
Under a sun below about 3 degrees the maps are not drawn and the flat shadows darken as without the flag.
On lavapipe at 1280x960 a frame of the prototype took about 30% longer with them on, over a `CTRY` and a `LOCATION` span.
_Source: [Why the owner found CTRY's plane and LOCATION's canyon odd](../work/2026-12/1478_modern-sun-shadows/journal.md#2026-12-02-why-the-owner-found-ctrys-plane-and-locations-canyon-odd)._

## Ambient occlusion

`--ambient-occlusion`, off by default, takes some of the sky fill from a facet where nearby geometry hides the sky from it: the foot of a wall, a corner, the ground under a parked plane or a mast (`renderer/occlusion.rs`, `fs_occlusion_search` in `mode13h.wgsl`, [#3153](https://github.com/neilsh/stunt-reel/issues/3153)).
Only the fill is scaled, by up to 0.6 less, so the sun's own light, lamps, lit windows, glowing faces and the sky keep their colour, and fog and haze fade the darkening with distance.
Ahead of the main pass, in images half the page's size each way, the opaque scene is drawn once more for its depth and facet normals, and a horizon search (Jimenez and others, "Practical Realtime Strategies for Accurate Indirect Occlusion", 2016) reads them in three directions, both ways, four steps each.
An occluder counts whole within 1.5 m and not at all beyond 3 m, so a plane 3 m or more up leaves no halo on the ground; the search reaches at most a fifth of the view's height, and fades out where 3 m is under 8 pixels down to none under 2.
A second pass averages the result over the 4x4 texels round each texel that lie on its own facet, which takes out the search's ordered pattern, and the main pass reads the four texels round each pixel that lie on the pixel's facet; nothing carries over between frames.
It runs at half size because at full size it cost about 8 to 11 ms a frame at 1920x1080 in Chrome on an RTX 4070 laptop.
At half size it still added 3.2 ms on `LOCATION` 2650..=2850 and 2.5 ms on `BOMB` 2600..=2800, over the 2 ms bar set for it; the owner chose on 2026-12-24 to ship it off by default at that cost.
A fragment with no facet (a disc, a sphere, a block, a `ZLINETO` line on no face) is left as it is, as are particles, smoke, rotors, sprites and a pre-shaded polygon with no paint ramp, which takes no fill; an actor's or a decal's outline takes its facet's value, and a [`ZLINETO` line on a face](modern-look.md#lighting-and-fog) its face's.
Lines, discs, spheres, blocks, sprites and the flat shadows occlude nothing.
The world's outlines, except decals', take none, so a ground polygon's one-pixel outline can show as a faint dashed line over a darkened wall's foot.
A parallel view takes no occlusion, and the web player has no control for it.

## Antialiasing

The modern look smooths polygon edges by default with an FXAA pass over the finished colour, after the grade and vignette (FXAA 3.11 quality preset 12 at its published defaults, over Rec. 709 luma, in `post.wgsl`).
It reads only the view rectangle, so the bars, the rows below `--viewport-rows` and the credits, painted after it, are untouched, and so are the planes; on a view of 555 rows or more, thin lines and outlines soften a little.
On a view of any size, an edge whose luma contrast is under a sixth of its brighter side's luma, or under 1/12 in all, is left as it is, so two colours of similar brightness keep a hard edge.
On a view under 555 rows (`SMALL_PAGE_ROWS`, three page pixels a row of `PLAYONE`'s 185-row view) it keeps one-pixel marks hard-edged: a pixel that stands out from both neighbours along x or along y by that contrast, lighter or darker, and the pixel beside such a mark across an edge, keep their colour, so a line, a dot or lettering is not blended away ([#3776](https://github.com/neilsh/stunt-reel/issues/3776)); the pixel past a line's end may still soften, and one-pixel specks on far buildings are kept too.
`--no-antialias` turns it off: with `--no-bloom`, `--no-cel` and `--no-lamp-lights` too, no post pass is built and the scene is drawn straight into the page; the other looks refuse it.

## Grade, vignette and bloom

Three finishes sit on top, grade, vignette and bloom, each on unless its `--no-` flag is given, the vignette only with `--no-cel`; with all three off the page is byte-identical to one rendered without them (with `--no-antialias`, or before the antialiasing pass).

The grade raises saturation and contrast about mid-grey a little and warms the colour a touch, in the target's sRGB values (`ModernUniform::GRADE_SATURATION` 1.10, `GRADE_CONTRAST` 1.05, `GRADE_WARM` 0.010, added to red, 0.35 of it to green, taken from blue).
The vignette darkens toward the corners by `1 - VIGNETTE * smoothstep(VIGNETTE_START, VIGNETTE_END, r)`, `r` the distance from the centre of the rectangle the scene is drawn into (the frame, or its top `--viewport-rows` rows headless) over its half-diagonal; `VIGNETTE` is 0.25, from 0.5 to 1.0 (`ModernUniform`).
Both are applied to every modern fragment, the sky included, in `modern_finish` in the modern section of `mode13h.wgsl`; any letterbox bars are neither graded nor vignetted, and the planes are unchanged.

Bloom lets bright light sources bleed light past their edges, in the same post pass chain as the antialiasing (`renderer/post.rs`, `post.wgsl`).
White paint does not bloom: the scene's alpha holds a mask of what gives light (`bloom_mask` in `mode13h.wgsl`), and the bright pass is multiplied by it.
The mask is set by the sun's glow (less where a cloud covers it), `OP_DOT` lamps and lamp blocks, night-lit faces (entries 213 and 214), lit window panes (a far wall whose panes blur together is marked whole), glowing open-model faces, what an actor draws in entries 216 to 218 ([lamps, exhausts and signs](modern-look-sky.md#time-of-day)), fire spheres and sparks, and the lamp glow ring.
A sprite, smoke cels included, raises it by its coverage and the threshold decides.
Paint, water and its glint, reflections, highlights, lamp-lit ground, clouds, smoke spheres and smoke discs set none.
A bright pass takes the finished colour, graded, with the vignette undone so a bright corner still blooms, weighted by `smoothstep` of its Rec. 709 luma from `BLOOM_THRESHOLD_LOW` (0.86) to `BLOOM_THRESHOLD_HIGH` (0.90): under the mask, the horizon grey that distance fogs to (index 238, about 0.82) takes nothing and the sun glow's core takes nearly all.
It is blurred by the dual-filter chain of Jimenez (SIGGRAPH 2014): 13-tap downsamples, the first level a quarter of the page (`BLOOM_FIRST_DIVISOR`, 4) and each later level half the last, until a level is at most `BLOOM_LEVEL_ROWS` (32) rows tall, then tent upsamples summed back up, so on a page over 128 rows tall the halo is roughly the same share of the picture, within a factor of two, at any size.
The sum, times `BLOOM_INTENSITY` (0.5) over the number of levels and vignetted like the rest, is added to each pixel after FXAA.
A pixel the halo does not reach gains exactly 0 and is byte-identical to the page with `--no-bloom`, with FXAA on or off; the bars, the rows below `--viewport-rows` and the planes are untouched, and with `--no-bloom` no bloom pass is built.

## Cel shading

The modern look has a faint cartoon finish by default.
`--no-cel`, or the web player's look `Modern, no cel shading`, leaves it out.
The sun's lambert moves 0.35 of the way toward three tones (none, 0.55 and 0.95, `CEL_BANDING` and `cel_lambert` in `mode13h.wgsl`), the sky fill's facing falls into three, a sphere's limb darkening into two, and the sun's highlight on a pre-shaded actor or a disc is a hard-edged spot (a sheen's and the water's glint stay soft).
The ground takes 0.7 of its material pattern (`CEL_GROUND`); water, windows and the other surface detail are as with `--no-cel`.
The vignette is drawn only without cel shading.
Ink lines come from the post pass (`post.wgsl`): where the depth's second difference is large, which is 0 across a flat face, a pixel loses up to 0.3 of its colour.
A silhouette inks the pixel on its far side and, fainter, the one on its near side, so over a step of more than 6% its line is two pixels wide up to 599 rows and wider in proportion above; a convex crease takes the fainter line.
The far side's line starts at a second difference of 3% of the depth and is solid at 8% (`INK_SILHOUETTE`).
The fainter one, at most 0.8 of it, starts at 6% and is solid at 12% (`INK_CREASE`, [#3789](https://github.com/neilsh/stunt-reel/issues/3789)): a fold inks only where its second difference, the drops on its two sides added, reaches that, so shallow convex creases take no line, and a silhouette over a step of 3% to 6% has its far side's line alone.
A strip up to 2 pixels wide on a view up to 599 rows (wider in proportion above), such as a post, a wire or the thin edge of a roof, with everything either side of it more than 3% further off along x or along y, takes no crease on that axis, which would darken the whole of it ([#3762](https://github.com/neilsh/stunt-reel/issues/3762)); its silhouette line still darkens what is beside it.
A ridge that drops that far within a pixel on both sides (on such a view) takes none either, so on such a view a ridge falling the same way on both sides takes no line at all.
On a view of 600 rows or more, a strip wider than that and under one and a half times it also loses part of its crease.
A line also needs two colours ([#3935](https://github.com/neilsh/stunt-reel/issues/3935)), as the original shows no edge between two surfaces of one colour, such as a ground tile and the floor under it: on each axis the pixel and the two neighbours the depth is read from are compared, and the line is absent where none differ by more than 0.03 in the channel that differs most and full from 0.08 (`INK_COLOURS`).
The colours compared are the drawn ones, after light, fog and surface detail, not palette entries.
This applies to every surface, so an object before something of its own colour has no outline there.
The pixel itself is one of the three, so a gap or a mark of another colour between two surfaces of one colour keeps its line.
The limits are absolute, so in a dark scene fewer pairs of colours are far enough apart.
The lines fade out between 350 m and 1,600 m.
A line darkens what is there, so a frame faded to black shows none.
Depth-tested actors' decals write their depth for the colour passes only behind them ([ADR 0080](adr/0080-decals-write-a-pushed-back-depth-before-the-decal-pass.md)), so under cel shading their depth, and that of a replaced prop's stand-in, is written once more at the decals after every pass that reads depth (`encode_ink_depth` in `scene_renderer.rs`), for the ink lines alone; without that, parts such as a plane's wings had no outline, or a second line inside their edge.
Painted actors' depth is laid in place before the colours ([ADR 0085](adr/0085-the-modern-look-paints-actors-in-the-games-order.md)), so this pass leaves them out.
Smoke and dust discs write no depth, so their opacity is drawn once more into a mask first (`encode_ink_depth`), and each line fades by the cover at the nearest of the surfaces it is read from: a line behind smoke is hidden as the scene is, and an object before smoke keeps its outline where their colours differ.
Smoke spheres write depth.
Sprites (smoke cels among them), blurred rotors and sparks do neither, so a line behind one can still show through it, where the drawn colours still differ.

## Surface detail

Surface detail, not a finish, has their rules: on by default, and with `--no-detail` the page is byte-identical to one without it.
The sky, actors and the planes are unchanged; of walls, only the upright prop faces that ask for windows change ([windows](#building-windows)).

### Ground materials

Surface detail gives the ground a material chosen by the lit base colour's family (`ground_material` in `mode13h.wgsl`), as a colour multiplier applied before the fog mix, so distance fades it.
It takes the terrain layer and a prop facet turned within about 18 degrees of straight up (`abs(normal.y) > 0.95`), which includes roofs and flat-topped props; water facets take the water detail instead (below).
A face whose `MaterialTable` slot names a ground kind (`GroundKind`) takes it instead of the colour's family: grass, sand and tarmac take the green, warm and grey patterns below whatever the colour, plain takes none, and water takes the water detail.
A face with a [sheen](#sheen) takes none of these.
`stunt-gen` recipes name kinds ([ground](open-models/README.md#ground)); the game's shapes, `.glb` pack models and every other open model name none.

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

Surface detail draws windows ([#1763](https://github.com/neilsh/stunt-reel/issues/1763)) only on faces whose material asks for them ([#2857](https://github.com/neilsh/stunt-reel/issues/2857), [ADR 0075](adr/0075-modern-look-windows-are-opt-in.md)): `WindowMode::Grid` or `WindowMode::Glass` on the face's `MaterialTable` slot (`modern_windows` and the `WINDOW_*` constants in `mode13h.wgsl`).
Only the `stunt-gen` building recipe asks, for buildings with a window colour, so the game's shapes, `.glb` pack models and every other open model draw none.
Its painted windows are glass, and so is the whole of a wall painted in the window colour.
A building whose triangle budget drops its painted windows asks for a grid on its walls instead, as does the plain box drawn when even that does not fit.
Windows are drawn on an upright scenery prop face alone, within about 6 degrees of vertical (`abs(normal.y) <= 0.1`).
Glass is one pane over the whole face.
A grid's panes lie on world-space cells 3.2 m wide and 3.6 m tall, starting one floor above world height 1 m, since a wall does not know where its building stands, so a grid leaves every wall below world height 4.6 m blank.
Each pane is a dark glass tint mixed with the sky reflected about the wall, varied per cell, and scaled by one minus the fog mix; where a cell spans under about 12 pixels the windows fade toward their mean colour, gone by about 3, so far walls do not shimmer.
At dusk, and under a film's own night sun, 40% of the cells, hashed, glow warm instead, and every pane takes half the fog's dimming ([Time of day](modern-look-sky.md#time-of-day)).
Glass shares the grid's cells for this, so a painted window that crosses a cell edge can light in part.
The windows are static, so a tick renders the same every time.

### Sheen

An open-model face can name a sheen, `Sheen::Metal`, `Glass` or `Paint` (glossy paint), on its `MaterialTable` slot ([#3152](https://github.com/neilsh/stunt-reel/issues/3152)); every other face is matt ([ground](open-models/README.md#sheen)).
It needs no surface detail, so `--no-detail` keeps it (`modern_sheen` and the `SHEEN*`, `GLASS_BODY`, `GLASS_NEUTRAL`, `METAL_NEUTRAL`, `PAINT_TINT` and `GLINT_WHITE` constants in `mode13h.wgsl`).
The face mixes toward the sky along its reflected ray, by Schlick's share from the head-on value at a right angle to the eye to the grazing one.
The reflection has the sky's time of day and clouds but no sun glow and no objects, and below the horizon it fades to 0.5 of the horizon colour at that time of day.

| Sheen | Head on | Grazing | Highlight | Exponent |
|---|---|---|---|---|
| Metal | 0.55 | 0.90 | 0.90 | 40 |
| Glass | 0.25 | 0.85 | 0.90 | 160 |
| Glossy paint | 0.08 | 0.60 | 0.30 | 60 |

Metal takes the reflection three quarters of the way to grey and tints it by its own colour, glass takes it three quarters of the way to grey too and mixes from 0.95 of its colour, and glossy paint lays the reflection over the paint without darkening it.
Glossy paint tints that reflection by its own colour in proportion to the paint's chroma, which takes green and blue out of what a blue-white sky adds to red paint; white and black paint reflect the sky's own colour.
The sun highlight is Blinn-Phong, in the sun's colour mixed toward white; it goes where the face turns from the sun, in a cast shadow under `--sun-shadows`, and as the sun drops to the horizon, and dims under a cloud.
A face with a sheen takes no ground pattern, never draws as water and takes no actor highlight of its own (`modern_specular`).
Fog and haze go over it.
A smooth or Gouraud face of an actor gets a moving glint; a flat face, and any face of placed scenery, which keeps no corner normals, glints as one pane.
Turning rotors ignore it.

### Water ripples, glint and sky reflection

On water surface detail draws moving ripples and a sun glint instead (`modern_detail`).
Water is the ocean, plus any terrain or prop facet within about 18 degrees of level (`abs(normal.y) > 0.95`) whose ground kind is water, or that names no kind and is drawn in a water entry (`water_index`), so rivers and lakes take it, unless the face has a [sheen](#sheen).
A blue flat roof that names no kind takes it too, though none showed in a sample of 17 frames across the seven reference films.
A water entry is one of the deep-blue ramp 136-143, or an entry from 200 whose unlit colour is in the blue family (`water_colour`: blue over red by more than 0.08 and not under green), as the sky-water ramp from 208 is.
Entries below 200 are judged by index because the open-model island's palette gives every grey a blue cast: by colour, its roads and asphalt (which snap to the slate greys, 144-159) drew as water (#2469).
A game actor shape with no pre-shaded vertices whose non-line filled vertices are all index 208 or 136–143 (with at least one 208) is shaded as the ocean plane in frames that have a world under a perspective camera when the eye is above the ocean and the ray points down, and is depth-laid on the ocean plane on the painted path so it blends into the sea without a block edge ([#3790](https://github.com/neilsh/stunt-reel/issues/3790)).
The ripples are three octaves of the same noise as a height field over the world's x and z, cells of 11 m, 4 m and 1.5 m, each drifting in its own direction at 0.4 to 1 m a second; each octave fades out by cell size as the ground materials do, and their slope tilts the water's normal.
A ripple facing the eye brightens the water and one facing away darkens it, by about 3% RMS at `DETAIL_SCALE` 2, past 11% at about 1 water point in 1,000 (a numpy sample of the shader's noise), scaled by one minus the fog mix.
They move with the film tick (`ModernUniform::detail[2]`, 50 a second, `[I4]`), not the wall clock, so a tick renders the same page every time, in `-o` stills and `--video` frames alike, and interactive playback's fractional ticks move them smoothly.
All water also mixes toward the sky colour along the rippled reflection (`modern_sky_ray`), by Schlick Fresnel up to `WATER_REFLECT` (0.8) times one minus the fog mix, so it lightens toward the horizon until the fog takes the ocean to the [far sea](modern-look.md#lighting-and-fog); a reflection below the horizon is lifted just above it.
The glint is a Blinn-Phong highlight at half strength on the rippled normal at half its slope (`GLINT_SLOPE`), mixed toward the sun colour (index 239) before the fog mix, so it fades only by the fog; the ripples break it into a streak.
The sun it reflects stands on the camera's heading at 15 degrees up (`ModernUniform::GLINT_SUN_ELEVATION_DEGREES`, `GLINT_ON_HEADING`), not at the film's sun: in `CTRY.FLM`, `INTRO.FLM` and early `LOCATION.FLM` variable 13 is `0x002D` or 0 (`LOCATION` raises it from tick 6166), whose sun stands within about a quarter of a degree of the zenith, so its mirror glint lies under the eye and never shows in a level view.
The streak therefore lies on the camera's heading, about 15 degrees below the horizon, and shows wherever the view takes in the water there; it moves with the camera's heading as the view turns, so a steeply pitched view looks past it.
