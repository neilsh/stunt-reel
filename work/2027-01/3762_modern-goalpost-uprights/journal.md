# Journal: LOCATION's dark uprights in the modern look (#3762)

## 2027-01-01: no crease on a thin strip

- **Question**: why the goalposts' uprights at `location` tick 4753 are darker in the modern look than with `--no-cel`.
- **Method**: `main` `182119f`, lavapipe, the film's `LOCATION.ALL`, `stuntreel --headless --look modern` at 320x200 (185 viewport rows) and at 1280x720, with and without `--no-cel`; then the fix, and the same renders again, with `ctry`, `intro`, `bomb`, `location` and `traintnl` frames compared before and after at 320x200.
- **Result**:
  - The crease term of `ink_at` took the uprights' own pixels: at 1280x720 their channel sums were 165 to 171 and 225, against 215 to 223 and 297 with `--no-cel`.
  - With no crease on a strip up to 2 pixels wide at 320x200 and 4 at 1280x720, they read 215 to 225 and 295.
  - The crossbar stays as it was: its step off the ground is under the 3% that makes a pixel far behind.
  - In the frames compared, the pixels that changed lie on poles, struts, wires, bridge cables and distant lines.
  - With `--no-cel` the uprights are still a dull gold beside the original's light yellow: that is the modern look's lighting, not the ink.
  - The silhouette line on the ground either side of an upright is unchanged.
- **Verdict**: adopted: the uprights read within 2 of their `--no-cel` channel sums, and the GPU test `cel_shading_does_not_darken_a_thin_foreground_post` fails without the change.
- **Lives in**: [`docs/modern-look-finishes.md`](../../../docs/modern-look-finishes.md#cel-shading).

Original, ours before (`182119f`) and ours after, each enlarged from 320x200:

![LOCATION tick 4753 goalposts: original, before, after](./images/location-4753-uprights.png)
