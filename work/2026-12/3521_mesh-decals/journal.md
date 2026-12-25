# Journal

## 2026-12-25: a mesh decal exactly on a floor cut into other triangles

- **Question**: can a mesh decal stand exactly in its face's plane?
- **Method**: the stadium row for shape `0x0376` with its pitch changed, in an uncommitted edit of `crates/stunt-gen/src/recipes/stadium/mod.rs` on top of commit 9ce6a56, from slabs on the field to `Model::try_decal` rings (the surround, the inner field and the four lines), and `LIFT` set to 0 and then to 5e-4 m.
  That recipe change lands with the samples of #3521.
  `stuntreel shape-views --archive SUPERSET.ALL --shapes 0x0376 --open-models --views top --tile 720 --look <modern|mode13h>`, lavapipe.
- **Result**: at 0 the field shows through the pitch in both looks: the surround's whole near band is missing, with gaps in its far band and both long sides.
  In Mode 13h the near goal line is gone and both touchlines stop about halfway; in the modern look a sliver of the near goal line survives and the right-hand touchline stops short.
  At 5e-4 m both looks show all four lines and the whole surround.
- **Verdict**: adopted, `LIFT` = 5e-4 m, on the drawn result.
  Other margins and views were not swept.
- **Lives in**: [truncated-vertices.md § 3](../../../research/parity/drawing/truncated-vertices.md#3-decal-ties-on-world-props).
