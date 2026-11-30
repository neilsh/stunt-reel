# Journal: tie-free placement (#1241)

## 2026-11-29: the three rules as renderer behaviour, and their tests

- **Question**: do #1239's three probe switches (`DBG_SNAP=-4,-4 DBG_MAJOR=1 DBG_QUAD_OWN=apex`, [`DBG_TIES.diff`](../1125_class-agreement-regression/switches/DBG_TIES.diff)) hold as default renderer behaviour, each pinned by a test that fails without it?
- **Method**: `mode13h.wgsl` at `636b5a87`: `VERTEX_BIAS` (4/256 pixel) taken off both coordinates of the pixel centre in `playone_vertex` and `snap_edges`; `widen_line` takes a line x-major when `|dx| - |dy|` is at least minus a quarter pixel; the outline cull's apex is `camera.rotation_proj * apex_eye`, its own projection.
  Three GPU tests in `crates/stunt-render/tests/gpu/lines.rs`, run with `mise run test-gpu` on the RTX 4070 Laptop GPU, first with all three rules, then with each rule put back as on `main` in turn.
  - `a_terrain_edge_through_pixel_centres_fills_the_same_pixels_on_any_rasteriser`: a terrain triangle (no outline) with an edge sloping half a pixel per column between placed corners, its fill compared with an exact integer inside test of the biased corners.
  - `a_diagonal_line_covers_its_diagonal_and_nothing_else`: 112 `ZLINETO` lines at 45 degrees, 9 to 14 pixels long, in the four diagonal directions across the view.
  - `a_sliver_facing_away_that_placement_flattens_draws_no_outline`: a triangle 40 pixels wide and 0.9 high whose corners all truncate to one row; facing away it must draw nothing, facing the eye its row.
