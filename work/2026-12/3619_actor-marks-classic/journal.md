# Journal

## 2026-12-25: our actors leave the 320x200 grid in the classic look

- **Question**: why flat marks on an actor's smooth-shaded faces come out ragged in mode13h, and whether drawing our actors unwalked and unplaced cures it ([the plan](https://github.com/neilsh/stunt-reel/issues/3619#issuecomment-8073270838) holds the planning trial).
- **Method**: GPU tests on hand-built shapes of ours at 640x480, lavapipe (`crates/stunt-render/tests/gpu/unplaced.rs`), each run against `d416071` with only the tests added, and with one part of the fix taken out.
- **Result**:
  On `main`'s renderer four fail: the ridge test, the smooth pentagon draws other pixels than the flat one, the thin strokes come out 4 or 2 pixels wide, and a face reaching behind the eye draws index 0x10, outside its corners' shades.
  Without the perspective shade, the face behind the eye fails.
  Without the outline depth rule, the ridge test fails on 47 rows with one face's pixel inside the other.
  The plan's slanted-edge test (single-pixel steps) passed on `main` for every shape tried, so it was replaced by the pentagon coverage test.
  Its flat-shape-on-the-ground test was dropped: an actor lying at height 0 on terrain is mostly hidden by it on `main` and on the branch alike (144 and 276 pixels of the face at 20 m, mostly outline).
  Film renders, `d416071` against this branch, lavapipe, 640x480:
  `PLANES.FLM` samples 11, 29 and 42 with the trial plane recipe (`35bf2fd6`, `main`'s 2 mm lift) draw stars, code letters and windows whole ([picture](images/planes-11-29-42-before-after.png), before left, after right).
  With the game's shapes (`--game patch3`, 40 samples each of the seven reference films and `PLANES.FLM`) 320 of 320 frames are byte-identical, and `mise run parity -- --software-only` moves no score.
  Five modern-look `PLANES.FLM` ticks are byte-identical.
  With our models (`--force-open-models`), 281 of 360 samples of the nine other `VAULT` films and 285 of 320 samples of eight community films change.
  The most changed frame of each of the eight films with the largest changes in either set was looked at: better or equal, with two losses.
  The `TRAINTNL` triplane loses crosses that showed through its wings.
  `COLCRED` sample 9 loses dark cockpit-like panes on a nose; the modern and diagnostic looks of the same tick draw none there.
  Shape views, the web player and a view-facing prop of ours were not compared.
- **Verdict**: adopted.
- **Lives in**: [`truncated-vertices.md` § 3](../../../research/parity/drawing/truncated-vertices.md#3-decal-ties-on-world-props).
