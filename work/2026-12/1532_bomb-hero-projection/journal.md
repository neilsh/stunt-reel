# Journal: why BOMB's hero corners project a row below PLAYONE's (#1532)

## 2026-12-02: every register of BOMB's hero projects by the integer gate

- **Question**: which eye-space inputs does `PLAYONE` project BOMB's hero aircraft (shape `0x7F0E`) face-13 corners from ([#1537](https://github.com/neilsh/stunt-reel/issues/1537))?
  #1518's trace kept the corners' screen words, not the registers' `x/y/z`, the origin, the matrices or the eye, so a camera shift could not be told from a placement shift.
- **Method**: plan [`bomb-hero-projection.toml`](../../../tools/dosbox-x/plans/bomb-hero-projection.toml) on `BOMB.FLM` with its pinned `BOMB.ALL`, Patch #3, DOSBox-X 2026.10.01 built in a cloud session (`mise run dosbox-x-build`, #1544), at `dddee54`, three windows armed at film ticks 1540, 1840 and 2810 and stopped at 1640, 1950 and 2900 (each ended at its stop tick, not its hits budget).
  At `GVPOLY`'s filler break (`0x9A03`, Patch #3 `0x8C0E`) it reads registers 0 to 51 of the table `work:0x4450` (`x, y, z`, screen `x, y`, outcode byte at `+0x0A`), `work:0x806E..0x80D1` and `work:0x41C8..0x41DF`; at `0x1D49` the view eye `DS:0x2A68`.
  Registers 0 to 51 are the ones the shape's `IPG` and `PUTV`s load below its scratch registers 462 to 511 (`stuntreel sod-trace --archive BOMB.ALL --shape 0x7F0E`).
  [`trace.py`](trace.py) summarises each hero frame (object segment `0x6460`, the one whose `GVPOLY` at stream offset `0x05FA` runs) and checks every register against `s = c + trunc(256 (v + o) / (z + o.z))` in exact integers: [`raw/trace-1585.txt`](raw/trace-1585.txt), [`raw/trace-1904.txt`](raw/trace-1904.txt), [`raw/trace-2850.txt`](raw/trace-2850.txt).
- **Result**: 38 hero frames were caught, 18 in the first window (film ticks 1577 to 1639), 11 in the second (1869 to 1912) and 9 in the third (2847 to 2898), each with its own eye except the first window's first frame (its `0x1D49` hit came before the arm took).
  Every register of every frame passes the gate: 936 of 936, 572 of 572 and 468 of 468, every outcode byte 0.
  Registers 42 to 51, the propeller under `PUSHCENTRE; MOVECENTRE 0x00F0; ROTX` (stream `0x0646..0x064E`), pass only when `o` is the object's origin plus register 20 (`0x00F0 / 12`); with the origin alone all 10 fail on every one of the 38 frames, by 0 to 3 columns and 4 to 5 rows (recomputed from the `raw/` summaries' registers and origin).
  The shift `0x806E` is 15 and the centre `(160, 92)` on every frame; the projector word `0x8082` is `0x19BC`; the origin is `(65, 52, 11031)` at 1577, `(0, 50, 11037)` on every frame from 1869 to 1912, and `(-8, 60, 9822)` at 2847.
  Face 13's corners (`r39, r33, r30, r37`) agree with #1518's at the same film tick from 1591 to 1610, and #1518's 1911 corners `(154, 69), (156, 61), (163, 61), (165, 69)` hold here on all 17 frames caught from 1620 to 1912 (1620 to 1639 and 1869 to 1912); #1518's 2852 corners `(154, 66), (156, 58), (164, 58), (166, 66)` hold here from 2853 to 2898.
  #1518's 1588 frame, `(150, 69), (151, 62), (159, 61), (160, 68)`, is none of this run's: its `r39` and `r30` sit a column right of this run's 1588 and its `r37` a column left of this run's 1591.
  So two runs of one window do not catch identical frames at a label, and a frame pairs with our tick by its eye, not by its label.
- **Verdict**: control, for #1538: the projection step is `PLAYONE`'s integer projector exactly, every register of 38 frames reproduced from its own 16-bit `x, y, z`, the origin and the centre, so a row PLAYONE puts a corner on is decided by those inputs, which the `raw/` summaries now hold per frame with both matrices and the eye; a moved centre adds its register to the origin, as `MOVECENTRE`'s macro reading says.
  `[Bounded Observation]`: one film, one shape, Patch #3.
- **Lives in**: [`sod-vm-lines-spans.md`](../../../research/playone-exe/sod-vm-lines-spans.md) section 8.14 and [`sod-vm-execution.md`](../../../research/playone-exe/sod-vm-execution.md) section 8.3.
