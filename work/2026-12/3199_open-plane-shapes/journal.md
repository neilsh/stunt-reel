# Journal

## 2026-12-23: Red Hawk and Sopwith Triplane, by eye

- **Question**: what aircraft do the game's `0x7F0C` (Red Hawk) and `0x7F2D` (Sopwith Triplane) look like?
- **Method**: `mise run prop-sheet -- --ids 0x7F2D,0x7F0C,0x7F16 --views front,top --tile 400` on the retail build, comparing the game shapes by eye.
- **Result**: `0x7F0C`'s top and front outlines match `0x7F16`'s (the BAe Hawk): swept wings, a pointed nose, no propeller, in red.
  `0x7F2D` shows three wings, one above another, in the front view.
- **Verdict**: adopted: the open `0x7F0C` is drawn as a red BAe Hawk and `0x7F2D` with three wings.
- **Lives in**: [`research/formats/res.md`](../../../research/formats/res.md).
