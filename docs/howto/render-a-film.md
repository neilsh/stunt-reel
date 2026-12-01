# Render a film in the native engine

## Watch it

```bash
cargo run -p stunt-cli -- "<data root>/corpus/stisldem/VAULT/CTRY.FLM" --all "<data root>/corpus/stisldem/VAULT/CTRY.ALL" \
    --sidata "<data root>/corpus/siarchive/Developer/FreeFlight/SIDATA"
```

Opens the interactive presentation (Space pauses, C toggles authored/free camera, WASD/QE fly the free camera, Esc exits).
Interactive playback follows the authored 50 Hz timeline and interpolates between slices.
`--help` lists the headless flags, `--tick-range <A..=B>` (0-based, inclusive 50 Hz ticks), `--at-ticks`, and the `parity` subcommand.

`ANCHORPT.DAT`, `MAP.BIN`, and `SCENERY.scn` are searched for in `--sidata <dir>` first, then the archive's directory, its parent and grandparent, then `sidata/` or `SIDATA/` inside the parent (filename case ignored); the demo's `corpus/siarchive/Developer/FreeFlight/SIDATA` needs an explicit `--sidata`.

## Watch it lit and fogged

```bash
stuntreel --look modern <film and flags as above>
stuntreel --look modern --headless <film and flags as above> --video film.mp4
stuntreel --look modern --headless <film and flags as above> -o still.png
stuntreel --look modern --grade --vignette <film and flags as above>
stuntreel --look modern --detail <film and flags as above>
stuntreel --look modern --no-antialias <film and flags as above>
stuntreel --look modern --bloom <film and flags as above>
```

