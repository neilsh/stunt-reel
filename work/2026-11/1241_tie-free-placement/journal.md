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
- **Lives in**: [`lavapipe-pixel-centres.md`](../../../research/parity/lavapipe/lavapipe-pixel-centres.md) section 4.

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
  Whether to land it anyway, for class agreement rather than fidelity, is the owner's call (the note's Open question 1 then; settled 2026-11-29, two entries below).
- **Lives in**: [`lavapipe-pixel-centres.md`](../../../research/parity/lavapipe/lavapipe-pixel-centres.md) section 4 and Open questions.

## 2026-11-29: what the placement's three rules each do, by spike

- **Question**: which of the three rules makes each change the sweep pictured, and is there a cull that keeps LAND 529's gain without LAND's falls?
- **Method**: an uncommitted `DBG_SPIKE` switch on `main`'s `crates` (`56467c88`), one variant per value: 0 `main`; 1 the cull apex on its own projection only; 2 the PR's placement (bias, x-major diagonals, apex); 3 as 2 with the slide's miss test on the unbiased centre; 4 as 2 with the bias down and right (`+4/256`); 5 as 3 with terrain (`snap_edges`) unbiased; 6 the outline cull on all three corners' own projections; 7 the bias and x-major diagonals with 6's cull.
  Single ticks on the RTX 4070 Laptop GPU with `mise run frame -- --var DBG_SPIKE=...`, mismatched pixels against the capture in each region the sweep's stills showed; then every reference film for variants 0, 1, 6 and 7 with `mise run parity` on the GPU and `mise run parity -- --software-only` on the canonical lavapipe (WSL, the clone at `b8597d3b` with the switch), judged against variant 0 with `mise run judge -- --track heuristic --target land:525-532`, and each class's render trees compared with `mise run parity-residue`.
- **Result**:
  - Pixels mismatched against the capture in each region, variants 0 / 1 / 2 / 6 / 7: LAND 529, whole frame, 9362 / 9162 / 9133 / 9156 / 9129; LAND 34's runway row 17 / 68 / 67 / 17 / 16; TRAINTNL 1002's arch 388 / 388 / 155 / 388 / 155; INTRO 1068's row 81 146 / 146 / 239 / 146 / 239; BOMB 3477 282 / – / 357 / 280 / 354; LOCATION 3697 456 / – / 557 / 456 / 557.
    Variant 3 draws those four ticks pixel for pixel as 2 does, and 5 within 5 mismatched pixels of 2's; variant 4 keeps INTRO's and LAND 34's rows and loses TRAINTNL's and LAND 529's gains.
  - Lavapipe SSIM, variants 0 / 1 / 6 / 7: CTRY 0.9477 / 0.9477 / 0.9478 / 0.9479, INTRO 0.9247 / 0.9249 / 0.9250 / 0.9253, LAND 0.9418 / 0.9412 / 0.9425 / 0.9428, BALLOON 0.9091 / 0.9093 / 0.9093 / 0.9097, TRAINTNL 0.9221 / 0.9220 / 0.9221 / 0.9228, BOMB 0.9216 / 0.9224 / 0.9224 / 0.9227, LOCATION 0.9207 / 0.9207 / 0.9208 / 0.9214; frames falling by more than 0.005: 16 (LAND 12 to 188 and 639, -0.0082 at most), 0, and 6 (BOMB 3312 and 3455 to 3477, LOCATION 3697 and 6458); each `none adopts`.
    On the GPU the same judgement gives the same verdicts, with 16, 0 and 5 frames falling by more than 0.005 (BOMB 3312 not among them).
  - GPU against lavapipe, mean differing index-plane pixels per tick, variants 0 / 1 / 6 / 7: CTRY 8.9 / 7.8 / 8.9 / 3.4, INTRO 12.3 / 10.7 / 10.7 / 1.0, LAND 50.1 / 18.9 / 19.1 / 1.5, BALLOON 54.6 / 38.7 / 38.8 / 3.5, TRAINTNL 8.4 / 8.1 / 8.2 / 2.0, BOMB 20.9 / 11.3 / 11.4 / 1.3, LOCATION 7.6 / 7.0 / 7.0 / 2.0; LAND's ticks over 500 pixels, 6 on `main`, are none on 1, 6 and 7.
- **Verdict**: the cull apex on its own projection causes the placement's 16 LAND falls, at the bottom row of LAND 34's runway; the bias with the x-major diagonals causes the other six, not split between the two, which fit the bottom rows of decals and terrain a uniform shift up and left leaves out, and the bias's direction INTRO 1068's lost horizon row (variant 4 keeps it); the slide's miss test is ruled out as INTRO's cause.
  The cull on all three own projections (6) keeps LAND 529's gain and LAND's agreement with no frame falling by 0.005.
  The owner chose it over the placement (2026-11-29): it is built and swept in the next entry; the bias stays out.
