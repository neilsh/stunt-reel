# Render the modern look

`--look modern` lights the film in RGB against its sun, with a sky fill, hazes distance blue-grey and fogs it toward the horizon sky, through pipelines and shader entry points beside the parity ones; `--look mode13h` is the default.
It is for showing a film, not for scoring one: `--out-dir` refuses it, since the render store holds Mode 13h renders that are scored, except with `--at-ticks`, which writes stills instead ([Render quick stills of a film](render-quick-stills.md)).
`stuntreel shape-views` also defaults to the Mode 13h look; its `--look modern`, and `mise run prop-sheet -- --look modern`, draw bare Modern sheets for people to compare, without the film's grade, vignette, detail, antialias, bloom, fog or haze (a sheet's eye sits 100 bounding radii from its shape, so the film's fog would hide a shape of about 80 m radius or more, [#3046](https://github.com/neilsh/stunt-reel/issues/3046)), and shape views in either look are neither scored nor stored.
How each part draws is in [The modern look](../modern-look.md), [its shadows, finishes and detail](../modern-look-finishes.md), [its particles](../modern-look-particles.md) and [its sky, time of day and lamps](../modern-look-sky.md).
The film and its flags are those of [Render a film in the native engine](render-a-film.md#watch-it).

```bash
stuntreel --look modern <film and flags>
stuntreel --look modern --headless <film and flags> --video film.mp4
stuntreel --look modern --headless <film and flags> -o still.png
stuntreel --look modern --no-grade --no-vignette --no-bloom --no-detail <film and flags>
stuntreel --look modern --sun-shadows <film and flags>
stuntreel --look modern --no-cel <film and flags>
stuntreel --look modern --sun dusk --no-lamp-lights <film and flags>
stuntreel --look modern --sun afternoon --sun-shadows <film and flags>
stuntreel --look modern --no-antialias <film and flags>
stuntreel --look modern --smoke cels <film and flags>
stuntreel --look modern --explosions cels <film and flags>
stuntreel --look modern --scenery-detail 1 <film and flags>
```

| Flag | Default | What it does |
|---|---|---|
| [`--no-grade`](../modern-look-finishes.md#grade-vignette-and-bloom) | on | grade: more saturation and contrast, a warm shift |
| [`--no-vignette`](../modern-look-finishes.md#grade-vignette-and-bloom) | with `--no-cel` | vignette: darker corners |
| [`--no-bloom`](../modern-look-finishes.md#grade-vignette-and-bloom) | on | bloom: the sun, lamps, fire and other lights bleed light; white paint does not |
| [`--no-detail`](../modern-look-finishes.md#surface-detail) | on | detail: ground materials by colour family or the kind an open model names; ripples, a sun glint and a sky reflection on water; glass and window grids on the building walls that ask for them |
| [`--clouds`](../modern-look-sky.md#clouds) | off | a drifting cloud layer in the sky, and its shadows on lit surfaces |
| [`--sun`](../modern-look-sky.md#time-of-day) | `film` | the time of day: the film's own sun, an `afternoon` sun 40 degrees up, or a low `dawn` or `dusk` sun with a re-tinted sky, and lit windows and night lights at dusk |
| [`--sun-shadows`](../modern-look-finishes.md#sun-shadows) | off | buildings, terrain, polygon trees and actors cast shadows from the film's sun, or the `--sun` preset's |
| [`--ambient-occlusion`](../modern-look-finishes.md#ambient-occlusion) | off | corners, the feet of walls and the ground under things take less of the sky's fill |
| [`--no-lamp-lights`](../modern-look-sky.md#lamps) | lit | at night lays a soft pool under each lamp, in place of the lamps lighting the surfaces facing them |
| [`--no-antialias`](../modern-look-finishes.md#antialiasing) | antialiased | leaves polygon edges jagged |
| [`--no-cel`](../modern-look-finishes.md#cel-shading) | cel-shaded | leaves out the faint cel shading (flatter tones and light ink outlines) and draws the vignette |
| [`--smoke`](../modern-look-particles.md#smoke-columns) | `billboards` | how `SMOKE.BIN`'s smoke column draws: the film's `cels`, or a stream of smoke as `particles` or `billboards` |
| [`--explosions`](../modern-look-particles.md#explosions) | `textured-facets` | how explosions draw: `textured-facets`, `spheres` or `faceted` particles, or the film's `cels` |
| [`--sparks`](../modern-look-particles.md#explosions) | `hot` | how a particle explosion's sparks blend: `hot`, `added`, `over` or `halo` |
| [`--spark-width <SCALE>`](../modern-look-particles.md#explosions) | 2.5 | each spark streak `SCALE` times its base width, 0.1 to 10 |
| [`--sparks-over-sprites`](../modern-look-particles.md#explosions) | off | draws the sparks last, over the sprites the scenery walk places |
| [`--scenery-detail <N>`](../modern-look.md#scenery-detail) | 32 | draws the scenery at `N` times `PLAYONE`'s level of detail; 1 is `PLAYONE`'s |

Each is refused without `--look modern`.
Ground impacts and explosions on the ground always raise [dust and debris](../modern-look-particles.md#dust-and-debris) in the modern look.
To render it larger than 320x240, see [Render at 2× or 4×](render-a-film.md#render-at-2-or-4).