`--look modern` lights the film in RGB against its sun, with a sky fill, and fogs distance toward the horizon sky, through pipelines and shader entry points beside the parity ones; `--look mode13h` is the default.
The modern and diagnostic looks draw every vertex where it projects, so on a large page an edge moves a page pixel at a time, where the Mode 13h look moves each vertex to the 320x200 pixel `PLAYONE` puts it on (`ModernUniform::raster` in `camera.rs`, `unsnapped` in `mode13h.wgsl`); lines, outlines, a block's square and the back-face test's one-pixel threshold keep their Mode 13h sizes as a style.
The fog is measured to the point each pixel shows on its facet's plane (`modern_surface_point` in `mode13h.wgsl`); a pre-shaded polygon, an `OP_PERFDISK` or `OP_SPHERE` disc, a shadow and a facet-less line take the interpolated position.
A facet takes `min(SUN * lambert + fill, 1)` per channel of its palette colour at full brightness: the fill is a hemisphere term, brighter facing up than facing down and tinted toward the sky, so a wall turned from the sun keeps about four fifths of its colour where it once fell to half (`ModernUniform::SUN`, `FILL_UP`, `FILL_DOWN` and `FILL_TINT` in `camera.rs`).
A Gouraud ramp (`GVPOLY`) is smooth: the fragment blends the palette entries either side of its fractional index where Mode 13h steps by whole entries; a flat polygon is one index and stays a single colour, faceted from its neighbours.
Polygons whose colour already carries `OP_SHADES` light keep their palette colour, ramp smoothed, with no sun and no fill, so nothing is lit twice, and so do `OP_PERFDISK` discs and facet-less lines, which have no normal to light; the letterbox is the Mode 13h look's.
An `OP_SPHERE`, such as a tree crown, is a round disc at the page's resolution, not the Mode 13h look's disc of 320x200 pixels: it is centred on the sphere's projected centre, at the projected radius unfloored, so it grows smoothly as it nears, and it is lit as a sphere seen along the view axis, its top brighter under a high sun (`modern_disc` and `modern_light_normal` in `mode13h.wgsl`); a sphere of a pre-shaded colour and a sphere's shadow keep their flat colour.
An actor's shadow keeps `PLAYONE`'s shape and place, its shape flattened onto the ground under it ([`hero-shadow.md`](../../research/parity/hero-shadow.md)), but where the Mode 13h look fills it in index 0, black, the modern look darkens what is under it to half (`SHADOW_DARKEN` in `shadow.wgsl`), with a soft edge that goes from 10% to 90% of the change over 1 to 2 Mode 13h pixels (1.89 at 320x240 and 1.69 at 1280x960 in `modern_shadow.rs`'s GPU test).
The main pass writes a shadow to the planes alone, so the index, layer and shape planes hold it as a Mode 13h page does; a mask pass then draws the frame's shadows into one mask against the main pass's depth, so overlapping shadow polygons, of one actor or of two, darken once, and a body that hides its shadow keeps its colour; two passes over the box round the shadows filter the mask with a tent of taps half a Mode 13h pixel apart, along x then along y, the second multiplying the colour after the grade and vignette and before the antialiasing pass (`renderer/shadow.rs`).
The mask also marks the pixels of each actor that casts a shadow, which no shadow darkens, and under them the filter reads the shadow's whole footprint, hidden or not, so a plane standing on its shadow keeps its wheels' colour, with no lit fringe in the shadow round them.
Anything else beside a visible part of a shadow, such as a prop, a sprite or an actor that casts none, can still take about 1 to 2 Mode 13h pixels of the filtered darkening, and so can the outlines the main pass strokes over a shadow.
The mask carries the share of the shadow the fog leaves, so a far shadow fades with its ground, and a frame with no shadow runs none of these passes.
The sky is a smooth gradient, not the Mode 13h look's bands: each pixel's view ray is placed on `PLAYONE`'s band edges (edge `j` is the point `1024 j` out and `2048 - 128 j` up, so a ray's elevation gives a continuous `j`) and takes the blend of palette entries `224 + j`, the zenith colour straight up.
At and below the horizon (edge 14's elevation, about 1 degree up) and in an orthographic view it is the horizon colour, index 238, the colour distance fogs to, so fog and sky meet with no seam, a low sun's glow included; PLAYONE's `0xD0` ground fill is not drawn.
The gradient follows the view's elevation, so it matches the bands on the view's centre column and differs from their straight edges under pitch.
The sun is a soft glow toward its colour (index 239) rather than the hard disc: strongest, 0.9 of the way to the sun colour, within 1 degree of the sun and gone beyond 5, and it tints only the sky above the horizon (`ModernUniform::GLOW_INNER_DEGREES`, `GLOW_OUTER_DEGREES`, `GLOW`).
The sky entry points are `fs_sky_modern` and `fs_sky_modern_plane` in the modern section of `mode13h.wgsl`; the plane still holds the Mode 13h sky's index, so picking and the layer plane are unchanged.
Three finishes sit on top, `--grade`, `--vignette` and `--bloom`, each its own flag, off by default and refused without `--look modern`; with all three off the page is byte-identical to one rendered without them (with `--no-antialias`, or before the antialiasing pass below).
`--detail`, a third flag with the same rules, is not a finish but a surface detail, described below.
`--grade` raises saturation and contrast about mid-grey a little and warms the colour a touch, in the target's sRGB values (`ModernUniform::GRADE_SATURATION` 1.10, `GRADE_CONTRAST` 1.05, `GRADE_WARM` 0.010, added to red, 0.35 of it to green, taken from blue).
`--vignette` darkens toward the corners by `1 - VIGNETTE * smoothstep(VIGNETTE_START, VIGNETTE_END, r)`, `r` the distance from the centre of the rectangle the scene is drawn into (the 4:3 frame, or its top `--viewport-rows` rows headless) over its half-diagonal; `VIGNETTE` is 0.25, from 0.5 to 1.0 (`ModernUniform`).
Both are applied to every modern fragment, the sky included, in `modern_finish` in the modern section of `mode13h.wgsl`; the letterbox bars are neither graded nor vignetted, and the planes are unchanged.
`--detail` gives the ground a grain: a brightness multiplier on the lit base, applied before the fog mix, so distance fades it.
It takes the terrain layer and a prop facet turned within about 18 degrees of straight up (`abs(normal.y) > 0.95`), which includes roofs and flat-topped props, and scales by the base colour's greenness (`smoothstep(0.04, 0.12, g - max(r, b))`) and by one minus the fog mix, so grass and fields get it and grey slopes, runways, roads and fogged ground stay clean.
The grain is two octaves of hashed value noise over the world's x and z, cells of 2 m and 9 m, up to 5% of the colour times `ModernUniform::DETAIL_SCALE` (2.0, so up to 10%); each octave fades out where its cells are under about 2 px, so far ground does not shimmer.
It is keyed on the ground point the pixel shows (`modern_surface_point` in `mode13h.wgsl` intersects the pixel's ray with the facet's plane), not the interpolated vertex position; so the grain pattern stays fixed to the terrain as the camera moves; its strength still varies with distance and fog, and the GPU test sees the same ground point from two camera positions 20 m apart along one view ray agree within 1.5%.
The ground grain is static.
On the ocean `--detail` draws moving ripples and a sun glint instead (`modern_detail`).
The ripples are three octaves of the same noise as a height field over the world's x and z, cells of 11 m, 4 m and 1.5 m, each drifting in its own direction at 0.4 to 1 m a second; each octave fades out by cell size as the grain does, and their slope tilts the water's normal.
A ripple facing the eye brightens the water and one facing away darkens it, by about 3% RMS at `DETAIL_SCALE` 2, past 11% at about 1 water point in 1,000 (a numpy sample of the shader's noise), scaled by one minus the fog mix.
They move with the film tick (`ModernUniform::detail[2]`, 50 a second, `[I4]`), not the wall clock, so a tick renders the same page every time, in `-o` stills and `--video` frames alike, and interactive playback's fractional ticks move them smoothly.
The glint is a Blinn-Phong highlight on the rippled normal, mixed toward the sun colour (index 239) before the fog mix, so it fades only by the fog; the ripples break it into a streak.
The sun it reflects stands on the camera's heading at 15 degrees up (`ModernUniform::GLINT_SUN_ELEVATION_DEGREES`, `GLINT_ON_HEADING`), not at the film's sun: in `CTRY.FLM`, `INTRO.FLM` and `LOCATION.FLM` variable 13 is `0x002D` (`LOCATION` sets 0 between ticks 1415 and 1779), whose sun stands within about a quarter of a degree of the zenith, so its mirror glint lies under the eye and never shows in a level view.
The streak therefore lies on the camera's heading, about 15 degrees below the horizon, and shows wherever the view takes in the water there; it moves with the camera's heading as the view turns, so a steeply pitched view looks past it.
The sky, actors and the planes are unchanged, and with it off the page is byte-identical to one rendered without the flag.
`--detail` adds nothing to walls.
It is a viewer: `--out-dir` refuses it, since the render store holds Mode 13h renders that are scored, and `stuntreel shape-views` stays on the Mode 13h look.

The modern look smooths polygon edges by default with an FXAA pass over the finished colour, after the grade, vignette and grain (FXAA 3.11 quality preset 12 at its published defaults, over Rec. 709 luma, in `post.wgsl`).
It reads only the view rectangle, so the bars, the rows below `--viewport-rows` and the credits, painted after it, are untouched, and so are the planes; thin lines and outlines soften a little, and an edge whose luma contrast is under a sixth of its brighter side's luma, or under 1/12 in all, is left as it is, so two colours of similar brightness keep a hard edge.
`--no-antialias` turns it off: without `--bloom` either, no post pass is built and the scene is drawn straight into the page; the other looks refuse it.

`--bloom` lets the sun's glow and near-white surfaces bleed light past their edges, in the same post pass chain (`renderer/post.rs`, `post.wgsl`).
A bright pass takes the finished colour, graded, with the vignette undone so a bright corner still blooms, weighted by `smoothstep` of its Rec. 709 luma from `BLOOM_THRESHOLD_LOW` (0.86) to `BLOOM_THRESHOLD_HIGH` (0.90): the sky gradient and the horizon grey that distance fogs to (index 238, about 0.82) take nothing, the sun glow's core and palette whites such as entries 60 to 63 take nearly all.
It is blurred by the dual-filter chain of Jimenez (SIGGRAPH 2014): 13-tap downsamples, each level half the last, until a level is at most `BLOOM_LEVEL_ROWS` (32) rows tall, then tent upsamples summed back up, so on a page over 64 rows tall the halo is roughly the same share of the picture, within a factor of two, at any size.
The sum, times `BLOOM_INTENSITY` (0.5) over the number of levels and vignetted like the rest, is added to each pixel after FXAA.
A pixel the halo does not reach gains exactly 0 and is byte-identical to the page without `--bloom`, with FXAA on or off; the bars, the rows below `--viewport-rows` and the planes are untouched, and with `--bloom` off no bloom pass is built.

## See what each pixel is

```bash
stuntreel --look diagnostic <film and flags as above>
stuntreel --look diagnostic --headless <film and flags as above> --video film.mp4
stuntreel --look diagnostic --headless <film and flags as above> -o still.png
```

`--look diagnostic` colours each object by what it is, outlines it and lays a world grid over the ground, to read which object a pixel belongs to and which draws over which.
It has no lighting, fog, grade or vignette, so `--grade` and `--vignette` stay modern-only; like `--look modern` it is a viewer, and `--out-dir` refuses it.
Each filled object's colour (not the overlay, a shadow or an outline) is its base colour times a facing factor, `0.55 + 0.45 * abs(normal . view)`, which keeps it reading as solid; a fragment with no facet normal (pre-shaded, disc, a line with no facet) takes `0.45 + 0.75 * luma` of its palette colour at full brightness, at most 1.2.
`hue(k)` is HSV with hue `fract(k * 0.618034)`, saturation 0.6 and value 1.

| Pixel | Colour |
|---|---|
| Sky | flat near-black `#101018` |
| Ocean | blue `(40, 70, 140)` times facing, with the grid |
| Terrain | grey `(110, 120, 110)` times facing, with the grid |
| Prop | `hue(shape word)` times facing: the same shape is the same colour wherever it stands; a world prop's shape comes from its prop run |
| Flat world prop (ground-like: scenery class prop, normal within about 18 degrees of vertical, not a decal) | its hue mixed 65% toward the terrain grey, with the grid, so a ground drawn as one large prop does not shout |
| Actor or sprite | `hue(layer)` times facing: an actor's shape word is 0 in the stored planes, so its colour is keyed by its layer, `LAYER_FIRST_ACTOR + n` |
| Overlay and credits | white |
| Decal tie (a decal and the polygon it lies on, `SodVertex::decal_tie`) | its object's colour, every other 4-pixel diagonal screen stripe mixed 35% toward white |
| Shadow | 0.2 of its actor's colour with a 1-pixel cross-hatch every 6 pixels mixed 30% toward it; a shadow is the actor's shape drawn again, so it shares the actor's layer |
| Outline | 0.25 of its object's colour: every per-frame shape's and world prop's polygon edges (terrain has no edge list, hence the grid) |

The grid is in world x and z: a minor line every 100 m (25% toward `(170, 200, 255)`) and a major line every 1000 m (another 50% on top), each about one pixel wide and faded out where a cell is a few pixels across.
The world defines no terrain cell size, so the spacings are fixed.
The entry points are `vs_diagnostic`, `vs_diagnostic_edge`, `fs_diagnostic`, `fs_sky_diagnostic` and their `_plane` variants in the diagnostic section of `mode13h.wgsl`; the plane variants write the Mode 13h index, layer and shape word, so a diagnostic page's planes are a Mode 13h page's but where an edge, drawn unsnapped, lies within about a Mode 13h pixel of the snapped one.

Labels name the largest objects in view, in white with a black shadow: two lines, the prop's name over `ARCHIVE #N` (`FOKKER DR.1` over `PLANES #3`), where `N` is the prop's region in its archive (`research/formats/res.md` section 3.1).
`--game` supplies names from the game's prop `RES` files; a run with `--all`, a scenery shape (`SCENERY2 #157`) and a prop with no name string get the one `ARCHIVE #N` line.
A label takes the film's `PFONT.BIN` (found as the credits font is, or `--font`); with none, `stuntreel` warns and draws no labels.
At most 12 labels are drawn, one per shape on its largest object, actors first, then the larger objects; an object under 12 pixels across, one whose bounding sphere holds the eye or is taller than the view, and one whose centre is outside the view get none.
A label sits above its object, else below, else over it, and never overlaps another; with `--viewport-rows` it is laid out within the view's rows (`rows * 200 / <frame height>` Mode 13h rows, as the credits are), so its glyph rows stay whole.
The size is that of the object's bounding sphere about its origin, so a label can sit high of a shape whose origin is off its middle, and an object hidden behind another is labelled regardless.
`--no-labels` drops them (any other look refuses it); a labelled page's index, layer and shape planes still equal a Mode 13h render's, and the other looks draw no label.
The overlay is `labels.wgsl`, drawn after the scene with an empty write mask on the plane target.

## Render at 2× or 4×

```bash
stuntreel --look modern --headless <film and flags as above> --width 640 --height 480 -o still.png
stuntreel --look modern --headless <film and flags as above> --width 1280 --height 960 -o still.png
```

`--width` and `--height` set a headless render's page: 640x480 is 2× the 320x240 page and 1280x960 is 4×.
A page of another shape draws the scene into its largest centred 4:3 frame and leaves its bars at the clear colour (the window paints its bars black): 1920x1080 draws a 1440x1080 frame between 240-column bars.
A 16:10 page, such as 320x200 or 640x400, is the Mode 13h raster that a 4:3 display stretches by 1.2 (`[I6]`), so it fills the page, as the parity loop's 320x200 renders do.
The credits and labels stay inside the frame.
`--viewport-rows` counts the frame's rows, so PLAYONE's view, 185 of its 200 rows, is `185 * <frame height> / 200` page rows, where the frame's height is `--height` on any page not taller than 4:3: 222 at 320x240, 444 at 640x480 and 888 at 1280x960.
The same flags work with `--look mode13h` and `--look diagnostic`.
The modern look's polygon edges are smoothed at every size by its antialiasing pass, unless `--no-antialias`; the Mode 13h and diagnostic looks stay hard-edged.

Some parts do not gain detail at 2× and 4×:

- The Mode 13h sun disc and sky band edges are drawn on the 320x200 raster, as the original's are; the modern sky is smooth at any size.
- The Mode 13h look draws an `OP_SPHERE` as `0xCF39`'s disc of 320x200 pixels; the modern look's is round at any size, about the same place.
- The diagnostic labels are the game font on a 320x200 image stretched over the view, so they read the same at any size.

## Sample it at an interval

```bash
# Capture one frame every 25 ticks (0.5 s) across the full 1,342-tick film
cargo run -p stunt-cli -- --headless "<data root>/corpus/stisldem/VAULT/CTRY.FLM" \
    --all "<data root>/corpus/stisldem/VAULT/CTRY.ALL" --tick-range 0..=1342 --frame-step 25 \
    --sidata "<data root>/corpus/siarchive/Developer/FreeFlight/SIDATA" --out-dir build/parity/ours/ctry_sparse
```

`--tick-range A..=B` takes 0-based, inclusive 50 Hz ticks, `0..=1342` by default (the old `--frames A..B` is now an error; it rendered ticks A-1 through B-2); `--frame-step <N>` renders every Nth tick into the render store, keyed by 0-based tick.
`--sample-count <N>` writes `sample_0001.png`… (1-based sample index) instead; those are not parity inputs.
A render for scoring, and the store's files, are [Score a render change, § 4](score-a-render-change.md#4-render-by-hand).

## Render one film on several cores

```bash
stuntreel --headless <film and flags as above> --software-only --out-dir DIR --workers 4
```

`--workers N` splits a whole-tick `--out-dir` render across N child processes of `stuntreel`, each drawing a run of whole film seconds with `LP_NUM_THREADS=1`, then joins their stores into `DIR`, byte for byte the store a 1-worker render writes (checked at 2 and 4 workers on the seven reference films), and on success removes the workers' stores from `DIR/workers/`.
A failed worker stops the others and leaves their stores there for inspection, with no `render.json` in `DIR`.
It needs `--out-dir` and refuses `--video`, `--sample-count` and `-o`.
Lavapipe draws a device on one thread, so this is how one film uses more than one core; each worker holds its own copy of the world.
A `LOCATION` worker peaked at about 953 MiB (0.93 GiB) on Linux lavapipe before #1093 removed the world's device buffers ([lavapipe render workers, § 2](../../research/parity/lavapipe-render-workers.md#2-multi-vkdevice-in-process-versus-child-processes)); since then a `LOCATION` render of ticks 12-120 peaks at about 740 MiB on Windows lavapipe, and Linux has not been remeasured ([§ 3](../../research/parity/lavapipe-render-workers.md#3-memory-per-worker)).
`mise run parity -- --workers N` passes it on, cutting N so the jobs' worker processes fit the cores and 0.93 GiB each.
`mise run parity` always starts the film with the most captured ticks first, whatever `--workers` is.

## Render chosen ticks beside their capture

`mise run frame -- --film intro --ticks 48,92,1009 [--crop x0,y0,x1,y1] [--scale N] [--no-build]` renders the listed ticks in one process and writes each beside its reference capture frame; a tick the capture holds no frame for is rendered, and its nearest captured ticks are printed instead of a picture; PNGs and the render store go to `build/scratch/frame/<film>/`.
`stuntreel --at-ticks T,T,... --out-dir DIR` is the underlying flag.

## Compare its looks in one video

`mise run composite-video -- --out ctry.mp4 [--film ctry] [--views capture,diagnostic,mode13h,modern] [--columns N] [--scale N] [--fps N] [--software-only] [--as-seen|--held]` renders a `references.toml` film once per look and lays each panel beside its reference capture in one labelled video, by default two by two for four views and in one row otherwise.
The capture holds each frame until the next, each starting at the render tick the scorer pairs it with (the first from tick 0), so the panels share one real-time clock; CTRY's capture, a frame about every 11 ticks, looks choppier than the renders.

With `--as-seen` (and `--video-dir DIR`, default the film's `captures-video/<slug>`) the capture panel is instead the film's full-rate video recording, at the frame rate its `meta.json` records (PLAYONE's 2190197/31250 Hz when it records none); `--fps` is ignored with `--as-seen`.
Each recorded frame shows, torn frames included, and each render panel shows the film tick that frame's `render_tick` names; a tick past a render's end shows its last frame.
`render_tick` comes from `derived.json` when one lies beside `meta.json` (a stale one is refused, not re-derived) and is derived in memory otherwise.
A recording whose frame count differs from its log's rows is refused.
The render panels are decoded from 50 Hz `--look` videos that the renderer encodes with x264.
With `--held`, the capture panel's rows 0..191 show the recording's `stream.mkv` picture through the palette at the displayed frame, and over a frame that `stream.json` lists as held (or that the stream lacks) it repeats the last finished picture, with the render panels at that picture's `render_tick`.
Before the first finished picture, the AVI frame shows as recorded.
It needs a recording made with `capture-video --stream` and encoded by `stream-encode`, and it is refused otherwise ([`video-capture.md`](../../research/playone-exe/video-capture.md)).
