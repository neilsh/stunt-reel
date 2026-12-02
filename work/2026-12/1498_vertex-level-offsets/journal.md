# Journal: why aircraft Gouraud vertex levels differ from PLAYONE's (#1498)

Every run below is on `main` `cca8f87` (after #1502), lavapipe (`--software-only`), the cloud `captures` archive, on #1434's ten frames: BOMB 958, 1277, 1585, 1904, 2850 and 3158, LOCATION 134 and 1233, LAND 12 and INTRO 1002, unless an entry says otherwise.

## 2026-12-01: The Gouraud routes add no base-0x10 adjustment

- **Question**: INTRO 1002's raised corners (`capture - ours` +1.8 to +2.9 on two corners of five faces, [#1497](../1497_post-walk-mismatches/journal.md#2026-12-01-per-vertex-levels-fitted-after-the-walk)) are on the triplane's red ramp, base `0x10`, where `vm.rs`'s `shade_level` subtracts 2 from every level.
  Does `PLAYONE` subtract 2 on the Gouraud route?
- **Method**: `mise run re-tool -- disasm` of the `SHADE*` tail `0xA519..0xA55D`, `GVPOLY` `0x995C..0x9A10` and `GVPOLY16` `0x9A24..0x9AE0` (unpatched image).
- **Result**: the `SHADE*` tail builds the adjustment from the base byte: `mov ah, al; sub ah, 10h; neg ah; cmc; sbb ah, ah; shl ah, 1` (`0xA531..0xA53B`) leaves `AH = -2` when the base is `0x10` and 0 otherwise, and `add dh, ah` (`0xA53F`) adds it to the level.
  The Gouraud loops add only `G` (`add ah, [812Eh]`, `0x99EB` and `0x9ABB`) between the shift and the clamp, then the base (`add ah, ch`, `0x99F3`, `0x9AC3`); nothing in either loop reads the base before that add.
  The flat routes (`0x9988..0x999C`, `0x9A50..0x9A6B`) add no adjustment either.
- **Verdict**: `[Established]`, static: the base-`0x10` adjustment belongs to `SHADE1`, `SHADE2`, `SHADE16` and `SHADE216` only; a `GVPOLY`/`GVPOLY16` vertex's level is `(s >> 1 >> 8) + G` (`s >> 2` for `GVPOLY16`), whatever its ramp.
- **Lives in**: [`sod-vm-execution.md` § 8.5](../../../research/playone-exe/sod-vm-execution.md#85-polygon-colour-at-shade-time).

## 2026-12-01: Sweep of the Gouraud level without the adjustment

- **Question**: does dropping the adjustment from `GVPOLY`/`GVPOLY16` vertices hold up on the seven reference films?
- **Method**: track evidence (image offsets `0x99E5..0x99F3`, `0x9AB4..0x9AC3`, previous entry).
  A temporary switch, `DBG_GV_NOADJ=1`, takes the level without the adjustment in `gvpoly` (never committed).
  Targets, named before the sweep: `--target intro:958-1057 --target land:12-56`, the triplane's frames around #1434's INTRO 1002 and LAND 12.
  `mise run sweep -- --var DBG_GV_NOADJ=0,1 --track evidence --record work/2026-12/1498_vertex-level-offsets --topic gouraud no base adjustment --target intro:958-1057 --target land:12-56 --images work/2026-12/1498_vertex-level-offsets/images`
- **Result**: the winner line, as [`sweeps/gouraud-no-base-adjustment.toml`](sweeps/gouraud-no-base-adjustment.toml) records it: `DBG_GV_NOADJ=1 adopts (evidence, film means; target idx +0.0049 attribution; worst target frame +0.0000 intro:980)`.
  Mean SSIM 0.9306 to 0.9308: BALLOON 0.9138 to 0.9146 (best frame 419, +0.0087, where the parachute's red panels change; its ramp is not traced), INTRO 0.9264 to 0.9267, LAND 0.9437 to 0.9439, TRAINTNL up 0.00006; CTRY, BOMB and LOCATION unchanged on every frame.
  No frame fell by more than 0.005; the worst fell 0.0015 (BALLOON 518).
  Every film's gain is under the 0.002 noise floor; on this track the rule is the criterion and the score the guard.
  Pictures, capture, baseline and winner: [`intro-980`](images/intro-980-gouraud-no-base-adjustment.png), [`intro-1013`](images/intro-1013-gouraud-no-base-adjustment.png), [`intro-1046`](images/intro-1046-gouraud-no-base-adjustment.png), [`land-12`](images/land-12-gouraud-no-base-adjustment.png), [`land-45`](images/land-45-gouraud-no-base-adjustment.png); BALLOON 419 and TRAINTNL 1222, the untargeted films' largest movers, by `mise run frame` at `cca8f87` and with the change: [`balloon-419` before](images/balloon-419-gouraud-no-base-adjustment-before.png), [after](images/balloon-419-gouraud-no-base-adjustment-after.png), [`traintnl-1222` before](images/traintnl-1222-gouraud-no-base-adjustment-before.png), [after](images/traintnl-1222-gouraud-no-base-adjustment-after.png).
- **Verdict**: adopted; `gouraud_level` in `vm.rs` takes no adjustment.
- **Lives in**: [`sod-vm-execution.md` § 8.5](../../../research/playone-exe/sod-vm-execution.md#85-polygon-colour-at-shade-time), [`aircraft-shading.md` § 1](../../../research/parity/aircraft/aircraft-shading.md#1-what-the-differing-pixels-are).

## 2026-12-01: Actor mismatches and vertex levels without the adjustment

- **Question**: with the adjustment dropped, how far do the ten frames' actor pixels and fitted vertex levels move?
- **Method**: `mise run frame -- --software-only` at the ten frames with the change, then #1434's [`summ.py`](../1434_aircraft-shading/summ.py); the same at `cca8f87` for INTRO and LAND.
  Then #1497's [`vfit.py`](../1497_post-walk-mismatches/vfit.py) on stores made with #1497's `DBG_FACE_ID.diff` applied over the change (`--var DBG_VWEIGHT=base,face,0,1,2,3,4,5`, as #1497's README says), and [`outliers.py`](outliers.py) on its output.
  Output: [`raw/summ.txt`](raw/summ.txt), [`raw/vertex-fit.txt`](raw/vertex-fit.txt), [`raw/outliers.txt`](raw/outliers.txt).
- **Result**: actor mismatches fall from 1,186 to 768 on INTRO 1002 (`capture - ours` +1 on 137 pixels, was 319; +2 on 20, was 259) and from 400 to 365 on LAND 12; BOMB's and LOCATION's are unchanged (3,090 and 1,488).
  The ten frames go from 6,164 to 5,711 (7.3% fewer).
  INTRO's graded polygons go from 31 / 3 / 9 vertices (agree / within one level / beyond) to 39 / 3 / 1: ordinals 25, 26 and 34 now agree on every corner and ordinal 172's two raised corners agree, while its fourth, which our fit puts at 10.9, below the ramp's base of 16 where the level clamps, reads +3.7; ordinal 181, on the brown ramp `0x40`, is unchanged (+2.9 and +2.0 on 13 pixels).
  Over the four films, 192 of 261 graded vertices agree (was 184) and 29 differ by more than one level (was 37), counted by `vfit.py` on unrounded deltas; [`outliers.py`](outliers.py) reads the printed, rounded deltas and finds 28 beyond 1.5.
  By #1497's classes ([`raw/classify.txt`](raw/classify.txt), [`classify.py`](../1497_post-walk-mismatches/classify.py) on the same stores): ramp phase 2,579 (1,335 at a face edge, 2,043 one index off), another colour group 1,894 (1,782, 4), face shift 1,238 (742, 651); INTRO 1002's face shift falls from 690 to 177 and its ramp phase rises from 132 to 227.
- **Verdict**: the adjustment caused INTRO 1002's one-way lean; LAND 12's drop says its actor has red-ramp Gouraud faces too, which the fit did not show (its graded faces' levels are unchanged), not traced to faces.
- **Lives in**: [`aircraft-shading.md` § 1](../../../research/parity/aircraft/aircraft-shading.md#1-what-the-differing-pixels-are).

## 2026-12-01: The remaining outliers sit on small, poorly fitted faces

- **Question**: what do the 16 graded faces with a vertex beyond 1.5 levels have in common?
- **Method**: [`outliers.py`](outliers.py) on [`raw/vertex-fit.txt`](raw/vertex-fit.txt): face size and the fits' RMS for faces with and without such a vertex.
- **Result**: the median face with one has 32 interior pixels against 74.5 for the other 56 graded faces, and its capture fit misses by a median 0.78 index RMS against 0.35 (our render's fits: about the same on both).
  The largest deltas are on the worst capture fits: LOCATION 134 ordinal 24 (-22.9, capture RMS 3.51, 30 pixels), LAND 12 ordinal 6 (+10.4, 1.95, 32), BOMB 1277 ordinals 6 and 8 (-7.8 and -7.9, 1.37 and 1.13, 14 and 17 pixels).
  Fitted well and still off: BOMB ordinal 13 at 1585 and 1904, two corners by -2.3 and -3.8, and -2.3 and -3.3 (capture RMS 0.40 and 0.36, 36 and 30 pixels), which agrees on every corner at 2850; and BOMB 1277 ordinal 35 (+4.0 on one corner, 0.53, 75 pixels).
- **Verdict**: most of the remaining level outliers are where a corner is extrapolated from few pixels the plane does not fit, which this fit cannot tell from a level difference; the per-pixel classes of #1497 are the better measure there.
  BOMB ordinal 13 is the clearest remaining case, moving with the pose, which a live trace of its shade words at 1585 against 2850 would settle.
- **Lives in**: [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) open question 1.

## 2026-12-01: No stock aircraft reuses a shade slot

- **Question**: does any stock aircraft write one `SHADES` slot from two lists, so that the order the lists run in (which our walk and `PLAYONE`'s gated or sorted sections could disagree on) would decide a vertex's level?
- **Method**: `stuntreel sod-trace` of each `0x7F00..0x7FFF` shape in `SUPERSET.ALL` ([`raw/shades-census.txt`](raw/shades-census.txt)); for the 27 with two or more lists, the slot range each writes ([`shades_overlap.py`](shades_overlap.py), [`raw/shades-overlap.txt`](raw/shades-overlap.txt)).
- **Result**: 55 shapes traced: 28 with one list, 19 with two, 4 with three, 1 with four, 2 with five, 1 with six; every list writes its own slots and no two lists of a shape overlap.
  BOMB's actor `0x7F0E` has one list of 33 normals (`0x03D0`), run before its first gate.
- **Verdict**: ruled out: a vertex's shade word comes from one normal, whatever order the lists run in.
- **Lives in**: [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) Ruled out.

## 2026-12-01: The stored-matrix branch does not light the hero aircraft

- **Question**: what light does `0x1CFB` hand on when the slot's flag `[si+0x0F] & 1` skips `071D` ([`terrain-shade.md`](../../../research/playone-exe/terrain-shade.md) open question 2), and could it light an aircraft?
- **Method**: `mise run re-tool -- disasm 0x1CFB 0x1D95`, `callers 0x1CFB`, `callers 0x1C00`, `disasm 0x1BB0 0x1C0D`, `xref 0x809C` and `disasm 0x12A0 0x12F0`.
- **Result**: the flag branch (`0x1D02..0x1D12`) copies nine words from `work:0x809C` into the draw matrix `0x808A` and jumps to `0x1D55`, skipping the matrix build and `071D`.
  `0x809C` is built at `0x12C2..0x12D2` by the builder `0824:04E5` from the view's angle words with the yaw zeroed (`xor si, si`).
  `0x1CFB`'s one caller is `0x1C0A`, in `0x1C00`, reached from the tree walk `0x1BE6..0x1BFE`, which sets `AX` to 0 or leaves what its recursion left and never writes `BX` or `DX`.
- **Verdict**: `[Established]`, static: on that branch the light is left-over registers and the object is drawn without its own rotation.
  `[Supported Inference]`: the hero aircraft do not take it, since their drawn shapes turn with their slot angles, so this branch is ruled out as a cause of their vertex levels.
- **Lives in**: [`terrain-shade.md`](../../../research/playone-exe/terrain-shade.md) open question 2.
