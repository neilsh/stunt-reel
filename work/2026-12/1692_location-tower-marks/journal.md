# Journal: LOCATION's red marks above the left mountain (#1692)

## 2026-12-03: the marks are a bridge tower behind the mountain, which the slide pushes back past it

`[Bounded Observation]`

- **Question**: which faces draw the red marks above `location`'s left mountain at 1222 to 1299, and why `PLAYONE` shows the mountain's grey there.
- **Method**: on cloud lavapipe at `main` `db9feda`, `mise run frame -- --film location --ticks 1233,1266 --crop 60,40,100,80 --scale 4 --software-only`, with temporary switches (not committed); the store's shape plane read over columns 70 to 78, rows 43 to 52; `stuntreel shape-views` of shapes 0x295 and 0x644; a temporary print of their placements.
- **Result**:
  - The marks are still drawn on `main` after #1684 and #1685: at 1233, 22 prop pixels differ from the capture in the crop, 6 of them the marks, in shape word `0x0296` (shape 0x295) over the mountain's `0x0645` (shape 0x644).
  - Shape 0x295 is a suspension-bridge tower, a tall red frame with two spheres on top; it stands at (-3328, 0, -1092), 268 m beyond the mountain's centre (-3328, 0, -1360) on the same x, so about 700 m from the eye, which is 434 m off the mountain's -z side ([#1684's journal](../1684_location-mountain-chevron/journal.md)).
    The marks are its legs showing through the mountain.
  - H1 of the plan, the rank-sphere depth, is ruled out: 0x295 has 2 spheres in 141 places, so it is not list-ranked, and zeroing every world prop's `list_rank` changes nothing in the crop.
  - Keeping every world prop vertex at its snapped pixel and its own depth removes the marks; holding only the vertices the slide pulls nearer (ADR 0065's rule without its 1 m or decal-tie conditions, or with its pull bound at 100%) leaves them.
    Holding only those the slide pushes farther than their own depth removes them all; farther than 111% leaves one pixel, farther than 150% leaves them.
    After the push hold the shape plane over the marks reads `0x0645`, the mountain.
  - So the mountain's near face, not the tower, moves: `playone_vertex` slides a world prop vertex along its snapped pixel's ray to the horizontal plane through it, and where truncation toward the centre moves a vertex just above the eye's height down toward it (the view pitched down past it), that ray meets the plane far beyond the vertex; the face's depth, interpolated from such a vertex, passes behind the tower.
    This is the mirror of #1684's chevron, which ADR 0065 bounds only toward the eye.
    Which of the mountain's vertices is pushed was not printed (`[Hypothesis]`: one of its near face's upper corners); the GPU test of the implementation entry reproduces the mechanism.
- **Verdict**: control; the drawer and the cause are named, and the next entry tests a bound on the push.
- **Lives in**: [`raised-prop-slide.md`](../../../research/parity/drawing/raised-prop-slide.md) § 3.

## 2026-12-03: a raised world prop's slide that pushes a vertex farther is bounded

- **Question**: does ADR 0065's hold, applied also to a vertex the slide pushes farther than a share of its own depth, remove the marks and adopt?
- **Form** (`DBG_PUSH`, not committed; [`switches/DBG_PUSH.diff`](switches/DBG_PUSH.diff)): `0` is `main`; a value `p` holds a raised world prop vertex in no decal tie (`held_prop_slide`'s other conditions) at its snapped pixel and its own depth also when the slid point's view depth is over `p`% of its own.
- **Track**: heuristic; `PLAYONE` paints with no depth buffer and slides nothing, so no rule stands behind it.
- **Target frames**: `--target location:1222-1299`.
- **Command** (cloud lavapipe): `mise run sweep -- --var DBG_PUSH=0,150,120,111,105 --track heuristic --target location:1222-1299 --record work/2026-12/1692_location-tower-marks --topic "prop slide push bound" --images work/2026-12/1692_location-tower-marks/images --crop 40,30,130,90 --jobs 4`.
- **Result** ([`sweeps/prop-slide-push-bound.toml`](sweeps/prop-slide-push-bound.toml)): `winner: none adopts (best DBG_PUSH=105: film means short of +0.002 each or +0.004 on one; target idx +0.0001, not above +0.010)`.

  | `DBG_PUSH` | ctry | intro | land | balloon | traintnl | bomb | location | target dSSIM | target dIdx | down >0.005 |
  |---|---|---|---|---|---|---|---|---|---|---|
  | `0` (`main`) | 0.9737 | 0.9637 | 0.9717 | 0.9584 | 0.9625 | 0.9681 | 0.9509 | | | |
  | `150` | 0.9745 | 0.9638 | 0.9717 | 0.9584 | 0.9630 | 0.9688 | 0.9510 | +0.0000 | +0.0000 | 0 |
  | `120` | 0.9747 | 0.9640 | 0.9717 | 0.9584 | 0.9631 | 0.9690 | 0.9511 | +0.0001 | +0.0000 | 0 |
  | `111` | 0.9747 | 0.9640 | 0.9718 | 0.9584 | 0.9630 | 0.9692 | 0.9511 | +0.0001 | +0.0001 | 0 |
  | `105` | 0.9748 | 0.9640 | 0.9720 | 0.9584 | 0.9632 | 0.9694 | 0.9511 | +0.0004 | +0.0001 | 0 |

  - `105` raises six films and lowers none: `ctry` +0.0011, `bomb` +0.0013, `traintnl` +0.0007, `intro` +0.0004, `land` +0.0002, `location` +0.0002, `balloon` level.
    52 frames rise by more than 0.005 (`bomb` 29 up to +0.0142, `ctry` 7 up to +0.0112, `intro` 7, `traintnl` 7, `location` 2), not examined one by one (`[Hypothesis]`: other far raised props whose faces the slide had pushed behind what they hide); the worst frame is `location` 5996 at −0.0018, and no frame falls by more than 0.005.
  - The marks are gone at 1233 and 1266 under `105`.
  - Each film's gain is under the +0.002 bar, and the marks are under 10 pixels a frame, so the target index gain (+0.0001) is far under +0.010.
- **Verdict**: rejected by the adoption rule.
- **Lives in**: [`raised-prop-slide.md`](../../../research/parity/drawing/raised-prop-slide.md) § 3.

## 2026-12-03: the push bound tightened to 100% and 102%

- **Question**: does a tighter push bound, holding every raised vertex the slide pushes farther at all, or by over 2%, reach a heuristic bar the 5% bound missed?
- **Form**: the same switch, [`switches/DBG_PUSH.diff`](switches/DBG_PUSH.diff).
- **Track**: heuristic. **Target frames**: `--target location:1222-1299`.
- **Command**: `mise run sweep -- --var DBG_PUSH=0,100,102,105 --track heuristic --target location:1222-1299 --record work/2026-12/1692_location-tower-marks --topic "prop slide push bound tightened" --images build/scratch/1692-sweep2 --crop 40,30,130,90 --jobs 4 --no-build`.
- **Result** ([`sweeps/prop-slide-push-bound-tightened.toml`](sweeps/prop-slide-push-bound-tightened.toml)): `winner: none adopts (best DBG_PUSH=100: film means short of +0.002 each or +0.004 on one; target idx +0.0001, not above +0.010)`.

  | `DBG_PUSH` | ctry | intro | land | balloon | traintnl | bomb | location | target dSSIM | target dIdx | worst frame | down >0.005 |
  |---|---|---|---|---|---|---|---|---|---|---|---|
  | `0` (`main`) | 0.9737 | 0.9637 | 0.9717 | 0.9584 | 0.9625 | 0.9681 | 0.9509 | | | | |
  | `100` | 0.9749 | 0.9639 | 0.9723 | 0.9584 | 0.9634 | 0.9695 | 0.9511 | +0.0004 | +0.0001 | −0.0101 | 24 |
  | `102` | 0.9748 | 0.9640 | 0.9722 | 0.9584 | 0.9633 | 0.9695 | 0.9512 | +0.0004 | +0.0001 | −0.0024 | 0 |
  | `105` | 0.9748 | 0.9640 | 0.9720 | 0.9584 | 0.9632 | 0.9694 | 0.9511 | +0.0004 | +0.0001 | −0.0018 | 0 |

  - `102` raises six films and lowers none: `bomb` +0.0014, `ctry` +0.0011, `traintnl` +0.0008, `land` +0.0004, `intro` +0.0003, `location` +0.0002, `balloon` level; no frame falls by more than 0.005 (worst `bomb` 3334, −0.0024).
    55 frames rise by more than 0.005 (`bomb` 31, `ctry` 7, `intro` 7, `traintnl` 8, `location` 2), not examined (`[Hypothesis]` as for `105`).
  - Under `102` the marks are gone at 1233 and 1266 ([1233](images/location-1233-prop-slide-push-102.png), [1266](images/location-1266-prop-slide-push-102.png): capture, `main`, `102`, from `mise run frame -- --film location --ticks 1233,1266 --crop 40,30,130,90 --scale 4 --software-only --var DBG_PUSH=0,102`).
  - `100` scores above `102` on `ctry`, `land`, `traintnl` and `bomb` and below it on `intro` and `location`, and lowers 24 `location` frames by 0.0050 to 0.0101 (7272 worst, in runs at 2201 to 2223, 3819 to 3950, 6073 to 6106 and 7206 to 7525, and 4302 alone), not examined; `[Hypothesis]`: vertices the slide pushes back by a hair, which held at their own depth lose a tie with a neighbour that still slides.
- **Verdict**: rejected by the adoption rule, the second round in a row, so the loop stops (`loop-rules.md`); `102` is put to the owner for a waiver, as ADR 0065 was.
- **Lives in**: [`raised-prop-slide.md`](../../../research/parity/drawing/raised-prop-slide.md) § 3 and Ruled out.

## 2026-12-03: the push bound implemented, on the owner's waiver

- **Question**: does the renderer's own form of `DBG_PUSH=102` hold the marks off and pin the case?
- **Method**: `PROP_SLIDE_PUSH_MAX` (1.02) beside `PROP_SLIDE_PULL_MIN` in `held_prop_slide` (`mode13h.wgsl`, [ADR 0065](../../../docs/adr/0065-a-raised-world-prop-is-not-slid-far-toward-the-eye.md) as amended), no switch; `draw_order.rs`'s `a_raised_world_prop_in_front_of_a_farther_face_is_not_slid_behind_it`, sixteen ramps rising to 0.1 to 1.6 m above the eye 350 m off in front of a tower 650 m off, run on lavapipe with the bound and with `PROP_SLIDE_PUSH_MAX` set to 1e9.
  A first form of the test, with the ramps' tops just below the eye under a view pitched up, passed with the bound off: truncation there moves a top by at most half a pixel toward the centre, too little to graze.
- **Result**: with the bound the ramps hide the tower; with it off the tower shows over the ramps along row 103, so the test fails on the unbounded push.
- **Verdict**: adopted on the owner's waiver of the adoption bar; the lavapipe repin follows on the committed tree.
- **Lives in**: [ADR 0065](../../../docs/adr/0065-a-raised-world-prop-is-not-slid-far-toward-the-eye.md), [`raised-prop-slide.md`](../../../research/parity/drawing/raised-prop-slide.md) § 3.
