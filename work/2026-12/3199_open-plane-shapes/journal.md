# Journal

## 2026-12-23: Red Hawk and Sopwith Triplane, by eye

- **Question**: what aircraft do the game's `0x7F0C` (Red Hawk) and `0x7F2D` (Sopwith Triplane) look like?
- **Method**: `mise run prop-sheet -- --ids 0x7F2D,0x7F0C,0x7F16 --views front,top --tile 400` on the retail build, comparing the game shapes by eye.
- **Result**: `0x7F0C`'s top and front outlines match `0x7F16`'s (the BAe Hawk): swept wings, a pointed nose, no propeller, in red.
  `0x7F2D` shows three wings, one above another, in the front view.
- **Verdict**: adopted: the open `0x7F0C` is drawn as a red BAe Hawk and `0x7F2D` with three wings.
- **Lives in**: [`research/formats/res.md`](../../../research/formats/res.md).

## 2026-12-23: the planes before and after

- **Question**: which of our planes does the change redraw, and how?
- **Method**: our models alone, drawn by the planner on PR #3197's head `e0139e34` before and after the trial diff.
  The shipped rows differ from the trial only in `0x7F10` and `0x7F16`, which also lose their underwing pods, and `0x7F16` gets tricycle gear.
  The pictures leave out `0x7F02`, `0x7F06`, `0x7F10`, `0x7F16` and `0x7F25`.
- **Result**: [shapes](images/ours-before-after-shape.png) and [olive paint](images/ours-before-after-olive.png).
- **Verdict**: adopted.
- **Lives in**: `data/open/planes.toml`.
