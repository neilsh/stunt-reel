# Journal: LOCATION's mountain chevron (#1684)

## 2026-12-03: the chevron is shape 0x644's tunnel roof, pulled in front by the slide

`[Bounded Observation]`

- **Question**: what draws the white chevron and the red marks on `location`'s left mountain at 1222 to 1299, which the capture shows plain grey.
- **Method**: `mise run frame -- --film location --ticks 1233,1266 --software-only` on cloud lavapipe at `main` `a9b2311`; the store's index, layer and shape planes read in the crop; `stuntreel sod-trace` of every shape in `LOCATION.ALL`; a temporary print of the placed meshes of shape 0x644 (`DBG_1684`, not committed), and a temporary switch dropping its faces 7 to 9.
- **Result**:
  - The shape plane holds the shape id plus one (`shaped` in `crates/stunt-render/src/mesh.rs`), so the issue's word `0x0645` is shape `0x0644` (1604), not 1605.
    Its stream draws faces 7 to 9 in `0xA5`, `0x96`, `0xA5` (165, 150, 165): the chevron's colours.
  - Shape 0x644 has one placement, at (-3328, 0, -1360); at tick 1233 the eye is 434 m off its -z side, 34.4 m up.
    Faces 7 to 9 (mesh ordinals 5 to 7) are a tunnel portal's roof on the +z side, its two legs running from the ground at x = ±64 up to the portal's top at y 31.6 to 32.5 m, just below the eye's height.
    Their facing gates hold, so the faces are drawn; geometrically the mountain's near face (161, mesh 2) lies about 100 m in front of them on the chevron's right leg, and the left leg lies in a gap of the shape's hull where a neighbouring mountain (shape 0x646) shows.
  - Dropping faces 7 to 9 leaves the chevron's 136 pixels as 161 of shape 0x644 (44 on its own face), 162 of shape 0x646 (22) and 150 of shape 0x642 (9), the capture's greys but for those 9.
  - The near face beats the roof in true depth, yet the roof wins on `main`: `playone_vertex` slides every world-mesh vertex along its snapped pixel's ray to the horizontal plane through it (`slide_normal`, [`truncated-vertices.md` § 2](../../../research/parity/drawing/truncated-vertices.md#2-the-slide-plane)).
    The roof's vertices lie 2 to 3 m below the eye 450 to 480 m off, so that ray grazes their plane; truncation toward the centre (the view is pitched down past them) moves them up to a pixel (about 0.004 rad) down, and the ray then meets the plane at roughly 260 m, in front of the near face.
    The diagnostic look, unsnapped, draws no chevron.
  - The red marks are another drawer: shape 0x295 (661, words `0x0296`), indices 18 and 20, which the slide bound below leaves.
