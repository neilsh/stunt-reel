# Journal: LOCATION's goalposts in the modern look (#3923)

## 2027-01-01: the back-face outline cull drops the game's narrow bars

- **Question**: why #3866 removed the goalposts at `location` tick 4753, and why removing its shader cull did not bring them back.
- **Method**: `main` `b3f34ad`, Ubuntu 24.04 lavapipe, `corpus/stuntisl/VAULT/LOCATION.FLM` with the film's `LOCATION.ALL`, `stuntreel --headless --at-ticks 4753 --width 320 --height 200 --viewport-rows 185 --software-only --look modern`, with temporary shader edits and a temporary filter that drew one shared mesh's outline at a time and printed its triangles.
- **Result**:
  - The cull has two places: `segment_quad`'s `edge_facing < 0.0` and the `looks_away` early exit that #3901 (`67444fa`) added; its parent has only the first.
    Removing only the first leaves the goalposts out; removing both brings them back, with or without `EDGE_FACING_PULL`.
  - The bars are shared meshes of two triangles each, 0.125 m across.
    Of those printed, the ones that put pixels on the page with the cull off (an upright facing `-x`, a crossbar face facing `-y`) put none there with it on: their computed normals point away from the eye.
  - Why the game draws those faces was not traced.
- **Verdict**: rejected by the next entry: in a shared mesh of the game's, a vertex whose triangles are all under 0.25 m across got the two-sided flag on its outline copy (commit `b8884e9`).
- **Lives in**: [`docs/modern-look.md`](../../../docs/modern-look.md).

## 2027-01-01: only a bar the shape holds once for each side is exempt

- **Question**: review found the narrow-face rule drawing pale bars under two lintels of the standing stones at `location` tick 6090; what tells a goalpost's bar from them.
- **Method**: the same build and inputs, comparing against `02e24ac` at tick 6090 at 320x200 and at 1280x960.
- **Result**: requiring every corner of a mesh to be narrow kept the lintel bars.
  The goalposts' bars are pairs of meshes of one shape with the same corner places, one for each side.
  Marking only faces whose shape holds another over the very same corner places kept the goalposts but lost the small foot under the far crossbar, a box 0.25 m by 0.125 m whose sides are apart, not coincident.
- **Verdict**: adopted: a face of the game's under 0.25 m across is marked when its shape holds another such face with every corner within 0.25 m (`bar_sides`).
  At tick 4753 the goalposts and their feet show and the Mode 13h frame is byte-identical.
  At tick 6090 the modern frame is identical to `02e24ac`'s at both sizes.
  The GPU test `a_games_two_sided_bar_draws_though_the_normal_on_the_eyes_side_points_away` drew 0 pixels against 160 without the mark.
- **Lives in**: [`docs/modern-look.md`](../../../docs/modern-look.md).

Original, ours before (`b3f34ad`) and ours after (rendered at `b8884e9`, whose crop is pixel-identical under this rule):

![LOCATION tick 4753 goalposts: original, before, after](./images/location-4753-goalposts.png)
