# The modern look: sky, time of day and lamps

How the modern look draws the sky, its clouds, a dawn or dusk and the lamps and lights of night; [The modern look](modern-look.md) covers its geometry, light and fog, and [Render the modern look](howto/render-the-modern-look.md) its commands and flags.

## Sky

The sky is a smooth gradient, not the Mode 13h look's bands: each pixel's view ray is placed on `PLAYONE`'s band edges (edge `j` is the point `1024 j` out and `2048 - 128 j` up, so a ray's elevation gives a continuous `j`) and takes the blend of palette entries `224 + j`, the zenith colour straight up.
At and below the horizon (edge 14's elevation, about 1 degree up) and in an orthographic view it is the horizon colour, index 238, the colour distance fogs to, so where no far sea is drawn fogged land and sky meet with no seam (the haze fades out as the fog reaches it), a low sun's glow included.
A perspective frame that draws an ocean paints the sky there as far sea instead, up to a top edge straight on screen like PLAYONE's, without glow or clouds, as PLAYONE's `0xD0` fill under its last band does ([#3862](https://github.com/neilsh/stunt-reel/issues/3862), [far sea](modern-look.md#lighting-and-fog), `is_far_sea`).
The gradient follows the view's elevation, so it matches the bands on the view's centre column and differs from their straight edges under pitch.
The sun is a soft glow toward its colour (index 239) rather than the hard disc: strongest, 0.9 of the way to the sun colour, within 1 degree of the sun and gone beyond 5 (12 at a dawn or dusk [time of day](#time-of-day)), and it tints only the sky above the horizon (`ModernUniform::GLOW_INNER_DEGREES`, `GLOW_OUTER_DEGREES`, `GLOW`).
The sky entry points are `fs_sky_modern` and `fs_sky_modern_plane` in the modern section of `mode13h.wgsl`; the plane still holds the Mode 13h sky's index, so picking and the layer plane are unchanged.

### Clouds

`--clouds` ([#1761](https://github.com/neilsh/stunt-reel/issues/1761)) adds a cumulus layer at 1,500 m (`ModernUniform::CLOUD_HEIGHT`) to every film alike, off by default; with it off the page is byte-identical to one rendered without the flag.
A sky ray meets the layer, and three octaves of value noise, the largest a 1,200 m cell (`CLOUD_CELL`), give the cover there; the layer drifts with the film tick, so a tick draws the same sky (`[I4]`).
A cloud is white on its sunward side and grey where thick (darkened by the [film's fades](#time-of-day)), and fades into the horizon colour from 3 km out and away by 30 km, so the clouds leave the horizon the fog's colour; water's sky reflection takes the clouds too (`modern_clouds` in `mode13h.wgsl`).
Each facet point, lit or pre-shaded, and each paint-ramp point without a facet, looks up the same cover along the sun's direction and loses up to 30% of its colour under the thickest cloud (`CLOUD_SHADOW`, `modern_cloud_shadow`); flat shadows, lines with no facet, no face under them and no paint ramp, the world's outlines except decals', and sprites take none.
A film's own `OP_PERFDISK` cloud puffs are drawn as before, beside the layer, and take no cloud shadow.

### Time of day

`--sun film|dawn|afternoon|dusk` ([#2253](https://github.com/neilsh/stunt-reel/issues/2253)) sets the modern look's time of day; the default, `film`, keeps the film's own sun (variable 13).
`dawn` and `dusk` move the sun to 10 degrees up, toward `+x` at dawn and `-x` at dusk, keeping the film sun's `z` component, at strength 0.55, and colour it (pink-gold at dawn, orange at dusk); the sky fill is dimmer and bluer, the zenith deeper, and the horizon warm toward the sun's bearing, a tint the sky, the haze and the fog share so fogged land and the sky still meet with no seam (`modern_tod_sky` in `mode13h.wgsl`).
The sun glow reaches 12 degrees and the grade's warm shift rises (`ModernUniform::with_sun_preset`); sun shadows and the clouds' shadows follow the moved sun; the water glint stays on the camera's heading (`GLINT_ON_HEADING`).
The palette and other baked colours keep the film's light, pre-shaded polygons with a paint ramp are [relit](modern-look.md) under a chosen sun, and the Mode 13h look is unchanged.
The web player's Sun menu, shown in its Modern look, offers the same presets and changes the next frame with no reload ([#3149](https://github.com/neilsh/stunt-reel/issues/3149)); sun shadows stay with its High quality.
`afternoon` ([#3148](https://github.com/neilsh/stunt-reel/issues/3148)) stands the sun where the film's would at variable 13 `0xDC72`, about 40 degrees up toward `-x`, in every film, at strength 0.6, slightly warm, over a neutral fill, with level ground taking 0.92 of its colour; slopes facing that sun still clip.
It keeps the film's sky, glow and grade, and lights no windows, night-lit faces or lamp boost, even in a night film; a film already in its night colours stays dark, and keeps the night colours of palette entries 213 and 214, shaded like any face.
At dusk 40% of window panes, hashed per cell, glow warm, and the lamps' core and glow take 1.5 times their share of white, capped at white (`LIT_WINDOWS`, `DUSK_LAMPS`); under the film's own sun the lamps rise to the same strength with the night-light share (`LAMP_NIGHT_BOOST`), and the lamps light their night surroundings ([Lamps](#lamps)).
Under the film's own sun the same share of windows lights once its night term (`|variable 13| - 0x2000`) reaches `0x2000`, where `PLAYONE` turns its lights on; a film whose sun never gets there draws its windows as before `--sun` existed.
Neil picked the dawn and dusk looks from prototype clips. _Source: [2026-12-10: prototype clips of three dusk looks and two dawn looks](../work/2026-12/2253_time-of-day/journal.md#2026-12-10-prototype-clips-of-three-dusk-looks-and-two-dawn-looks)

Faces in palette entries 213 and 214, which `PLAYONE` switches from greys to night lights at that night term ([palette fade § 3.1](../research/playone-exe/palette-fade.md#31-night-term-var-13)), glow as lights ([#2484](https://github.com/neilsh/stunt-reel/issues/2484), `modern_night_light`): each fades toward its night colour (amber for 213, white for 214) with a quarter of white mixed in, unshaded by the sun but still fogged and graded, by a share that rises smoothly from 0 at a night term of 0 to 1 at `0x2000` (smoothstep, `night_lights`), not `PLAYONE`'s step; `dusk` turns them fully on.
Under the film's own sun or `dawn`, a film whose night term stays 0 draws byte-identical to before this rule; LOCATION, whose night term reaches `0x160b` (variable 13 up to `0x360b`), draws them about three quarters lit there, where `PLAYONE` still shows grey.
Neil chose the smooth fade and the dusk lights on 2026-12-12. _Source: [#2484](https://github.com/neilsh/stunt-reel/issues/2484)_

Anything an actor draws in palette entries 216 to 218, orange to yellow (face, disc, line or lamp dot), takes that palette colour with no light or shadow from the sun, sky or explosions and no highlight, still fogged and graded ([#3702](https://github.com/neilsh/stunt-reel/issues/3702), [#3920](https://github.com/neilsh/stunt-reel/issues/3920), `ACTOR_LIGHT_FIRST`); a lamp dot still mixes white into its core.
The same entries on the world's scenery, and an open model's own colour, are lit as any other.
`PLAYONE`'s night term does not darken these entries ([palette fade § 3](../research/playone-exe/palette-fade.md#3-palette-build)), so at night they stay as bright as the film's brightness leaves them.
Among stock shapes that community films place as actors, most of what this lights is vehicle lamps, jet and missile exhausts, muzzles, signs, traffic lights and flames such as the Statue of Liberty's torch.
It also lights the front number plate lettering of the Range Rover, which is paint, and surfaces that may be paint and not lamps: billboard lettering, the Mechanical Bull's eyes and a panel on the back of the SCUD Launcher.
Not checked: community films' own shapes.

The film's brightness and saturation variables fade the lights as they fade `PLAYONE`'s entries 213 and 214, without the night darkening ([#3499](https://github.com/neilsh/stunt-reel/issues/3499), `film_light` in `mode13h.wgsl`): night-lit faces, material glows, lit window panes, lamp cores, lamp pools and `--lamp-lights`, and the highlights on actors and discs take the brightness, so a film faded to black shows none of them.
`--lamp-lights` multiplies the surface it lights, which fades too, so its light fades faster than the rest of the picture.
The clouds' own colours and the unlit window glass's tint darken as the palette's scene entries do, night included.

An open-model face with a material of its own glows in any colour ([#2500](https://github.com/neilsh/stunt-reel/issues/2500), `modern_glow`): the material's linear light, times that same night share and under the film's fades, is added to the face's shaded colour as linear light and capped at white, so by day the face draws byte-identical to one with no material.
A material whose `activation` is `always` glows by day too.
It lights no other surface, though the bloom may halo it, and no other look reads it.
How a row or recipe gives a face one: [open models](open-models/README.md#colour).

## Lamps

An `OP_DOT` (a lamp, as on LAND's runway) is an exception to the [Mode 13h sizes](modern-look.md#geometry) the modern look keeps: where the other looks plot its one pixel, the modern look draws a round disc 1.5 Mode 13h columns in radius within 50 m, shrinking to 0.75 from 100 m out ([#1693](https://github.com/neilsh/stunt-reel/issues/1693)), and up to twice that size as night falls (the night-light share of [Time of day](#time-of-day), so also under `--sun dusk`; [#2488](https://github.com/neilsh/stunt-reel/issues/2488)): its inner 0.35 an opaque core up to half white at the centre so bloom haloes it, and round it a glow over the finished scene, fading out by the rim, unless the scene hides its core or it lies in a decal ([#1722](https://github.com/neilsh/stunt-reel/issues/1722)).
The core also always takes the page pixel the lamp's centre lies in, so a far lamp on a small page is not lost between pixel centres, and a black or near-black dot, an eye's pupil, takes no white core or bloom, while one whose brightest channel is between 0.05 and 0.25 takes part of both (`modern_outside_sphere` and `lamp_lit`; [#3776](https://github.com/neilsh/stunt-reel/issues/3776)).
The white mix flickers by a tenth at 1.5 Hz of film time, out of step between lamps (a shape's copies share them), repeatable per tick, and the lamp fogs like a line (`lamp_clip`, `lamp_core`, `fs_modern_lamp_glow` and the `LAMP_*` constants in `mode13h.wgsl`, `renderer/lamps.rs`).
At night (the night-lit faces' share, full under `--sun dusk`) each lamp of the world, scenery or a runway's, also lights the surfaces around it ([#2489](https://github.com/neilsh/stunt-reel/issues/2489)); an actor's lamps light nothing, and by day nothing is drawn.
Each screens its colour, within 7 m across the ground and from 3 m above it to 15 m below, to a light image that cannot pass full, on surfaces that face it by an estimate from the depth buffer (the facing test fades out from 150 m and is ignored from 400 m).
The image multiplies the scene's own colour, up to 3 times in red, and screens a tenth of itself over it; nothing blocks the light, so it passes walls (`fs_modern_lamp_light` and the `LIGHT_*` constants in `mode13h.wgsl`, `lamp_light.wgsl`).
That gain is warm, and greys as the film does (the image's alpha carries the saturation).
The light raises a pixel's brightest channel in full up to 0.6 and ever less past it, never past 0.85; it scales all channels alike and leaves none below its own, so a surface already at 0.85 or more in every channel is unchanged.
`stuntreel --look modern --no-lamp-lights`, or the web player's Lamp light box unticked, lays a soft warm pool under each of those lamps instead ([#2503](https://github.com/neilsh/stunt-reel/issues/2503)): 6 m in radius on whatever surface the main pass left below it, deck, roof or slope, found from the depth buffer, whole down to 10 m below the lamp and gone by 15 m, so a lamp more than 15 m above every surface below it lights none.
Screened over the scene, a pool never darkens a pixel nor passes white, so it reads with bloom off; it casts no shadow and ignores surface normals, so a wall inside it brightens (`fs_modern_lamp_pool` and the `POOL_*` constants in `mode13h.wgsl`, `lamp_pools_on` in `renderer/lamps.rs`).
