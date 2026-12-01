# Journal: the hill fins and `traintnl`'s wall order against the captures

## 2026-12-01: the captures at the fin and wall ticks

- **Question**: does `PLAYONE` draw the `OP_TAP` hill fins that the unsnapped viewer looks (#1500) hide on `ctry` 306 to 349, `land` 605 to 630 and `location` 3328 to 3350; is the fin `truncated-vertices.md` § 2's `location` 3334 wedge; and which prop does `traintnl` 1145's wall show in front?
- **Method**: `main` at `dbed82b`, lavapipe (`--software-only`, `lvp_icd.json`), the Mode 13h look at 320x200 with `--out-dir --at-ticks` through `parity_pipeline.render_film`, at the captured ticks in those spans: `ctry` 309, 320, 331, 342; `land` 606, 617, 628; `location` 3312, 3323, 3333 (film tick 3334), 3345, 3355; `traintnl` 1145, 1155.
  Each was paired with its reference capture frame by `parity_probe._strip_planes`, the crop probe's pairing, and drawn capture, ours and mismatch side by side.
  A one-off script (not committed) listed, per frame, each palette index our render draws on 10 or more pixels where the capture has at most a tenth as many ([`counts/indices-ours-not-capture.txt`](counts/indices-ours-not-capture.txt)); `mise run parity-probe -- register --with-props --time-reach 0 --shift-reach 24` gave the best whole-page shift on `ctry` 331, `land` 617 and `traintnl` 1145, and the side-by-side script counted mismatched pixels ([`counts/register-and-mismatch.txt`](counts/register-and-mismatch.txt)).
  The unsnapped viewer looks were not rendered here; the spike's stills show what they draw.
- **Result**:
  - **`ctry`**: the fin's blue-grey seam along the hill foot is palette index 205 (rgb 61, 85, 109), on the terrain layer: our render draws 57, 30, 68 and 46 pixels of it at 309, 320, 331 and 342, and the capture none at any of the four ([crop at 331](images/ctry-331-capture-mode13h-diff.png): capture, ours, mismatch).
    The capture's road edge there runs tan, grey and olive with the hill straight above it, which is what the spike's unsnapped stills draw.
    That index 205 is the fin's colour is read from the crop (the seam the spike's stills lose), not traced to the `OP_TAP` facet.
    The frame is registered: no page shift within 24 pixels raises backdrop agreement above the unshifted 0.784.
  - **`land`**: at 606, 617 and 628 our Mode 13h render draws no pale triangle above the horizon (by eye; the counts list no light index of ours missing from the capture), so these captured frames cannot show whether `PLAYONE` draws the fin; the spike's triangle was at 640x480 in the modern look.
    The capture's hill foot shows none either, in a frame framed about 4 pixels off ours (register: dx −4, dy −1).
    At 628 our render draws index 205 along one row (row 53, columns 174 to 307) on the props layer where the capture has none; it is not the terrain-layer seam of `ctry` and was not traced.
  - **`location`**: the capture frame at film tick 3334 (render tick 3333) still shows the city shot of 3323, while our render has already cut to the hill shot ([3323 and 3334](images/location-3323-3334-capture-mode13h-diff.png): capture, ours, mismatch; 63,968 of 64,000 pixels differ at 3334).
    So that frame's SSIM loss in § 2 was measured against another shot, and the fin cannot be checked there; at 3345 and 3355 neither the capture nor our render draws a tan strip under the ridge.
  - **`traintnl` 1145**: the capture's props stand visibly off ours (the hero aircraft and the wall's edges), and no page shift within 24 pixels lifts agreement past 0.824; the strip where shapes 1515 and 1523 swap is at most about three Mode 13h pixels wide, so the capture cannot say which belongs in front.
- **Verdict**: control (no change). Where the capture can decide (`ctry`), `PLAYONE` does not draw the fin seam, which the unsnapped viewer looks already match; `land`, `location` and `traintnl`'s wall cannot be decided from the captured frames, and nothing there argues for a change.
- **Lives in**: [`truncated-vertices.md`](../../../research/parity/truncated-vertices.md) §§ 2 and 5.
