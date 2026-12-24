# Journal: sun-cast shadows for the modern look

## 2026-12-02: How high the vault films set the sun

**Question**: does any film set a sun low enough for sun-cast shadows to show, or do most keep the near-zenith `0x002D` (the plan's step-1 gate on #1478)?

**Method**: [`sun_census.py`](sun_census.py) over the 13 `.FLM` files under the cloud data root's `corpus/` (`stisldem/VAULT` and `stuntisl/VAULT`, and `stuntisl/SIFILMS/VAULT/HIGHWAYD.FLM`; `CTRY` and `INTRO` are in both vaults, so 11 distinct films), on `main` at `e54ab13`.
It reads each film's `var_set 13` keys with `flm_events.film_events`, interpolates them linearly tick by tick, and takes the sun's elevation as `asin(cos(var13 · 2π / 65536))`, the angle above the horizon of the light `ShadeLight::world` computes, whose `y` is `-sin(var13 - 0x4000)` exactly.
The community films of `corpus/siarchive/Films/` are not in the cloud archives, so they were not read.

**Result**: [`sun-census.txt`](sun-census.txt).
Ten of the 13 files hold 89.8 degrees throughout (`var 13 = 45`).
`BALLOON.FLM` holds 67.7 degrees throughout (`0xF02D`).
`LOCATION.FLM` (8266 ticks) runs from 90 degrees down to 14.0: 31% of its ticks are below 30 degrees, 12% each in 30–45, 45–60 and 60–75, 8% in 75–85 and 25% above 85; it keys `var 13` from 0 at tick 1780 to 12333 at 6166, then 11650 at 6463, 12333 at 6700 and 13835 at 7154.
`TOD.FLM` (1417 ticks) sets the sun below the horizon for 46% of its ticks and runs from 0.1 to 89.8 degrees in daylight.
Tick-weighted over all 13 files, 71.6% of ticks have the sun above 85 degrees, 2.5% at 75–85, 7.6% at 60–75, 3.6% at 45–60, 3.4% at 30–45, 9.0% below 30 and 2.1% at night.
[`palette-fade.md` § 5](../../../research/playone-exe/palette-fade.md#5-corpus-cross-check) already counts 224 of the 561 community films that decode driving `var 13` past `0x2000` (the night term's threshold, `|var 13| - 0x2000`), so with a sun below 45 degrees, or below the horizon, at some tick.

**Verdict**: the gate passes: of the vault films, `LOCATION` and `TOD` set suns far below 80 degrees and `BALLOON` one at 67.7, and the community count above is larger, so the spike goes on to the prototype.

**Lives in**: [`light.md` § 1.4](../../../research/playone-exe/light.md#14-how-high-the-films-set-the-sun).

## 2026-12-02: A two-map sun shadow prototype

**Question**: what do sun-cast shadows look like in the modern look, and does one map centred on the eye resolve an actor the camera follows?

**Method**: the switch `DBG_SUN_SHADOWS=1` on this branch (spike; read once at open, ignored outside `--look modern`).
Before the frame's passes, `vs_sun_depth` draws the base slices the frame's `prepare` chose (world, props and actor bodies, unsnapped; no ground shadow, decal, sprite, line, disc or sphere) into `Depth32Float` maps from an orthographic camera along the film's sun, centred on the eye with texels snapped to the world.
Every lit modern fragment facing the sun (`modern_colour`, terrain included) takes a 3x3 PCF of 2x2 linear comparisons at the point its pixel shows, moved 1.5 texels off its facet and one texel toward the sun, and keeps `mix(1, 0.5, occlusion · smoothstep(0, 0.2, lambert))` of its lit colour.
A pre-shaded fragment (every Gouraud polygon, so every highlight of #1476) takes no Lambert normal, so it skipped this and took no cast shadow; the implementation's review found it (see the owner's go entry).
Below a sun of about 2.9 degrees (sine 0.05) the maps are off.
With the switch on, #1473's soft polygon composite is skipped (in the window and headless), so PLAYONE's shadow polygon still writes its index and layer to the plane but darkens nothing.
Stills at 640x480 from the release binary on lavapipe (`stuntreel --look modern --headless --width 640 --height 480 --tick-range T..=T -o …`, switch off then on, `--sidata` the FreeFlight `SIDATA`).

**Result**: first with one 2048-texel map 400 m either side of the eye (0.39 m texels): the island of `LOCATION`'s carrier shadows its deck and the hull the sea, terrain shadows terrain, but `CTRY.FLM` tick 444's biplane, about 8 m across, cast a blur in place of PLAYONE's crisp polygon, and 100 m (0.1 m texels) was still soft at the camera's distance.
With a second, near map 40 m either side (0.04 m texels), blended into the 400 m map over its outer fifth, the biplane's shadow is a sharp silhouette in the still.
Pictures, switch off left and on right: [`ctry-444`](images/ctry-444-sun-shadows.png) (89.8 degree sun, where the sun shadow replaces PLAYONE's polygon), and `LOCATION` at [4200](images/location-4200-sun-shadows.png) (oil rig over the sea), [5000](images/location-5000-sun-shadows.png) (trees), [6000](images/location-6000-sun-shadows.png) (standing stones), [6300](images/location-6300-sun-shadows.png) (carrier) and [6900](images/location-6900-sun-shadows.png) (canyon), suns of 53, 40, 25, 24 and 19 degrees (`var 13` interpolated between its keys).
In a 400-tick clip of `LOCATION` 6200–6600 side by side, looked at by eye, no acne or crawl showed on the sea, deck or hull.

**Verdict**: control; the two-map layout is the one to plan on, pending the owner's sign-off.

**Lives in**: not yet; the implementation PR documents the look in `docs/howto/render-a-film.md`.

## 2026-12-02: What the sun maps cost on lavapipe

**Question**: how much frame time do the two sun maps add?

**Method**: [`timing.csv`](timing.csv): the release binary at the prototype commit, `--software-only` (lavapipe, 4 CPUs), `--look modern --headless --fps 50 --video <tmp>.mkv --report-timing`, the `timing loop` figure (frame loop including the encode), three runs each, run one after another: `CTRY.FLM` ticks 300–599 (89.8 degree sun) and `LOCATION.FLM` 5800–6099 (sun 28 to 23 degrees), at 320x240 and 1280x960, switch off and on with `DBG_SUN_SHADOW_SIZE` 1024 and 2048 (both maps at that size; ranges 40 and 400 m).

**Result**: medians over 300 frames, and the increase over off:

| Film | Page | Off | 1024 | 2048 |
|---|---|---|---|---|
| `CTRY` | 320x240 | 2807 ms | 3198 ms (+14%) | 3557 ms (+27%) |
| `CTRY` | 1280x960 | 21498 ms | 25006 ms (+16%) | 26116 ms (+21%) |
| `LOCATION` | 320x240 | 2628 ms | 2912 ms (+11%) | 4095 ms (+56%) |
| `LOCATION` | 1280x960 | 21404 ms | 23815 ms (+11%) | 25025 ms (+17%) |

The casters are the view-culled slices only; no second world walk ran.

**Verdict**: control; at 1280x960 the maps cost 11–21%, and 1024 texels cost two thirds to three quarters of 2048's increase there.

**Lives in**: not yet; the implementation PR reports its own cost.

## 2026-12-02: Why the owner found CTRY's plane and LOCATION's canyon odd

**Question**: the owner found the sun shadow of `CTRY.FLM` 444's biplane and `LOCATION.FLM` 6900's canyon odd; what made them so?

**Method**: the stills of the prototype entry, then `LOCATION` 6900 rendered with the near map at 40, 120 and 400 m, at 8192 texels, and with the far map at 3000 m (`DBG_SUN_SHADOW_NEAR`, `DBG_SUN_SHADOW_SIZE`, `DBG_SUN_SHADOW_RANGE` of that commit).

**Result**:
- **The biplane had no tailplane.** The depth pass drew base slices only; drawing the frames' decal slices too gives the shadow its tailplane, so those polygons are among the biplane's decal slices.
- **The canyon's shadows were darker than its shade.** A fragment in a cast shadow kept 0.5 of its colour while a wall turned from the sun kept its sky fill, so a shadowed floor was darker than the cliff casting it.
- **A soft band crossed the canyon floor.** It stayed at every near range and at 8192 texels, and went with the far map at 3000 m, where the whole floor is in shadow: it was the far map's fade over its outer fifth, the map being centred on the eye, so half of it lay behind the camera.

The second version: decal slices cast; a lit facet keeps `mix(0.6, 1, direct)` of its colour, `direct` being `smoothstep(0, 0.25, lambert)` times the light the maps leave, so a facet turned from the sun and one in a cast shadow are equally dark (walls turned from a high sun darken too); three maps of 30, 150 and 750 m either side, each centred half its range ahead of the eye along the view, each blended into the next over its outer fifth.
Pictures, switch off left and on right: [`ctry-444`](images/ctry-444-sun-shadows-v2.png), `LOCATION` [4200](images/location-4200-sun-shadows-v2.png), [5000](images/location-5000-sun-shadows-v2.png), [6000](images/location-6000-sun-shadows-v2.png), [6300](images/location-6300-sun-shadows-v2.png) and [6900](images/location-6900-sun-shadows-v2.png).
Cost ([`timing-v2.csv`](timing-v2.csv), as the cost entry but 1280x960 and 2048 texels only): median frame loops `CTRY` 22271 ms off and 28913 ms on (+30%), `LOCATION` 21816 ms and 28463 ms (+30%).

**Verdict**: control; the second version goes to the owner.

**Lives in**: not yet; the implementation PR documents the look.

## 2026-12-02: The owner's go, and the flag

**Question**: does the owner sign off on the second version, and on the open decisions?

**Method**: the second version's stills, posted to the owner with the recommendations of the issue's plan.

**Result**: the owner answered "Go" (2026-12-02), taking the recommendations: go ahead; keep the film's sun, with no artistic tilt; off by default behind `--sun-shadows`; with it on, the sun shadow replaces PLAYONE's flat one.
The switch became `--sun-shadows` (`ModernEffects::sun_shadows`), refused without `--look modern`, with the second version's maps fixed at 2048 texels and 30, 150 and 750 m.
The PR's review found that pre-shaded fragments (Gouraud polygons, `SHADE*` fills) took no cast shadow; they now darken to the same 0.6 in one, about their facet normal passed from the vertex stage (a screen-space normal left their outlines lit), and an actor's highlight goes out there (`a_slab_shadows_a_preshaded_ground_too`, `a_preshaded_seam_in_the_shadow_is_shadowed_too`, `a_slab_shadows_a_preshaded_world_ground`).

**Verdict**: adopted.

**Lives in**: [Render the modern look § Sun shadows](../../../docs/howto/render-the-modern-look.md#sun-shadows).