- **Verdict**: control; the drawer and the cause are named, and the next entry tests a bound on the slide.
- **Lives in**: [`truncated-vertices.md` § 2](../../../research/parity/drawing/truncated-vertices.md#2-the-slide-plane).

## 2026-12-03: a world prop's slide that pulls a vertex nearer is bounded

- **Question**: does a world prop's vertex that the horizontal slide pulls much nearer than its own depth, kept at its snapped pixel and its own depth instead, remove the chevron and adopt?
- **Why not #1197's ruled-out bound**: that bound covered the whole world mesh, terrain included, and its losses (`balloon`, a far surface in the horizontal plane needing the whole slide) were terrain's; terrain now takes its depth per fragment from its own plane ([ADR 0059](../../../docs/adr/0059-terrain-takes-its-depth-per-fragment-from-its-own-plane.md)) and this bound touches only world props (`SCENERY_PROP`, no decal tie), and only a pull toward the eye.
- **Form** (`DBG_SLIDE_BOUND`, not committed; [`switches/DBG_SLIDE_BOUND.diff`](switches/DBG_SLIDE_BOUND.diff)): `0` is `main`; a value `b` under 100 keeps a world prop vertex on its snapped pixel at its own clip `z` and `w` when the slid point's view depth is under `b`% of its own.
- **Track**: heuristic; no `PLAYONE` rule stands behind it, since `PLAYONE` paints with no depth buffer and slides nothing.
- **Target frames**: `--target location:1222-1299`.
- **Command** (cloud lavapipe): `mise run sweep -- --var DBG_SLIDE_BOUND=0,50,70,90 --track heuristic --target location:1222-1299 --record work/2026-12/1684_location-mountain-chevron --topic "prop slide bound" --images work/2026-12/1684_location-mountain-chevron/images --crop 40,30,130,90 --jobs 4`.
- **Result** ([`sweeps/prop-slide-bound.toml`](sweeps/prop-slide-bound.toml)): `winner: none adopts (best DBG_SLIDE_BOUND=90: film means short of +0.002 each or +0.004 on one; target idx +0.0009, not above +0.010)`.

  | `DBG_SLIDE_BOUND` | ctry | intro | land | balloon | traintnl | bomb | location | target dSSIM | target dIdx | down >0.005 |
  |---|---|---|---|---|---|---|---|---|---|---|
  | `0` (`main`) | 0.9732 | 0.9599 | 0.9656 | 0.9502 | 0.9615 | 0.9674 | 0.9495 | | | |
  | `50` | 0.9732 | 0.9599 | 0.9657 | 0.9502 | 0.9615 | 0.9683 | 0.9497 | +0.0003 | +0.0000 | 0 |
  | `70` | 0.9726 | 0.9601 | 0.9657 | 0.9502 | 0.9615 | 0.9685 | 0.9498 | +0.0035 | +0.0006 | 1 |
  | `90` | 0.9723 | 0.9600 | 0.9657 | 0.9502 | 0.9614 | 0.9689 | 0.9498 | +0.0041 | +0.0009 | 11 |

  - `90` removes the chevron at 1233 and 1266 ([1233](images/location-1233-prop-slide-bound.png), [1266](images/location-1266-prop-slide-bound.png)) and lifts `bomb` by 0.0014, but lowers `ctry` by 0.0009.
  - `ctry` 661 (−0.0061; [picture](images/ctry-661-prop-slide-bound-guard.png)) loses props to terrain along the far horizon: there a flat prop's vertices, kept at their own depth, no longer tie with the ground and terrain around them, which the slide still pulls in.
  - `location` 276 (−0.0141; [picture](images/location-276-prop-slide-bound-guard.png)) is the actor's edge pixels, which the variant does not touch there; `[Hypothesis]` a prop under the actor moved.
  - The chevron is 100 to 300 pixels of a frame, so the target's index gain stays far under the +0.010 bar.
- **Verdict**: rejected by the adoption rule; the bound is too wide, catching far flat props, so the next round narrows it.
- **Lives in**: [`truncated-vertices.md` Ruled out](../../../research/parity/drawing/truncated-vertices.md#ruled-out).

## 2026-12-03: the bound narrowed to steep facets, or to raised vertices

- **Question**: does the bound adopt when it spares the flat props that tie with the ground: kept to the vertices of steep facets (more than about 26 degrees from horizontal, the `NEAR_HORIZONTAL` test `slide_normal` uses), or to vertices more than 1 m above the ground plane?
- **Form** (same switch, extended): `2bb` bounds only a steep facet's vertices at `bb`%; `3bb` only a vertex over 1 m above world height 0.
  The steep form leaves the chevron's flat middle face (150, about 17 pixels at 1233) to the slide.
  The diff's comment still describes the first round's both-ways code (100 and over), which this form no longer makes eligible.
- **Track**: heuristic. **Target frames**: `--target location:1222-1299`.
- **Command**: `mise run sweep -- --var DBG_SLIDE_BOUND=0,290,390,370 --track heuristic --target location:1222-1299 --record work/2026-12/1684_location-mountain-chevron --topic "prop slide bound narrowed" --images work/2026-12/1684_location-mountain-chevron/images --crop 40,30,130,90 --jobs 4 --no-build`.
- **Result** ([`sweeps/prop-slide-bound-narrowed.toml`](sweeps/prop-slide-bound-narrowed.toml)): `winner: none adopts (best DBG_SLIDE_BOUND=290: film means short of +0.002 each or +0.004 on one; target idx +0.0006, not above +0.010)`.

  | `DBG_SLIDE_BOUND` | ctry | intro | land | balloon | traintnl | bomb | location | target dSSIM | target dIdx | down >0.005 |
  |---|---|---|---|---|---|---|---|---|---|---|
  | `0` (`main`) | 0.9732 | 0.9599 | 0.9656 | 0.9502 | 0.9615 | 0.9674 | 0.9495 | | | |
  | `290` | 0.9730 | 0.9599 | 0.9657 | 0.9502 | 0.9614 | 0.9685 | 0.9497 | +0.0022 | +0.0006 | 3 |
  | `390` | 0.9733 | 0.9599 | 0.9657 | 0.9502 | 0.9615 | 0.9675 | 0.9498 | +0.0040 | +0.0006 | 0 |
  | `370` | 0.9732 | 0.9599 | 0.9657 | 0.9502 | 0.9614 | 0.9674 | 0.9498 | +0.0035 | +0.0006 | 0 |

  - `290` keeps most of `bomb`'s gain (+0.0011) but still lowers `ctry` (−0.0001) and `traintnl` (−0.0001), and `location` 276 (−0.0141) and 298 (−0.0073) fall as in the first round.
  - `390` moves no film mean by more than 0.0004 (`location` +0.0003, `ctry` +0.0001, `intro` −0.00003, its one fall) and no frame down by more than 0.005; it raises 16 frames by more than 0.005, target frames 1222, 1233 and 1255 by about 0.007 and 13 of `location` 3598 to 3752 by up to 0.0335 (3731), not examined (`[Hypothesis]`: another far raised prop the slide pulled in front); it draws none of the chevron at 1233 ([capture | `main` | `390`](images/location-1233-prop-slide-bound-390.png), from `mise run frame -- --film location --ticks 1233,1266 --var DBG_SLIDE_BOUND=0,390`).
    Sparing vertices within 1 m of the ground keeps the far flat props tied to the ground, which is what `ctry` 661 lost in the first round; `bomb`'s first-round gain goes with them.
  - On the heuristic track the bars cannot see a defect this size: the chevron's 100 to 300 pixels a frame give a target index gain of +0.0006, against +0.010.
- **Verdict**: rejected by the adoption rule, the second round in a row, so the loop stops (`loop-rules.md`); `390` is put to the owner for a waiver, as [ADR 0059](../../../docs/adr/0059-terrain-takes-its-depth-per-fragment-from-its-own-plane.md) was.
- **Lives in**: [`truncated-vertices.md`](../../../research/parity/drawing/truncated-vertices.md) § 2 and Ruled out.

## 2026-12-03: the raised-prop bound implemented, on the owner's waiver

- **Question**: does the renderer's own form of `DBG_SLIDE_BOUND=390` hold the chevron off and pin the case?
- **Method**: `held_prop_slide` in `mode13h.wgsl` ([ADR 0065](../../../docs/adr/0065-a-raised-world-prop-is-not-slid-far-toward-the-eye.md)), the prototype's conditions with no switch; `draw_order.rs`'s `a_raised_world_prop_behind_a_nearer_face_is_not_slid_in_front_of_it`, four ramps rising behind a wall to 0.5 to 1.25 m below the eye, run on lavapipe with the rule and with `PROP_SLIDE_PULL_MIN` set to 0.
- **Result**: with the rule the wall hides every ramp; with it off the ramps draw over the wall along rows 99 and 100, so the test fails on `main`'s slide.
- **Verdict**: adopted on the owner's waiver of the adoption bar (decision on #1684's thread, 2026-12-03); the lavapipe repin follows on the committed tree.
- **Lives in**: [ADR 0065](../../../docs/adr/0065-a-raised-world-prop-is-not-slid-far-toward-the-eye.md), [`truncated-vertices.md` § 2](../../../research/parity/drawing/truncated-vertices.md#2-the-slide-plane).

## 2026-12-03: a § 2 sentence moved out of `truncated-vertices.md` for its size budget

The note was at its 32 KiB budget, so this sentence, the worst frames of the GPU score of #1027's slide, moves here verbatim from § 2 to make room for #1684's finding:

> The worst frame of each film (seven of the 297 down by more than 0.005; the other 290 were not examined) differs mostly by pixels a pixel off along edges and lines; `location` 3334 (−0.0716) and `land` 617 (−0.0334) also lose a region: a wedge along `location`'s horizon ridge, and the band of a `land` hangar's wall that the capture draws and the PR covers; `land`'s is in § 3, and `location`'s frame is a cut-timing frame: its capture still shows the city shot our render has cut away from (§ 5), so that loss was measured against another shot.

- **Lives in**: this entry; [`truncated-vertices.md` § 2](../../../research/parity/drawing/truncated-vertices.md#2-the-slide-plane) keeps the score it qualifies and its sources.
