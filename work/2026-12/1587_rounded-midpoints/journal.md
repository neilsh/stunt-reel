# Journal: Round shape midpoints as PLAYONE does

## 2026-12-02: The floors lean BOMB's props left and up by a few hundredths of a pixel

- **Question**: do `PLAYONE`'s floored `INTV` midpoints and integer origins, which put `location` 1745's points 0.34 columns left and 0.45 rows up ([#1564](../1564_railway-row/journal.md#2026-12-02-the-railway-tracks-points-are-playones-floored-midpoints)), lean other shapes' points the way of the column lean ([`prop-shape-loss.md` § 5](../../../research/parity/prop-shape-loss.md#5-a-column-lean-on-props-and-actors-left-by-the-camera-blend))?
- **Method**: plan [`prop-registers.toml`](../../../tools/dosbox-x/plans/prop-registers.toml) (`mise run debug-x -- --plan tools/dosbox-x/plans/prop-registers.toml --film <dir>/BOMB.FLM --build patch3`, the pinned `BOMB.ALL` beside it) breaks around both scenery VM calls, `SP_LEAF`'s (`0x234B`, `0x2350`) and the `SP_1NODE` stand-in's (`0x21F9`, `0x21FE`), and reads the shape header, the walk's position, the view eye, the register table, the scratch registers and `work:0x806E..0x80D1`.
  Two windows: film ticks 224 to 300 (armed at 200; the opening shot, where the fire station 1650 has its costliest frames) and 326 to 329 (armed at 300).
  A third probe pair on the rotated-object call `0x1D8D` had no hits in `BOMB` and is left out of the plan.
  [`prop_floors.py`](prop_floors.py) takes each draw's shape as the archive chunk whose header matches and whose integer replay (`INTV` as `floor((cur + reg) / 2)`, `SHRV` floored) reproduces every register the draw writes, seeds the registers it reads before writing from the trace, replays the same ops exactly, adds the exact origin (the walk position through `0x80C0`, in the unit fitted per draw) and projects both with `160 + trunc(256 x / z)`, `92 + trunc(256 y / z)`, keeping the points whose traced screen point that rule reproduces.
  Draws whose fitted exact origin lies over 2 units from the traced one (202, on 7 small shapes, all in the first window) are left out as fits that failed, and so are draws whose header matches no chunk whose replay reproduces their registers (2,011 in the first window and 42 in the second; the largest group, 346, matches the `0x6D3` headers, whose candidates reproduce none of their registers).
  Points nearer than 64 units or off the screen, and draws whose unit cannot be fitted, are left out too.
- **Result** ([`raw/bomb-200-300.txt`](raw/bomb-200-300.txt), [`raw/bomb-300-330.txt`](raw/bomb-300-330.txt)):
  - Kept, so reproduced in every register word by the integer replay: 328 draws of 11 shapes in the first window and 114 of 49 in the second, 442 of the 2,746 scenery draws traced (16%).
  - Against the exact points, `PLAYONE`'s sit a mean 0.032 columns left and 0.027 rows up over the 6,389 kept points of ticks 224 to 300, and 0.025 and 0.019 over the 779 of 326 to 329.
    In whole pixels its point lies a column left of the exact one on 121 and 21 points and right on none, a row up on 242 and 7 and down on none.
  - Per shape the mean lies between 0.006 and 0.08 columns left and up to 0.077 rows up (one shape 0.001 down); the fire station 1650 (`0x672`, 15 draws, 840 points) is the largest, 0.080 columns left and 0.077 rows up, a column left on 30 of its points and a row up on 75; the red lot 1737 (`0x6C9`) 0.018 and 0.024.
- **Verdict**: control (diagnosis), `[Bounded Observation]` on two windows of one film.
  On the kept draws the floors move each shape's points left and, on all shapes but one (0.001 down), up, the way of the lean, never right or down in whole pixels, but by 0.006 to 0.08 px against the railway's 0.34; the fire station's 0.08 is near the 0.1 px whole-picture shift that balances the lean ([§ Ruled out](../../../research/parity/prop-shape-loss.md#ruled-out)), most shapes' about a quarter of it.
  The other 84% of the draws are untested.
  Actors (drawn by another call) and `location`'s and `ctry`'s props were not traced.
- **Lives in**: [`prop-shape-loss.md` § 6](../../../research/parity/prop-shape-loss.md#6-the-railway-tracks-points-are-playones-floored-midpoints).

## 2026-12-02: A view-space shift of the whole picture does not stand in for the floors

- **Question**: does a view-space floor bias, every point moved k/256 m left, up and nearer (the eye moved k/256 m right, down and forward), raise the costliest props' frames without lowering the films?
- **Method**: switch [`DBG_VFLOOR`](switches/DBG_VFLOOR.diff) on `main` `e0d99db`, cloud lavapipe, swept with
  `mise run sweep -- --var DBG_VFLOOR=0,0.5,1,2 --track evidence --record work/2026-12/1587_rounded-midpoints --topic view floor bias --target bomb:233-420 --target location:4335-4467 --target ctry:430-771 --images work/2026-12/1587_rounded-midpoints/images`.
  The switch's right axis is `forward x up`, undefined on a view straight down: every non-zero value failed `intro` and `balloon` (their `render.json` camera eye was not a number), so the sweep gives no verdict on those two.
- **Result** ([`sweeps/view-floor-bias.toml`](sweeps/view-floor-bias.toml)):
  - At k = 0.5 the targets rise (target SSIM +0.0030, index agreement +0.0018, worst target frame -0.0029) and `ctry`, `land` and `location` rise by 0.0010, 0.0002 and 0.0007, but `bomb` falls by 0.0103 and `traintnl` by 0.0039, with 237 frames down by more than 0.005 and the worst -0.0706; larger k lowers more (k = 2: 510 frames, `bomb` 1926 -0.2471).
  - At k = 2 the worst frame, `bomb` 1926, is a close shot of an actor whose side and emblem move by several pixels ([`images/bomb-1926-view-floor-bias-guard.png`](images/bomb-1926-view-floor-bias-guard.png)): so near the eye a few millimetres are pixels, while the floors there are in the shape's own register unit, which this switch does not read.
  - The sweep's winner line: `winner: none adopts (best DBG_VFLOOR=2: film intro failed)`.
- **Verdict**: negative for one shift of the whole picture as the floors' stand-in.
  The floors' size is the shape's own register unit and its ops' depth, so a test of them moves each shape's points by its own floors.
- **Lives in**: [`prop-shape-loss.md` § Ruled out](../../../research/parity/prop-shape-loss.md#ruled-out).
