# Journal: LOCATION's goalposts in the modern look (#3923)

## 2027-01-01: the back-face outline cull drops the game's narrow bars

- **Question**: why #3866 removed the goalposts at `location` tick 4753, and why removing its shader cull did not bring them back.
- **Method**: `main` `02e24ac`, Ubuntu 24.04 lavapipe, `corpus/stuntisl/VAULT/LOCATION.FLM` with the film's `LOCATION.ALL`, `stuntreel --headless --at-ticks 4753 --width 320 --height 200 --viewport-rows 185 --software-only --look modern`, with temporary shader edits and a temporary filter that drew one shared mesh's outline at a time and printed its triangles.
- **Result**:
  - The cull has two places: `segment_quad`'s `edge_facing < 0.0` and the `looks_away` early exit that #3873 added.
    Removing only the first leaves the goalposts out; removing both brings them back, with or without `EDGE_FACING_PULL`.
  - The bars are shared meshes of two triangles each, 0.125 m across.
    Of those printed, the ones that put pixels on the page with the cull off (an upright facing `-x`, a crossbar face facing `-y`) put none there with it on: their computed normals point away from the eye.
  - Why the game draws those faces was not traced.
- **Verdict**: adopted: in a shared mesh of the game's, a vertex whose triangles are all under 0.25 m across gets the two-sided flag on its outline copy (`bar_corners`).
  Our own meshes keep the cull.
  At tick 4753 the goalposts return and the Mode 13h frame is byte-identical.
  At tick 6090 the modern frame at 320x200 differs from before on 237 pixels by more than 8, and with `--force-open-models` at 1280x960 (#3686's wires) it does not differ.
  The GPU test `a_games_strip_thinner_than_a_pixel_draws_though_its_normal_points_away` drew 0 pixels against 328 before.
- **Lives in**: [`docs/modern-look.md`](../../../docs/modern-look.md).

Original, before and after:

![LOCATION tick 4753 goalposts: original, before, after](./images/location-4753-goalposts.png)
