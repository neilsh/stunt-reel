---
title: "Give the modern look procedural surface detail"
started: 2026-11-29
issue: 1191
outcome: ""
---

# Give the modern look procedural surface detail

[#1191](https://github.com/neilsh/stunt-reel/issues/1191) asks for procedural surface detail on the modern look; the plan is the issue's `## Tentative plan` comment, approved as written on 2026-11-28.
This is its step 1: the draft details behind `--detail` and the comparison pictures the owner signs off on.

Owner sign-off on step 1 (2026-11-29): detail 2 (ocean ripples and sparkle) and detail 3 (facade bands) are dropped, and only ground grain (detail 1) stays, its amplitude still to be settled.
Detail 2 is dropped because the modern look's ocean fragments are fogged in full, so a brightness change on the lit base never shows; the ocean's fog is [#1362](https://github.com/neilsh/stunt-reel/issues/1362).
Detail 3 is dropped because the bands cannot tell a building from a cliff, a tree or a parked plane.
Their code and shader paths are removed; the pictures below were rendered while they existed, so columns 2 to 4 of each sheet include them.
Steps 2 to 4 (settle the constants, tests, docs, and removing `STUNT_DETAIL_DRAFT`) land in the same pull request before it merges.

Two sheets, each stills rendered with `-o --software-only` on lavapipe at 640x400, each row four columns:

1. `--look modern`;
2. `--look modern --detail`: ground grain (detail 1) and ocean ripples and sparkle (detail 2);
3. the same at double amplitude;
4. details 1 and 2 plus facade bands (detail 3).

[`images/ctry-300-700-1100-detail-comparison.png`](images/ctry-300-700-1100-detail-comparison.png) is `CTRY.FLM` ticks 300, 700 and 1100 (#1189's ticks), rendered from the tree of commit `05498aa`.
[`images/location-land-6500-5250-1400-0-detail-comparison.png`](images/location-land-6500-5250-1400-0-detail-comparison.png) is `LOCATION.FLM` ticks 6500, 5250 and 1400 and `LAND.FLM` tick 0, rendered from the tree of commit `0865cf2`.
`STUNT_DETAIL_DRAFT=<scale>[,bands]`, read in `ModernUniform::with_effects`, sets columns 3 and 4; step 2 removes it with whatever the owner turns down.

What the pictures show:

- Ground grain is visible on CTRY's and LAND's grass at both amplitudes, weaker on the darker ground of CTRY tick 1100, and fades out toward the horizon.
- No frame shows an ocean ripple or a sparkle, and the modern look as built cannot show one on these films.
  On `LOCATION.FLM` tick 6500 (a camera 22 m up over the water) every layer-1 fragment I probed has a fog mix of 1, with `length(eye_pos)` at or past 20 km: the detail multiplies the lit base, which the full fog mix replaces, so the water is the flat horizon colour (the pink and light grey in the sheet's rows).
  The cause is unconfirmed; the `eye_pos` of the ocean's large polygon is the suspect.
  `INTRO.FLM`, where the plan expected open ocean, holds layer-1 pixels only in the ticks 2800 to 3075 of a render sampled every 25 ticks, from a camera at 500 m, and at tick 2850 its ocean pixels change by at most one level with `--detail`.
  A `--look diagnostic` render of tick 6500 draws that water as the ocean's dark blue under the grid, so it is the ocean layer.
- Facade bands show nothing in these frames; no building or wall in them takes a visible band at this resolution.
  On INTRO ticks 3300 and 3400 (the first draft sheet, since withdrawn), review found the STUNT and ISLAND letters are large vertical faces the bands skip and that the bands land on trees.
  The bands cannot tell a building from a cliff, a tree or a parked plane.
