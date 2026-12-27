# Journal

## 2026-12-26: redraw 0x06B4 and 0x06B5 as a barn

- **Question**: does the barn row match the building the game shows?
- **Method**: `mise run open-model-stills -- --films LOCATION -- --software-only` on `main` at `b13da0f` and on `40f43d2`; blind grade of both ids.
- **Result**: a red gabled building with a wide door and a drive to the road replaces the sideways blue house; both ids graded `ok`.
  [Game shapes beside our open models before and after](images/location-2000-barn.png).
- **Verdict**: adopted.
- **Lives in**: [`building.toml`](../../../data/open/packs/stunt-gen/building.toml).
