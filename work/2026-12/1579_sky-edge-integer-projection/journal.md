# Journal: Find why TRAINTNL 584's top row is left undrawn

## 2026-12-02: the row is the sky's 0xD0 strip, and the last band edge projects in integers

- **Question**: what does the capture draw on the row our render leaves to the sky at TRAINTNL 584, and why does our render miss it?
- **Probe**: on `86484a1` (`main` after #1584), `mise run frame -- --film traintnl --ticks 584` and a read of both index planes by row.
  Rows 0 to 5 are sky index 238 on both sides.
  Row 6 is 208 (`0xD0`) across all 320 columns in the capture and 238 in ours; from row 7 both are 208.
  So the row is not terrain or ocean: it is the sky drawer's `0xD0` fill below edge 14, which the capture starts a row higher than our render, and the index map counts it as uncovered because 208 lies outside the scorer's sky band.
- **The rule**: the edge point's projection `0x8E02` (image `0x8E02..0x8E69`, read with `mise run re-tool -- disasm 0x8E02 0x8E6C`) works in integers on the zoomed view matrix at `work:0x80C0`.
  `0x88FB` gives each row's product with the edge point as the high word of a 32-bit sum, so floored; `0x8E02` forms `256` times the screen row's high word and divides it by the depth word with `idiv`, which truncates, then adds the centre.
  The edge point steps along the heading by `0x8CA7..0x8D0A`'s integer step, the depth row's `x` and `z` shifted right 2 over their length (`0xB937`, a table-seeded square root not read here; the model takes the integer root), shifted right 4.
  Our layout projected each edge in floating point.
  At 584 (zoom 3, lens shift 2, mantissa 24576) the float offset of edge 14 is -85.93 rows, truncated to -85, row 7; the integer words are `y' = -598`, `z' = 1779`, and `256 · -598 / 1779 = -86.05`, truncated to -86, row 6, the capture's row.
- **Method**: `SkyCamera::layout` rounds the view's axes to Q15 in `DOS` axes, scales the screen rows by the mantissa and shifts the depth row as `0x12DC` does, steps the edge points as `0x8CA7` does and projects them as `0x8E02` does.
  `DBG_SKY_INT=0` keeps the float projection, `1` projects in integers.
  Track: evidence (`0x8E02`'s integer projection).
  One sweep, quoted before it runs:

  ```bash
  mise run sweep -- --var DBG_SKY_INT=0,1 --track evidence --target traintnl:584-584 \
      --record work/2026-12/1579_sky-edge-integer-projection --topic sky-edge-integer \
      --images work/2026-12/1579_sky-edge-integer-projection/images --jobs 4
  ```
- **Result**: the sweep adopts by the evidence track's film-mean branch ([`sweeps/sky-edge-integer.toml`](sweeps/sky-edge-integer.toml), [`raw/sweep-sky-edge-integer.txt`](raw/sweep-sky-edge-integer.txt)): TRAINTNL 584 rises by +0.0445, INTRO, BALLOON, TRAINTNL, BOMB and LOCATION rise, CTRY holds and LAND falls by 0.0001.
  Five frames fall by more than 0.005: TRAINTNL 353 (-0.0364, [picture](images/traintnl-353-sky-edge-integer-guard.png)), LOCATION 7789 (-0.0252, [picture](images/location-7789-sky-edge-integer-guard.png)), TRAINTNL 397 (-0.0108), LOCATION 2817 (-0.0091) and LAND 584 (-0.0064, [picture](images/land-584-sky-edge-integer-guard.png)).
  TRAINTNL 353 is scored on render tick 352, where the integer rule puts edge 14 on row 0 and the capture has it on row 1; at 397 it puts it on row 25 and the capture on row 26.
  So the rule is right but its matrix is not: these axes come from our float camera, rounded to Q15, not from `PLAYONE`'s matrix.
- **Second variant**: `0x8725` builds the matrix from the view slot's words with floored Q15 products of its 4096-step tables, `0x0681` transposes it and `0x12DC` zooms it (`mise run re-tool -- disasm 0x8725 0x8812`, `0x1260 0x1306`).
  Rebuilt from the words (pitch `4030`, `4035`, `4051` and yaw `3015`, `3088`, `3039` in table steps, recovered from the render's camera, lens 24576) by a scratch model of these routines, not committed (the unit test `the_last_edge_projects_through_the_integer_matrix` keeps 584), edge 14 lands on row 1 at 352, row 6 at 584 and row 26 at 397, the capture's row each time.
  `stunt_core::sod::view_matrix` now builds that matrix from the camera's view words and lens, `ViewCamera` carries it, and the sky layout projects through it; a camera no slot drives keeps the rounded axes.
  The four `BALLOON` views logged live keep their edge rows when the layout projects through the logged matrices.
  The first sweep's variant is replaced, so the sweep runs again, quoted before it runs:

  ```bash
  mise run sweep -- --var DBG_SKY_INT=0,1 --track evidence --target traintnl:584-584 \
      --record work/2026-12/1579_sky-edge-integer-projection --topic sky-edge-view-matrix \
      --images work/2026-12/1579_sky-edge-integer-projection/images --jobs 4
  ```
- **Result**: the sweep adopts by the evidence track's film-mean branch ([`sweeps/sky-edge-view-matrix.toml`](sweeps/sky-edge-view-matrix.toml), [`raw/sweep-sky-edge-view-matrix.txt`](raw/sweep-sky-edge-view-matrix.txt)): INTRO 0.9539 to 0.9544, LAND 0.9619 to 0.9620, BALLOON 0.9407 to 0.9408, TRAINTNL 0.9586 to 0.9594, BOMB 0.9650 to 0.9657 and LOCATION 0.9458 to 0.9460 rise, and CTRY moves by -0.00004 (0.96764 to 0.96760), inside the 0.002 film-mean guard.
  TRAINTNL 584 rises by +0.0445 ([picture](images/traintnl-584-sky-edge-view-matrix.png)): its row 6 is now `0xD0` across the view, as in the capture.
  TRAINTNL 353, 397 and LOCATION 7789, which the first variant lowered, no longer fall by more than 0.005.
  Frames outside the target that move by more than 0.005 either way: CTRY 1, INTRO 2, LAND 1, BOMB 20, LOCATION 4; all but one rise.
  One frame falls by more than 0.005: CTRY 485 (-0.0070, [picture](images/ctry-485-sky-edge-view-matrix-guard.png)), a banked view whose uncovered pixels go from 669 to 741 along the band edges behind the hangars; which edge moved, and why, is not probed.
  `mise run judge -- --recheck` reproduces the winner line.
- **Verdict**: adopted by the evidence track's film-mean branch: six films rise, CTRY stays within the guard, and the target frame recovers.
  `mise run parity` on the committed tree reproduces the switched row, and `expected/lavapipe.toml` is repinned on it.
  The first variant's falls came from its matrix, not from the integer rule.
- **Lives in**: [`palette-and-shading.md`, Sky Bands](../../../research/formats/concepts/palette-and-shading.md#sky-bands).
- **Pictures for the films the sweep did not picture**: each film's frame that rose most, drawn by `86484a1`'s binary (`mise run build-at`) and by `bd2f4a4`'s, capture, before, after: [INTRO 2828](images/intro-2828-sky-edge-view-matrix-before-after.png) (+0.0145; a banked view whose band edges stop missing the capture's, uncovered pixels 1,714 to 768), [LAND 518](images/land-518-sky-edge-view-matrix-before-after.png) (+0.0076), [BALLOON 518](images/balloon-518-sky-edge-view-matrix-before-after.png) (+0.0031), [BOMB 386](images/bomb-386-sky-edge-view-matrix-before-after.png) (+0.0062) and [LOCATION 2806](images/location-2806-sky-edge-view-matrix-before-after.png) (+0.0090).
