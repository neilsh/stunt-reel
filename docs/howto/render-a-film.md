# Render a film in the native engine

## Watch it

```bash
cargo run -p stunt-cli -- "<data root>/corpus/stisldem/VAULT/CTRY.FLM" --all "<data root>/corpus/stisldem/VAULT/CTRY.ALL" \
    --sidata "<data root>/corpus/siarchive/Developer/FreeFlight/SIDATA"
```

Opens the interactive presentation (Space pauses, M turns sound on and off, C toggles authored/free camera, WASD/QE fly the free camera, Esc exits).
Interactive playback follows the authored 50 Hz timeline and interpolates between slices.
`--help` lists the headless flags, `--tick-range <A..=B>` (0-based, inclusive 50 Hz ticks), `--at-ticks`, and the `parity` subcommand.

`ANCHORPT.DAT`, `MAP.BIN`, and `SCENERY.scn` are searched for in `--sidata <dir>` first, then the archive's directory, its parent and grandparent, then `sidata/` or `SIDATA/` inside the parent (filename case ignored); the demo's `corpus/siarchive/Developer/FreeFlight/SIDATA` needs an explicit `--sidata`.

## Hear it

Sound is off at start; `M` turns the film's effects and music on and off.
A `--video` export has them without `M` ([Export a film](export-a-film.md#video)).
A film's sounds are its `.ALL`'s; a film without one takes the stock sounds it cues from the `--game` tree's `RES/` (`MUSIC1.XMA`, `MUSIC2.XMA`, `COMMNSND.SMP`, `SNDFX1.SMP` and `SNDFX2.SMP`), and is silent without `--game`.
A cue on a user sound bank stays silent.
Music needs the game's instruments, `VDATA.BIN`, searched for as `PFONT.BIN` is: from `--sidata`, the archive, the `--game` tree and the film.
A PC-speaker effect (type 4) plays as a one-bit square wave at the cue's volume; CTRY's own `.ALL` has one besides its song.
On Linux the build needs the ALSA headers ([requirements](../development.md#requirements)); `cargo build -p stunt-cli --no-default-features` builds without sound and without them.

## Watch it on the island in `PLAYONE.EXE`

```bash
mise run public-assets -- fetch
cargo run -p stunt-cli -- "<data root>/playone-dist/VAULT/CTRY.FLM" --all "<data root>/playone-dist/VAULT/CTRY.ALL"
```

The playone-dist kit ([ADR 0067](../adr/0067-the-handbooks-free-player-kit-is-hosted-in-a-public-bucket.md)) holds no `SIDATA` files, so the world is built from the scenery tree and anchor table in its `PLAYONE.EXE`, found where the scenery files are searched for, and its credits font is the kit's `PFONT.BIN`.
The ground is the tree's own Ground polygons rather than `MAP.BIN`'s records.
`--player <PLAYONE.EXE>` names one explicitly, the unpatched or the Patch #3 build, and wins over the scenery files.
It can differ from the `SIDATA` island parity renders are built on; both draw patch 131 ([`anchorpt.md`](../../research/formats/auxiliary/anchorpt.md) section 3.2).

## Watch a film with no `.ALL` on the kit island

```bash
mise run public-assets -- fetch
cargo run -p stunt-cli -- "<data root>/corpus/siarchive/Films/FLMOnly/AIRWAR.FLM"
```

A film named with no `.ALL` beside it, no `--all`, `--game` or `--sod`, plays on the kit's island (its `PLAYONE.EXE` in `<data root>/playone-dist/`, `<data root>` being `STUNT_DATA_ROOT` or `stunt-reel.data` beside the checkout, or `--player`'s) with every shape drawn as an open model (issue #1928): a `data/open/props/` row's model or box, else its `data/open/shapes.csv` box in its colour family; a blank row (the `OP_TAP` hills) draws nothing.
The explosion shapes and `SMOKE.BIN` draw their sprites with cels made from Kenney's Smoke Particles pack (`assets/packs/kenney/smoke-particles/`) in place of the game's.
No `.ALL` is read.
`--force-open-models` plays a film that has its `.ALL` this way too, for comparison.
With that flag, name the `.ALL` (`--all`, or as an argument) and the film's custom shapes, those no `data/open/props/` or `data/open/shapes.csv` row names, draw from it in the open models' palette, while every other shape stays an open model (issue #3730).
Without the `.ALL`, a custom shape draws as a plain wireframe box, and `stuntreel` warns with up to four of their ids.
Without the kit, such a film plays as before, and `--open-models` plays it on the `features.toml` island.

## Watch it lit and fogged

```bash
stuntreel --look modern <film and flags as above>
```

`--look modern` lights the film in RGB against its sun, with a sky fill, fogs distance toward a smooth horizon sky, smooths polygon edges, and grades, blooms, adds surface detail and cel-shades faintly, each of which a `--no-` flag turns off; `--sun-shadows` adds to it.
[Render the modern look](render-the-modern-look.md) covers each flag, and [The modern look](../modern-look.md) each part.

## See what each pixel is

```bash
stuntreel --look diagnostic <film and flags as above>
stuntreel --look diagnostic --headless <film and flags as above> --video film.mp4
stuntreel --look diagnostic --headless <film and flags as above> -o still.png
```

`--look diagnostic` colours each object by what it is, outlines it and lays a world grid over the ground, to read which object a pixel belongs to and which draws over which.
It has no lighting, fog, grade or vignette, so `--no-grade` and `--no-vignette` stay modern-only; like `--look modern` it is a viewer, and `--out-dir` refuses it except with `--at-ticks`, which writes stills ([Render quick stills of a film](render-quick-stills.md)).
Each filled object's colour (not the overlay, a shadow or an outline) is its base colour times a facing factor, `0.55 + 0.45 * abs(normal . view)`, which keeps it reading as solid; a fragment with no facet normal (pre-shaded, disc, a line with no facet) takes `0.45 + 0.75 * luma` of its palette colour at full brightness, at most 1.2.
`hue(k)` is HSV with hue `fract(k * 0.618034)`, saturation 0.6 and value 1.

| Pixel | Colour |
|---|---|
| Sky | flat near-black `#101018` |
| Ocean | blue `(40, 70, 140)` times facing, with the grid |
| Terrain | grey `(110, 120, 110)` times facing, with the grid |
| Prop | `hue(shape word)` times facing: the same shape is the same colour wherever it stands; a world prop's shape comes from its prop run, whose word is the shape id plus one (0 marks no shape), so a world prop of 0x0672 is keyed and stored as 0x0673 |
| Flat world prop (ground-like: scenery class prop, normal within about 18 degrees of vertical, not a decal) | its hue mixed 65% toward the terrain grey, with the grid, so a ground drawn as one large prop does not shout |
| Actor or sprite | `hue(layer)` times facing: an actor's shape word is 0 in the stored planes, so its colour is keyed by its layer, `LAYER_FIRST_ACTOR + n` |
| Overlay and credits | white |
| Decal tie (a decal and the polygon it lies on, `SodVertex::decal_tie`) | its object's colour, every other 4-pixel diagonal screen stripe mixed 35% toward white |
| Shadow | 0.2 of its actor's colour with a 1-pixel cross-hatch every 6 pixels mixed 30% toward it; a shadow is the actor's shape drawn again, so it shares the actor's layer |
| Outline | 0.25 of its object's colour: every per-frame shape's and world prop's polygon edges (this look drops terrain's edges, which only the parity look draws, hence the grid) |

The grid is in world x and z: a minor line every 100 m (25% toward `(170, 200, 255)`) and a major line every 1000 m (another 50% on top), each about one pixel wide and faded out where a cell is a few pixels across.
The world defines no terrain cell size, so the spacings are fixed.
The entry points are `vs_diagnostic`, `vs_diagnostic_edge`, `fs_diagnostic`, `fs_sky_diagnostic` and their `_plane` variants in the diagnostic section of `mode13h.wgsl`; the plane variants write the Mode 13h index, layer and shape word, so a diagnostic page's planes are a Mode 13h page's but where an edge, drawn unsnapped, lies within about a Mode 13h pixel of the snapped one.

Labels name the largest objects in view, in white with a black shadow: two lines, the prop's name over `ARCHIVE #N` (`FOKKER DR.1` over `PLANES #3`), where `N` is the prop's region in its archive (`research/formats/res.md` section 3.1).
`--game` supplies names from the game's prop `RES` files; a run with `--all`, a scenery shape (`SCENERY2 #157`) and a prop with no name string get the one `ARCHIVE #N` line.
A label takes the film's `PFONT.BIN` (found as the credits font is, or `--font`); with none, `stuntreel` warns and draws no labels.
At most 12 labels are drawn, one per shape on its largest object, actors first, then the larger objects; an object under 12 pixels across, one whose bounding sphere holds the eye or is taller than the view, and one whose centre is outside the view get none.
A level of detail the frame is not drawing gets no label.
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
A page of another shape draws the scene into its largest centred 4:3 frame and leaves its bars at the clear colour (the window paints its bars black): in the Mode 13h look, 1920x1080 draws a 1440x1080 frame between 240-column bars.
A 16:10 page, such as 320x200 or 640x400, is the Mode 13h raster that a 4:3 display stretches by 1.2 (`[I6]`), so it fills the page, as the parity loop's 320x200 renders do.
The modern and diagnostic looks fill any other page wider than 4:3, and a window wider than 4:3, edge to edge (Hor+): the view keeps the 4:3 frame's vertical field and shows more world at each side, so the middle of a 16:9 page shows the 4:3 frame's view (on seven reference stills, 1280x720's middle 960 columns differ from a 960x720 page in at most 121 pixels), on square pixels `16/9 / 4/3` times as many raster columns wide (`Offscreen::widening`, `CameraController::widen`).
Outlines and the diagnostic hatch keep their size in page pixels per raster pixel, so 1280x720 strokes as 960x720 does; a page taller than 4:3 keeps its bars above and below.
`stunt-core`'s cull of props too small to see measures them in a 16:10 frame's corner, which, widened to a 16:9 frame, left the planes byte-identical on four spans ([`truncated-vertices.md` § 5](../../research/parity/drawing/truncated-vertices.md#5-the-viewer-looks-on-unsnapped-vertices)); a wider page is not measured.
The credits stay inside the frame, in its centred 4:3 rectangle on a widened one, and the diagnostic labels span the view.
`--viewport-rows` counts the frame's rows, so PLAYONE's view, 185 of its 200 rows, is `185 * <frame height> / 200` page rows, where the frame's height is `--height` on any page not taller than 4:3, in every look: 222 at 320x240, 444 at 640x480 and 888 at 1280x960.
The same flags work with `--look mode13h` and `--look diagnostic`.
The modern look's polygon edges are smoothed at every size by its antialiasing pass, unless `--no-antialias`, and on a view under 555 rows its one-pixel lines and dots stay hard-edged; the Mode 13h and diagnostic looks stay hard-edged.

Some parts do not gain detail at 2× and 4×:

- The Mode 13h sun disc and sky band edges are drawn on the 320x200 raster, as the original's are; the modern sky is smooth at any size.
- The Mode 13h look draws an `OP_SPHERE` as `0xCF39`'s disc of 320x200 pixels; the modern look's is round at any size, about the same place.
- The diagnostic labels are the game font on an image of Mode 13h pixels, 320 columns or as many as a widened view has, by up to 200 rows, stretched over the view, so they read the same at any size.

## Sample it at an interval

```bash
# Capture one frame every 25 ticks (0.5 s) across the full 1,342-tick film
cargo run -p stunt-cli -- --headless "<data root>/corpus/stisldem/VAULT/CTRY.FLM" \
    --all "<data root>/corpus/stisldem/VAULT/CTRY.ALL" --tick-range 0..=1342 --frame-step 25 \
    --sidata "<data root>/corpus/siarchive/Developer/FreeFlight/SIDATA" --out-dir build/parity/ours/ctry_sparse
```

`--tick-range A..=B` takes 0-based, inclusive 50 Hz ticks, `0..=total` (the film's last tick included) by default, `0..=1342` for CTRY (the old `--frames A..B` is now an error; it rendered ticks A-1 through B-2); `--frame-step <N>` renders every Nth tick into the render store, keyed by 0-based tick.
`--sample-count <N>` writes `sample_0001.png`… (1-based sample index) instead; those are not parity inputs.
A render for scoring, and the store's files, are [Score a render change, § 4](score-a-render-change.md#4-render-by-hand).

## Render one film on several cores

```bash
stuntreel --headless <film and flags as above> --software-only --out-dir DIR --workers 4
```

`--workers N` splits a whole-tick `--out-dir` render across N child processes of `stuntreel`, each drawing a run of whole film seconds with `LP_NUM_THREADS=1`, then joins their stores into `DIR`, byte for byte the store a 1-worker render writes (checked at 2 and 4 workers on the seven reference films), and on success removes the workers' stores from `DIR/workers/`.
N is bounded to one a core, at least 8, with a warning, since each worker loads the whole film.
A failed worker stops the others and leaves their stores there for inspection, with no `render.json` in `DIR`.
It needs `--out-dir` and refuses `--video`, `--sample-count` and `-o`.
Lavapipe draws a device on one thread, so this is how one film uses more than one core; each worker holds its own copy of the world.
A `LOCATION` worker peaked at about 953 MiB (0.93 GiB) on Linux lavapipe before #1093 removed the world's device buffers ([lavapipe render workers, § 2](../../research/render-perf/lavapipe-render-workers.md#2-multi-vkdevice-in-process-versus-child-processes)); since then a `LOCATION` render of ticks 12-120 peaks at about 740 MiB on Windows lavapipe, and Linux has not been remeasured ([§ 3](../../research/render-perf/lavapipe-render-workers.md#3-memory-per-worker)).
`mise run parity -- --workers N` passes it on, cutting N so the jobs' worker processes fit the cores and 0.93 GiB each.
`mise run parity` always starts the film with the most captured ticks first, whatever `--workers` is.

## Render chosen ticks beside their capture

`mise run frame -- --film intro --ticks 48,92,1009 [--crop x0,y0,x1,y1] [--scale N] [--no-build]` renders the listed ticks in one process and writes each beside its reference capture frame; a tick the capture holds no frame for is rendered, and its nearest captured ticks are printed instead of a picture; PNGs and the render store go to `build/scratch/frame/<film>/`.
`stuntreel --at-ticks T,T,... --out-dir DIR` is the underlying flag.
For the modern look, or a film with no capture, see [Render quick stills of a film](render-quick-stills.md).

## Compare its looks in one video

`mise run composite-video -- --out ctry.mp4 [--film ctry] [--views capture,diagnostic,mode13h,modern] [--columns N] [--scale N] [--sharp] [--modern-extras LIST] [--fps N] [--software-only] [--as-seen|--held]` renders a `references.toml` film once per look and lays each panel beside its reference capture in one labelled video, by default two by two for four views and in one row otherwise.
Each look renders at 320x200 and is scaled up `--scale` times without smoothing; with `--sharp` the modern and diagnostic panels render at the scaled size instead, while the capture and Mode 13h panels stay pixel-scaled.
`--modern-extras` passes modern-look switches to the modern panel, comma-separated from `clouds`, `no-bloom`, `no-cel`, `no-detail`, `no-grade`, `no-vignette` and `sun-shadows` (each the `stuntreel` flag of that name).
The capture holds each frame until the next, each starting at the render tick the scorer pairs it with (the first from tick 0), so the panels share one real-time clock; CTRY's capture, a frame about every 11 ticks, looks choppier than the renders.

With `--as-seen` (and `--video-dir DIR`, default the film's `captures-video/<slug>`) the capture panel is instead the film's full-rate video recording, at the frame rate its `meta.json` records (PLAYONE's 2190197/31250 Hz when it records none); `--fps` is ignored with `--as-seen`.
Each recorded frame shows, torn frames included, and each render panel shows the film tick that frame's `render_tick` names; a tick past a render's end shows its last frame.
`render_tick` comes from `derived.json` when one lies beside `meta.json` (a stale one is refused, not re-derived) and is derived in memory otherwise.
A recording whose frame count differs from its log's rows is refused.
The render panels are decoded from 50 Hz `--look` videos that the renderer encodes with x264.
With `--held`, the capture panel's rows 0..191 show the recording's `stream.mkv` picture through the palette at the displayed frame, and over a frame that `stream.json` lists as held (or that the stream lacks) it repeats the last finished picture, with the render panels at that picture's `render_tick`.
Before the first finished picture, the AVI frame shows as recorded.
It needs a recording made with `capture-video --stream` and encoded by `stream-encode`, and it is refused otherwise ([`video-capture.md`](../../research/playone-exe/video-capture.md)).

## Regenerate the README showcase video

`mise run readme-showcase -- [--out PATH] [--bitrate-kbps N] [--modern-extras LIST] [--reuse]` rebuilds the README's stitched video from the current renderer.
It runs `composite-video --held --sharp --columns 2 --scale 2` once per film (INTRO, LOCATION, TRAINTNL, BOMB), cuts the five clips listed in `python/scripts/readme_showcase.py` (film tick `T` is at `(T - 4) / 50` s of a `--held` composite), joins them with hard cuts and encodes two-pass H.264 at `--bitrate-kbps` (default 1350), writing the mp4 and its poster to `target/readme-showcase/`.
The Modern panel passes `--modern-extras sun-shadows`; bloom, detail, grade and faint cel shading are on by default, and `--modern-extras sun-shadows,clouds` adds the cloud layer.
Each film needs its recording first: `mise run cloud-assets -- fetch captures-video-<film>`, which the default fetch omits.
The command exits 2 when the mp4 exceeds [`NOTICE.md`](../../NOTICE.md#illustrative-comparison-images-and-videos)'s 5 MB cap; rerun with `--reuse` and a lower bitrate.
Committing the result and swapping the README's links is a separate step, and the inline player needs an uploaded `user-attachments` URL that the web upload (or `gh` 2.103's `--attach`) makes, which a cloud session cannot do.
