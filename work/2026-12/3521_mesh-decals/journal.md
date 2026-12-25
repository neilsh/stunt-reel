# Journal

## 2026-12-25: a mesh decal exactly on a floor cut into other triangles

- **Question**: can a mesh decal stand exactly in its face's plane?
- **Method**: the stadium row for shape `0x0376` with its pitch laid by `Model::try_decal` on the field (the sample branch of #3521), at commit 9ce6a56 plus that recipe change, with `LIFT` set to 0 and then to 5e-4 m.
  `stuntreel shape-views --archive SUPERSET.ALL --shapes 0x0376 --open-models --views top --tile 720 --look <modern|mode13h>`, lavapipe.
- **Result**: at 0 the field shows through the pitch in both looks: the near touchline and most of one side of its surround are missing.
  At 5e-4 m both looks show all four lines and the whole surround.
- **Verdict**: adopted, `LIFT` = 5e-4 m, on the drawn result.
  Other margins and views were not swept.
- **Lives in**: [truncated-vertices.md § 3](../../../research/parity/drawing/truncated-vertices.md#3-decal-ties-on-world-props).
