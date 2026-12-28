# Journal

## 2026-12-28: the off-centre drop in the viewer looks

- **Question**: does applying `sphere_corner`'s 256-pixel drop in the viewer looks uncover `egalloc-egalloc7` 6612 without moving a Mode 13h pixel?
- **Method**: lavapipe, `main` at `8e47cb9` against `91559b1`.
  `mise run frame -- --film <data root>/corpus/siarchive/Films/MultiFLM/egalloC/eGALLOC7.FLM --ticks 6612 --look both --scale 3 --software-only` for each build.
  `mise run parity -- --software-only` for each build, the `main` stores kept aside, then `mise run parity-residue -- <main stores> build/parity/ours`.
  A 960x540 modern still of the same tick by `stuntreel --look modern --at-ticks 6612 --width 960 --height 540 --software-only`, on `91559b1`.
- **Result**: on `main` the modern still is a dark surface; on `91559b1` it shows the room and its three people, at 320x200 and at 960x540 (the 960x540 still was made on `91559b1` only).
  Every Mode 13h parity tick of the seven reference films is identical between the builds (balloon 1180, bomb 3719, ctry 1320, intro 3807, land 1122, location 8252, traintnl 1221 ticks, 0 differing), and each film's score is unchanged (SSIM ctry 0.9766, traintnl 0.9690, balloon 0.9666, land 0.9753, intro 0.9704, bomb 0.9715, location 0.9559).
  Before on the left, after on the right: ![egalloc7 6612, modern look, before and after](images/egalloc7-6612-sphere-cover-before-after.png)
- **Verdict**: adopted; the spheres that covered the modern frame are dropped, as in Mode 13h.
  The looks still differ elsewhere in the frame: the backdrop is near-white in the modern still and dark grey in Mode 13h, and part of the lettering is lost.
- **Lives in**: [`truncated-vertices.md` § 5](../../../research/parity/drawing/truncated-vertices.md#5-the-viewer-looks-on-unsnapped-vertices).
