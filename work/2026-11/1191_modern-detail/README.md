---
title: "Give the modern look procedural surface detail"
started: 2026-11-29
issue: 1191
outcome: "`stuntreel --look modern --detail` gives the ground a grain: up to 10% brightness noise (cells of 2 m and 9 m) on green terrain and flat props, anchored to the ground point each pixel shows and faded by distance and fog, off by default and refused without `--look modern`; ocean ripples and facade bands were tried and dropped."
---

# Give the modern look procedural surface detail

[#1191](https://github.com/neilsh/stunt-reel/issues/1191) asks for procedural surface detail on the modern look; the plan is the issue's `## Tentative plan` comment, approved as written on 2026-11-28.
Step 1 is the draft detail behind `--detail` and the comparison pictures the owner signs off on: the sheets it was signed off from, since replaced by the pictures below, are [CTRY ticks 300, 700, 1100](https://github.com/neilsh/stunt-reel/blob/91343cabb61dbcab1f54dafbfc91fa5b7e50bc47/work/2026-11/1191_modern-detail/images/ctry-300-700-1100-detail-comparison.png) and [LOCATION ticks 6500, 5250, 1400 and LAND tick 0](https://github.com/neilsh/stunt-reel/blob/91343cabb61dbcab1f54dafbfc91fa5b7e50bc47/work/2026-11/1191_modern-detail/images/location-land-6500-5250-1400-0-detail-comparison.png), at commit `91343ca`.
Step 1 was signed off on 2026-11-29 (grain at the double default, world-anchored; details 2 and 3 dropped).
Steps 2 to 4 followed in the same pull request: the amplitude fixed at `ModernUniform::DETAIL_SCALE` with the temporary `STUNT_DETAIL_DRAFT` read removed; the GPU tests in `tests/gpu/modern.rs` (planes kept, off is off, the grain changes only the ground and not its mean brightness, the same ground point seen from two camera positions 20 m apart along one view ray has grain within 1.5%) and the `--detail` cases in `config/tests.rs`; and the `--detail` paragraph of [Render a film](../../../docs/howto/render-a-film.md#watch-it-lit-and-fogged).

## Decisions

Owner sign-off on step 1 (2026-11-29):

- Detail 2 (ocean ripples and sparkle) is dropped.
  The modern look's ocean fragments are fogged in full, so a brightness change on the lit base never shows: on `LOCATION.FLM` tick 6500, 22 m over water, every layer-1 fragment probed has a fog mix of 1 with `length(eye_pos)` at or past 20 km.
  The cause is unconfirmed; the ocean's fog is [#1362](https://github.com/neilsh/stunt-reel/issues/1362).
  `INTRO.FLM` holds layer-1 pixels only at 500 m, in ticks 2800 to 3075 of a render sampled every 25 ticks, and they change by at most one level.
- Detail 3 (facade bands) is dropped: the bands cannot tell a building from a cliff, a tree or a parked plane, and on INTRO ticks 3300 and 3400 they skip the large STUNT and ISLAND letters and land on trees.
- Ground grain stays, at double the first amplitude as the default (`ModernUniform::DETAIL_SCALE` 2.0, up to 10% on green ground; the first draft's 5% is scale 1).

Their code and shader paths are removed.

## The grey slope fix

At double amplitude the grey mountain face at the top left of `CTRY.FLM` tick 700 looked speckled.
Two causes: the grain had a 1% floor on any colour, so grey ground took it, and it was applied to the lit base before the fog mix without regard to the fog, so far fogged ground took it too.
Now the amplitude is 5% times a greenness ramp (`smoothstep(0.04, 0.12, g - max(r, b))`) with no floor, times one minus the fog mix, so grey slopes, runways and roads and fogged ground stay clean.

[`images/ctry-700-mountain-face-detail-crop.png`](images/ctry-700-mountain-face-detail-crop.png) is the top-left 320x160 of the tick-700 render at 2x: `--look modern`, `--detail` at double amplitude before the fix, and after it and the world anchoring below: the face is clean after, the grass keeps its grain.

## The grain swam

In the first LAND 0 to 200 clip the grain moved independently of the ground.
The noise was keyed on `eye_pos + modern.eye`, a world position, but `eye_pos` is interpolated from the facet's vertices' exact positions while the vertices are snapped to Mode 13h pixels: the interpolated point lies in the facet's plane but off the point the pixel shows, by a distance that grows with the facet's size and changes as the camera moves.
`modern_surface_point` in `mode13h.wgsl` now intersects the fragment's pixel ray (`pixel_ray` of its place in the view rectangle) with the facet's plane (its normal through `eye_pos`), and the grain and its fade key on that point; a facet with no normal keeps the interpolated `eye_pos`.
f32 precision was not the cause and is unchanged: the point is eye-relative until the eye is added, and the eye is a metres-scale f32.

[`images/land-0-200-detail-swimming-grain-df039dd.mp4`](images/land-0-200-detail-swimming-grain-df039dd.mp4) keeps the bug: `LAND.FLM` ticks 0 to 200, `--look modern --detail`, 480x300 on lavapipe, rendered from the tree of commit `df039dd` (the grain keyed on the interpolated vertex position), where the grain swims over the ground.
[`images/land-0-200-detail-anchored-grain.mp4`](images/land-0-200-detail-anchored-grain.mp4) is the same clip after the fix, the grain fixed to the ground.

Verification: the GPU test `the_grain_at_a_ground_point_matches_from_two_camera_positions` (`tests/gpu/modern.rs`) moves a camera 20 m along its own viewing ray over a flat green terrain quad, so the ground under the page's centre is the same world point from both positions, and requires the grain (`--detail` on over off, the middle 5x5 pixels) to agree within 1.5% for five view directions.
It failed before the fix (at the straight-ahead direction the grain was 0.9925 from about 86 m and 1.0148 from about 66 m) and passes after.

## Pictures

[`images/ctry-land-300-700-1100-0-detail-default.png`](images/ctry-land-300-700-1100-0-detail-default.png) is `CTRY.FLM` ticks 300, 700 and 1100 and `LAND.FLM` tick 0, each `--look modern` (left) and `--look modern --detail` (right) at the new default amplitude, rendered with `-o --software-only` on lavapipe at 640x400 from the tree of commit `0ade1e8`.
The grain shows on the grass, is weaker on the dark ground of CTRY tick 1100, and fades out toward the horizon.

The shimmer check is a moving clip of `LAND.FLM` ticks 0 to 200 (121 frames, 480x300, lavapipe), `--look modern` and `--look modern --detail`, rerendered after the anchoring fix.
The two committed clips under the swimming section are the same ticks with `--detail`, committed under [`NOTICE.md`](../../../NOTICE.md#illustrative-comparison-images-and-videos)'s video rule (#1365).
The `--look modern` clip without the detail is only in the data root's `scratch/1191-land-clip/` as `land-0-200-modern.mp4`.
