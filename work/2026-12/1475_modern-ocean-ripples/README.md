---
title: "The modern ocean has no ripples or sun glint"
started: 2026-12-01
issue: 1475
outcome: "`--look modern --detail` gives the ocean ripples that move with the film tick and a sun glint broken by them; the glint's sun stands 15 degrees up on the camera's heading, since the vault films' near-zenith sun puts a true glint under the eye."
---

# The modern ocean has no ripples or sun glint

[#1475](https://github.com/neilsh/stunt-reel/issues/1475) asks for tick-driven ripples and a sun glint on the modern ocean under `--detail`; the plan is the issue's `## Tentative plan` comment.
How it draws is in [Render a film](../../../docs/howto/render-a-film.md#watch-it-lit-and-fogged), the `--detail` paragraph.

## The ocean's fog, re-probed

#1191 dropped its ocean ripples because every ocean fragment probed on `LOCATION.FLM` tick 6500 had a fog mix of 1; #1362 then measured the ocean's fog to the point each pixel shows.
Re-probed on 2026-12-01 at `d27cf3d` with `modern_colour` patched to return `(amount, amount, 1)` for layer 1, rendered `--headless --software-only --look modern` at 640x400, `--tick-range 6500..=6500 -o`, from the retail `corpus/stuntisl/VAULT/LOCATION.FLM` with the `vault-location` capture's `LOCATION.ALL`, gave 135,260 ocean pixels, fog mix minimum 0, median 0, maximum 0.522; 99.3% read 0 and the bottom row's mean is 0.
The camera there is 22 m up and pitched 17 degrees down, so no horizon is in view.
The near ocean is clear of fog, so ripples show.

Variable 13 (`mise run flm-events`): `LOCATION.FLM` sets 45 (`0x002D`) at tick 0, 0 at 1415 and 45 again at 1779; `INTRO.FLM` sets 45 at tick 0.

## Which sun the glint reflects

At `0x002D` the sun stands within about a quarter of a degree of the zenith, so its mirror glint lies under the eye.
[`images/location-intro-glint-sun-variants.png`](images/location-intro-glint-sun-variants.png) is the draft (uncommitted tree on `d27cf3d`, glint sun set by a temporary `STUNT_OCEAN_DRAFT` variable): `LOCATION.FLM` ticks 6500, 4150 and 6200 and `INTRO.FLM` tick 2900, each `--look modern`, then `--detail` with A the true sun, B the sun's bearing lowered to 15 degrees, C the camera's heading at 15 degrees.
A and B show ripples and no glint on every tick of the sheet, whose cameras face 40 degrees or more from the sun's bearing (+x, about 10 degrees toward -z).
B does show where a view faces that way: on `LOCATION` tick 3100, the nearest of a 50-tick scan's ticks with over 5% ocean (camera heading 30 degrees from the sun's bearing, pitched 39 degrees down), it puts sparkles at the right edge of the page; the scan's other ocean ticks face 40 degrees or more away.
C shows a streak on each, broken by the ripples near the camera and a soft blob from `INTRO`'s 500 m, where the ripples' cells are under 2 px.
C is the default, recommended to the owner on 2026-12-01; the issue's sign-off on it is still open, and A or B is a change of `ModernUniform::GLINT_ON_HEADING` and `GLINT_SUN_ELEVATION_DEGREES`.
On C the streak's centre lies 15 degrees below the horizon, so a view pitched down by more than that plus half its field of view looks past it.
The real-sun path of `glint_sun` (A and B) has no GPU test; the GPU tests cover C.

The glint fades only by the fog mix applied after it, not also by one minus the fog mix as the ripples are, so a streak toward the horizon stays visible to `FOG_END`.

## Pictures

[`images/location-intro-ocean-detail.png`](images/location-intro-ocean-detail.png) is the same ticks, `--look modern` (left) and `--look modern --detail` (right), rendered with `-o --software-only` on lavapipe at 640x400 from the finished tree.
[`images/location-6200-6400-detail.mp4`](images/location-6200-6400-detail.mp4) is `LOCATION.FLM` ticks 6200 to 6400 with `--look modern --detail --fps 50` at 640x400: the ripples drift and the glint shimmers as the camera circles the carrier.

## Verification

GPU tests in `crates/stunt-render/tests/gpu/modern.rs` on an ocean quad under a level camera 22 m up: a tick draws byte-identically twice in one renderer and in a fresh one; between ticks 0 and 25 only ocean pixels change, and a smaller share of them in the quarter of the ocean's rows nearest the horizon than in the quarter nearest the camera; the glint brightens the middle columns more than the side ones; the planes match the Mode 13h look's and `--detail` off is byte-identical with the ocean in view.
