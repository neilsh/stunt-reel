# Journal

## 2026-12-01: the flag, and the tests that assumed snapped planes

- **Question**: can one uniform flag draw the viewer looks unsnapped, the parity look untouched, and which tests named snapping?
- **Method**: `ModernUniform::raster` (`camera.rs`), set to `[1, 0, 0, 0]` by `for_view` alone and read by `unsnapped()` in `mode13h.wgsl`, gating `playone_vertex`, `snap_edges`, `snap_disc`, `sphere_corner`'s box, `vs_terrain`'s plane and `modern_disc`'s radius-0 centre; `mise run test-gpu` on lavapipe in a cloud session, on `d27cf3d` plus the change.
- **Result**: the first run failed 18 of the 147 GPU tests it ran (one more ignored).
  Fifteen compared a viewer look's index, layer and shape planes, or a block's square, with the parity look's pixel for pixel; they now allow a difference within a Mode 13h pixel and one page pixel more of an edge of the parity planes (`assert_planes_match_off_edges` in `tests/gpu/common`), except the grain's, which now compares the modern look with and without `--detail`.
  Three label and shadow tests failed because `shadow.wgsl` and `labels.wgsl` declare the uniform's first eleven vec4 fields as one array before `view`; with `raster` they are twelve, and `camera.rs`'s `only_the_viewer_looks_draw_unsnapped` now pins `view` at byte 192.
  A block's square centred like a disc's sat half a Mode 13h pixel low, so `sphere_corner` places a block's box about the middle of its centre pixel.
  After those changes every GPU test passes (148, and one ignored) (the decal and tile ties of `draw_order.rs` now in all three looks, and three new tests: `camera.rs`'s `only_the_viewer_looks_draw_unsnapped`, a 1280x960 edge moving a page pixel per quarter Mode 13h pixel of eye motion, and a viewer look's `OP_PERFDISK` covering its true disc).
- **Verdict**: adopted.

## 2026-12-01: the Mode 13h look is byte-identical on the spike's seven stills

- **Question**: does the flag leave the parity look's pictures unchanged?
- **Method**: [`scripts/stills.py`](scripts/stills.py): `stuntreel --headless --look mode13h --software-only -o` at 320x200, 185 view rows, on each reference film's pinned archive, once with `mise run build-at -- origin/main` (`d27cf3d`) and once with this branch's release build; sha256 of each PNG.
- **Result**: [`stills.txt`](stills.txt): `ctry` 300, `intro` 1340, `land` 200, `balloon` 540, `traintnl` 1145, `bomb` 300 and `location` 2050 are byte-identical.
- **Verdict**: control holds.

## 2026-12-01: `location`'s shore against the capture

- **Question**: does the unsnapped shore at `location` 6450 to 6550 match `PLAYONE`'s (the plan's probe, rerun)?
- **Method**: `mise run frame -- --film location --ticks 6469,6480,6524,6535,6546 --software-only`, once on this branch (the Mode 13h look, snapped) and once with `unsnapped()` returning `true`, not committed (every vertex of the Mode 13h look unsnapped, terrain's plane depth and the disc snaps off as well); [`scripts/shore.py`](scripts/shore.py) reads the lowest view row (of 185) that is not ocean (index 208) in columns 40 and 80 of each store and of `vault-location`'s captured page at the same film tick.
- **Result**: [`shore-table.md`](shore-table.md):

  | tick | capture | snapped (today) | unsnapped |
  |---|---|---|---|
  | 6469 | 101, 69 | 114, 81 | 101, 68 |
  | 6480 | 96, 69 | 105, 75 | 95, 68 |
  | 6524 | 95, 68 | 105, 75 | 94, 67 |
  | 6535 | 94, 68 | 108, 77 | 94, 67 |
  | 6546 | 95, 69 | 108, 77 | 94, 67 |

  Unsnapped lies within one row of the capture in nine of the ten readings and two rows in the tenth (6546, column 80); snapped overshoots by 9 to 14 rows in column 40 and 6 to 12 in column 80.
  The sheet [`location-6535-capture-snapped-unsnapped.png`](images/location-6535-capture-snapped-unsnapped.png) (capture, snapped, unsnapped; [`scripts/strip.py`](scripts/strip.py)) shows the left shore's terrain mismatch falling from 1,564 pixels to 347.
  The planner's run on the issue turned off only `playone_vertex` and `snap_edges`, and its unsnapped column 40 read 104 at 6469 where this run reads 101; its other figures agree.
- **Verdict**: at these ticks the unsnapped Mode 13h look matches the capture, so the shore the spike called lost is extra land the snapping adds; the viewer looks need no shore fix (Neil's decision on the plan), and the parity look's overshoot is #1496.

## 2026-12-01: 1280x960 clips, `main` against the branch

- **Question**: do the viewer looks move smoothly on a large page?
- **Method**: [`scripts/clips.py`](scripts/clips.py): `stuntreel --look modern --software-only --width 1280 --height 960 --video` from `main` (`d27cf3d`) and from the branch, joined side by side with `ffmpeg`'s `hstack`.
- **Result**: [`ctry-286-366-1280x960-main-left-unsnapped-right.mp4`](images/ctry-286-366-1280x960-main-left-unsnapped-right.mp4) and [`location-6450-6550-1280x960-main-left-unsnapped-right.mp4`](images/location-6450-6550-1280x960-main-left-unsnapped-right.mp4): by eye, edges on the right move smoothly where the left steps; `ctry`'s hill fins no longer show along the hill's foot, and `location`'s left shore is the narrower one the capture shows.
- **Verdict**: adopted.
