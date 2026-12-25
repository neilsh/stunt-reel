# Journal

## 2026-12-25: our actors leave the 320x200 grid in the classic look

- **Question**: why flat marks on an actor's smooth-shaded faces come out ragged in mode13h, and whether drawing our actors unwalked and unplaced cures it ([the plan](https://github.com/neilsh/stunt-reel/issues/3619#issuecomment-8073270838) holds the planning trial).
- **Method**: GPU tests on hand-built shapes of ours at 640x480, lavapipe (`crates/stunt-render/tests/gpu/unplaced.rs`), each run against `d416071` with only the tests added, and with one part of the fix taken out.
- **Result**:
  On `main`'s renderer three fail: the smooth pentagon draws other pixels than the flat one, the thin strokes come out 4 or 2 pixels wide, and a face reaching behind the eye draws index 0x10, outside its corners' shades.
  Without the perspective shade, the face behind the eye fails.
  Without the outline depth rule, the ridge test fails on 47 rows with one face's pixel inside the other.
  The plan's slanted-edge test (single-pixel steps) passed on `main` for every shape tried, so it was replaced by the pentagon coverage test.
  Its flat-shape-on-the-ground test was dropped: an actor lying at height 0 on terrain is mostly hidden by it on `main` and on the branch alike (144 and 276 pixels of the face at 20 m, mostly outline).
