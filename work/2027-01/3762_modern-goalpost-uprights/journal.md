# Journal: LOCATION's dark uprights in the modern look (#3762)

## 2027-01-01: no crease on a thin strip

- **Question**: why the goalposts' uprights at `location` tick 4753 are darker in the modern look than with `--no-cel`.
- **Method**: `main` `182119f`, lavapipe, the film's `LOCATION.ALL`, `stuntreel --headless --look modern` at 320x200 (185 viewport rows) and at 1280x720, with and without `--no-cel`; then the fix, and the same renders again, with these frames compared before and after at 320x200 (185 viewport rows): `ctry` and `intro` 300, 700, 1100; `bomb` 300, 600, 900; `location` 1500, 4753, 6090; `traintnl` 300, 700, 1145. The review added `traintnl` 800.
- **Result**:
  - The crease term of `ink_at` took the uprights' own pixels: at 1280x720 on row 265, through the far goalposts, the channel sums of columns 621 to 623 were 165 to 171 and of columns 651 to 653 were 225, against 215 to 223 and 293 to 297 with `--no-cel`.
  - With no crease on a strip up to 2 pixels wide at 320x200 and 4 at 1280x720, those columns read 215 to 225 and 295. Elsewhere on the uprights some outer columns still differ from `--no-cel`: by up to 24 on the far ones.
  - The crossbar stays as it was: its step off the ground is under the 3% that makes a pixel far behind.
  - In the frames compared, most changed pixels lie on poles, struts, wires, bridge cables and distant lines. Thin edges of wider objects lose their line too: a building's roof edge at `traintnl` 800 (rows 126 and 127) the top edge and tips of three standing stones at `location` 6090, and the edges of an aeroplane's wings at `traintnl` 700 and 1145 and `intro` 1100.
  - With `--no-cel` the uprights are still a dull gold beside the original's light yellow: that is the modern look's lighting, not the ink.
  - The silhouette line on the ground either side of an upright is unchanged.
- **Verdict**: adopted: the crease no longer darkens the uprights' own pixels where they are this thin, and the GPU test `cel_shading_does_not_darken_a_thin_foreground_post` fails without the change.
- **Lives in**: [`docs/modern-look-finishes.md`](../../../docs/modern-look-finishes.md#cel-shading).

Original, ours before (`182119f`) and ours after, each enlarged from 320x200:

![LOCATION tick 4753 goalposts: original, before, after](./images/location-4753-uprights.png)
