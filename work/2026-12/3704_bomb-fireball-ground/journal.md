# Journal

## 2026-12-26: lower explosion lift and buoyancy

- **Question**: do nearby solids push the `bomb` fireballs up at ticks 3466 and 3477, or do the lift and buoyancy?
- **Method**: on `d469481`, logged each `BlastDraw` in `particles()`, and rendered ticks 3466 and 3477 with the blasts' solids cleared.
  Rendered ticks 3400, 3422, 3444, 3466 and 3477 with `--look both` on lavapipe, on `main` at `b13da0f` and on `d469481`.
- **Result**: the two blasts have size 2 and 4 and hold 4 and 8 solids; age is 0.59 at tick 3466 and 0.94 at tick 3477.
  Clearing the solids changed no channel by more than 16 of 255 at tick 3466 and no pixel at tick 3477.
  The Mode 13h strips at all five ticks are byte-identical before and after.
  Pictures, capture beside our modern look before and after:
  [tick 3466](images/bomb-3466-fireball.png), [tick 3477](images/bomb-3477-fireball.png).
- **Verdict**: adopted by eye: the fire and smoke now sit on the road debris instead of above it.
- **Lives in**: [`docs/modern-look-particles.md`](../../../docs/modern-look-particles.md).