- **Result**: with all three rules every test of the `gpu` binary passes (109, 1 ignored).
  Each new test fails with its own rule put back and passes with the other two put back:
  - without the bias, the fill takes the 10 pixel centres on the sloping edge, `(140, 107)` to `(158, 116)`, that the bias leaves out;
  - with `|dx| >= |dy|`, 8 of the 112 lines leave their diagonal: 4 draw nothing, and 4 draw one pixel beside it, one pixel short (101 pixels missing, 41 beside);
  - with the placed apex, the sliver facing away draws its 41-pixel row.
  A first draft of the bias test drew a line sloping half a pixel per column instead of a fill, which could not test the bias: the outline quad's sides run from half a pixel before one end to half a pixel past the other, so they pass through no pixel centre.
  A 45-degree line covers its diagonal when both ends orient its quad alike, either way (worked exactly over the quad's corners), so the diagonal test draws many lines for some end's rounding to disagree.
- **Verdict**: control; the round's sweep is the next entry.
- **Lives in**: [`lavapipe-pixel-centres.md`](../../../research/parity/lavapipe-pixel-centres.md) section 4.

## 2026-11-29: the seven-film adoption sweep

- **Question**: does the placement adopt under the parity loop's adoption rule on the canonical lavapipe?
- **Method**: on the WSL Ubuntu 24.04 lavapipe, the clone at `636b5a87` with a temporary switch (`DBG_TIES=0` puts back `main`'s three lines of `mode13h.wgsl`, uncommitted), every reference film:
  `mise run sweep -- --var DBG_TIES=0,1 --track heuristic --record work/2026-11/1241_tie-free-placement --topic "tie-free placement" --target land:525-532 --images work/2026-11/1241_tie-free-placement/images --keep-best`.
  - **Track**: heuristic; the x-major diagonal follows `0x7511`'s `|dx| >= |dy|` (`sod-vm-lines-spans.md` section 8.10), but the bias and the cull apex reproduce no rule read out of `PLAYONE.EXE`.
  - **Target**: `--target land:525-532`, LAND's ticks whose dotted streaks in a tree's colours the capture lacks (`lavapipe-pixel-centres.md` section 3).
  - **Movement and gap**: `DBG_TIES=0` and then the placement through `mise run parity -- --software-only` in the same clone, `mise run parity-residue` over the two render trees, and `mise run parity` on the RTX 4070 Laptop GPU (driver 621.40) on `main` `834b50c0` and on `636b5a87`; figures in [`movement.txt`](movement.txt).
- **Result** ([`sweeps/tie-free-placement.toml`](sweeps/tie-free-placement.toml); `mise run judge -- --recheck` prints the same winner line):
  - `winner: none adopts (best DBG_TIES=1: film means short of +0.002 each or +0.004 on one; target branch needs 3 scored target frames, has 1)`.
  - The baseline reproduces `expected/lavapipe.toml`'s pins on `main` (CTRY 0.9477278, LAND 0.9417960).
  - SSIM changes by +0.0001 (CTRY), +0.0005 (INTRO), -0.0003 (LAND), +0.0006 (BALLOON), +0.0007 (TRAINTNL), +0.0011 (BOMB) and +0.0006 (LOCATION), mask IoU by -0.0001 to +0.0003: no film reaches +0.002, none falls by 0.002, and the capture scores one tick of LAND 525 to 532, 529, which rises by 0.0060 in SSIM and 0.0050 in index agreement.
  - Each sweep still runs left to right: the capture, `DBG_TIES=0` (`main`'s placement), `DBG_TIES=1`, both renders from the WSL clone at `636b5a87` under the switch.
  - 22 frames fall by more than 0.005, the worst -0.0095: 15 of LAND's 17 frames from 12 to 188 and 639, BOMB 3312 and 3455 to 3477, LOCATION 3697 and 6458.
    At the three the sweep pictures, the index mismatch rises on terrain or prop pixels, by what the render drew there: LAND 34 from 3.0% to 3.1%, terrain pixels 283 to 350 ([still](images/land-34-tie-free-placement-guard.png)); BOMB 3477 3.3% to 3.4%, prop pixels 860 to 949 ([still](images/bomb-3477-tie-free-placement-guard.png)); LOCATION 3697 5.7% to 5.8%, terrain pixels 386 to 456 ([still](images/location-3697-tie-free-placement-guard.png)).
    `[Hypothesis]`, not traced: edges a sixty-fourth of a pixel up and left of where they were land on the other side of some pixel centres, and at these ticks more of those centres are ones the capture fills with the neighbouring polygon.
  - LAND 529's streaks are gone ([still](images/land-529-tie-free-placement.png)); its actor class falls from 4,392 mismatched pixels to 4,029.
  - **Movement** on lavapipe, mean index-plane pixels differing per tick: CTRY 88.2, INTRO 66.0, LAND 154.2, BALLOON 115.9, TRAINTNL 96.6, BOMB 131.7, LOCATION 129.3; the most at one tick is LAND 531's 719.
    The captured tick moving most per film is pictured, capture then `main`'s placement then the new one, both renders from the WSL clone at `636b5a87` under the switch: [LAND 529](images/land-529-most-moved.png) (561 pixels), [LOCATION 2884](images/location-2884-most-moved.png) (603), [TRAINTNL 1002](images/traintnl-1002-most-moved.png) (503), [BOMB 2949](images/bomb-2949-most-moved.png) (434), [INTRO 1068](images/intro-1068-most-moved.png) (307), [CTRY 958](images/ctry-958-most-moved.png) (259) and [BALLOON 947](images/balloon-947-most-moved.png) (242).
  - **GPU minus lavapipe** SSIM per film with the placement: +0.00008 on BALLOON and +0.00001 on LAND, the other five under 0.000005 either way, against -0.00003 (LOCATION) to +0.00043 (BOMB) on `main`.
  - The three new tests pass on the same lavapipe (`STUNT_REQUIRE_GPU=1`).
- **Verdict**: rejected by the adoption rule's heuristic track: no film mean reaches its bar, and the target branch has one scored target frame of the three it needs.
  The rule reverts a rejected change, so the branch reverts `636b5a87`; the change is kept as [`switches/placement.diff`](switches/placement.diff).
  Whether to land it anyway, for class agreement rather than fidelity, is the owner's call (Open question 1).
- **Lives in**: [`lavapipe-pixel-centres.md`](../../../research/parity/lavapipe-pixel-centres.md) section 4 and Open questions 1 and 4.
