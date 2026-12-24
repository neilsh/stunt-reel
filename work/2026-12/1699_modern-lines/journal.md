# Journal: modern-look lines at high resolution

## 2026-12-04: lines are one source pixel wide at every page size, and half the stock shapes have them

- **Question**: are `OP_ZLINETO` lines in the modern look one Mode 13h pixel wide in page pixels, so hairs at 4K, as #1699 feared, or one source pixel scaled to the page, as the tentative plan on the issue read from `widen_line`; which stock shapes have lines; and what does FXAA (#1474) do to them?
- **Method**: on `main` `742b4ce`, canonical lavapipe in a cloud session.
  - *Census*: `mise run shape-catalog` (its `kinds.line` counts `ZLINETO` and `DOT` together), then `stuntreel sod-trace --archive target/linked/superset/SUPERSET.ALL --shape <id>` for each of the 1,256 shapes with a line step, counting `ZLINETO` and `DOT` steps apart; each shape's two counts sum to its catalog `line` count.
    One lenient walk per shape, as the catalog counts ([`stock-shapes.md` § 2](../../../research/formats/stock-shapes.md#2-method)): a subroutine run twice counts twice, a branch not taken counts nothing.
    "Seen" is the catalog's: the shape drew at least one pixel, of any kind, in some vault film in the Mode 13h look, so a seen shape's lines may themselves be hidden.
    Counts per `RES` file are in [`line-census.csv`](line-census.csv).
  - *Picture*: INTRO tick 1101 (a captured tick with the Fokker DR.1, `0x7F04`, 40 `ZLINETO` steps, close to the camera), `stuntreel --headless --software-only --look modern [--no-antialias] --width W --height H --tick-range 1101..=1101 -o` with `--sidata <data root>/corpus/siarchive/Developer/FreeFlight/SIDATA`, the film in `corpus/stuntisl/VAULT` and the capture's `INTRO.ALL`, at 640x480, 1280x960 and 3840x2880; the capture's frame from `mise run frame -- --film intro --ticks 1101`.
- **Result**:
  - *Census*: of 2,516 stock shapes, 1,222 have a `ZLINETO` step (17,393 steps in all) and 192 a `DOT` (2,718 steps); 558 of the `ZLINETO` shapes are seen, in every vault film, from 10 shapes in TOD to 482 in LOCATION.
    The scenery files hold 703 of the 1,222 and 512 of the 558 seen; `PLANES.RES` has lines in 31 of its 55 shapes, 26 of them seen.
    `STRUCTUR.RES` has the most steps (4,166 in 97 shapes) but only 3 of its line shapes are seen.
  - *Width*: [`images/intro-1101-line-crops.png`](images/intro-1101-line-crops.png) crops the upper wing's rigging (the box at 400..560, 170..290 of the 1280x960 page, scaled to each page) from the capture and from the modern look at each size with FXAA off and on; [`images/intro-1101-full.png`](images/intro-1101-full.png) puts the capture's frame beside the 1280x960 render with the crop marked.
    The upright wire at the crop's right edge, measured along the page row at 240 of 960 (scaled to each page), is 2, 4 and 12 grey page pixels across at 640x480, 1280x960 and 3840x2880, FXAA off and on alike: one source pixel scaled to the page, so it does not thin to a hair at 4K.
  - *FXAA*: it changes 15.0 %, 7.7 % and 2.6 % of the crop's pixels at the three sizes (3.60 %, 1.85 % and 0.71 % of the frame, a pixel counted when any channel differs); in the crops the stair steps along the slanted wires soften at 640x480 and stay visible at 1280x960, and at 3840x2880 a step is one page pixel on a wire 12 across.
- **Verdict**: control; no shader change.
  The width the issue asked for is already there, from `camera.line_half_ndc`; the GPU test in this PR pins it for the modern look at 1280x960 and 3840x2160, and the how-to says so.
  One Mode 13h pixel is 4 columns by 4.8 rows at 1280x960 and 9 columns by 10.8 rows at 3840x2160, where the view is widened to about 427 Mode 13h columns (Hor+), so the test's bars (at least 4 and 8 page pixels across, shallow and steep lines alike) sit at or under both.
  Analytic line coverage beyond FXAA is outside this issue; if the picture shows it is wanted, it is a new issue, since it edits the modern line path #1693's lamps share.
- **Lives in**: [`render-the-modern-look.md` § Geometry](../../../docs/howto/render-the-modern-look.md#geometry).