- **Lives in**: [`lavapipe-pixel-centres.md`](../../../research/parity/lavapipe/lavapipe-pixel-centres.md) section 4 and Ruled out.

## 2026-11-29: the outline cull on the polygon's own projections, swept

- **Question**: does the outline cull on all three corners' own projections adopt under the adoption rule, and does the owner land it if it does not?
- **Method**: `72a98c0a` (`crates` `c27cc960`) makes the cull renderer behaviour, with three GPU tests in `crates/stunt-render/tests/gpu/lines.rs`, and the canonical lavapipe sweeps it against `main`'s cull with a temporary switch (`DBG_CULL=0` puts back the placed points, uncommitted):
  `mise run sweep -- --var DBG_CULL=0,1 --track heuristic --record work/2026-11/1241_tie-free-placement --topic "own-projection cull" --target land:525-532 --images work/2026-11/1241_tie-free-placement/images`.
  - **Track**: heuristic; `PLAYONE` has no per-polygon facing test (`sod-vm-lines-spans.md` section 8.12), so no rule read out of `PLAYONE.EXE` is reproduced, though its `REJ` gate (`0x9567`) tests facing on unprojected points too.
  - **Target**: LAND 525 to 532, the streaks the cull removes.
  - **Tests**: `a_sliver_facing_away_that_placement_flattens_draws_no_outline` (#1239's sliver), `a_thin_polygon_facing_away_draws_no_outline_when_placement_crosses_its_apex` (a polygon whose placed long edge crosses its apex) and #1027's `a_polygon_within_one_pixel_draws_it_only_facing_the_eye`, which drew its pixel whichever way it wound; each fails with `main`'s cull on placed points, the first and second drawing their row facing away and the third its pixel, and the second and third fail with the cull apex alone on its own projection; the `gpu` binary passes on the RTX 4070 (108, 1 ignored).
- **Result** ([`sweeps/own-projection-cull.toml`](sweeps/own-projection-cull.toml); `mise run judge -- --recheck` prints the same winner line):
  - `winner: none adopts (best DBG_CULL=1: film means short of +0.002 each or +0.004 on one; target branch needs 3 scored target frames, has 1)`.
  - The baseline reproduces `expected/lavapipe.toml`'s pins on `main`; SSIM changes by +0.00005 (CTRY), +0.0003 (INTRO), +0.0007 (LAND), +0.0002 (BALLOON), +0.000001 (TRAINTNL), +0.0008 (BOMB) and +0.00005 (LOCATION); no frame falls by more than 0.005, the worst by 0.0041; LAND 529 rises by 0.0055.
  - Mean index-plane pixels differing per tick between the spike's lavapipe trees of `main` and the cull (`mise run parity-residue`): CTRY 6.2, INTRO 6.3, LAND 39.9, BALLOON 13.6, TRAINTNL 3.1, BOMB 8.4, LOCATION 3.5, against 66.0 to 154.2 for the placement.
  - Stills, left to right the capture, `DBG_CULL=0` (`main`'s cull) and `DBG_CULL=1`, both renders from the WSL clone at `72a98c0a` under the switch, at each film's captured tick whose SSIM rose most on the GPU (pixels differing from the capture, `main` then the cull): [LAND 529](images/land-529-own-projection-cull.png) (9,432 to 9,155, the streaks gone), [CTRY 177](images/ctry-177-own-projection-cull.png) (1,112 to 1,064), [BOMB 221](images/bomb-221-own-projection-cull.png) (2,480 to 2,406), [BALLOON 980](images/balloon-980-own-projection-cull.png) (5,456 to 5,366), [LOCATION 1090](images/location-1090-own-projection-cull.png) (4,460 to 4,371), [TRAINTNL 221](images/traintnl-221-own-projection-cull.png) (2,717 to 2,702) and [INTRO 1299](images/intro-1299-own-projection-cull.png) (4,532 to 4,530; INTRO's ticks that rose most on the GPU move 3 pixels or fewer on lavapipe).
  - `e37cb513` repins `expected/lavapipe.toml` on `crates` `c27cc960` from the canonical lavapipe.
- **Verdict**: rejected by the heuristic track (no film reaches +0.002, one scored target frame); the owner chose to land it anyway (2026-11-29): every film is flat or up, no frame falls by 0.005, and it takes the facing from the polygon's true geometry, while the bias and x-major diagonals stay out (the previous entry).
- **Lives in**: [`lavapipe-pixel-centres.md`](../../../research/parity/lavapipe/lavapipe-pixel-centres.md) section 4, Ruled out and Open questions 1 and 2; [`attribution.md`](../../../research/parity/surveys/attribution.md) section 6; [`sod-vm-lines-spans.md`](../../../research/playone-exe/sod-vm-lines-spans.md) section 8.12.
