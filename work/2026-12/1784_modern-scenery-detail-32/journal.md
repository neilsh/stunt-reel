# Journal: modern-look scenery detail beyond 8

## 2026-12-04: which distance cuts thin the modern look's scenery

- **Question**: besides the `SP_1NODE` gate, does any distance cut drop scenery from the modern look, and what does `--scenery-detail` above 8 add?
- **Method**: release builds of `stuntreel` at `3788172` (before) and with a throwaway change (after) that gave no placement a `ScaleReach` gate and multiplied `reaches_a_pixel`'s zoom by the factor whenever `scenery_detail > 1`.
  `--headless --software-only --look modern --width 1280 --height 960 --tick-range T..=T -o`, each film's `corpus/stuntisl/VAULT` film with `--all captures/vault-<film>/archives/<FILM>.ALL --sidata corpus/siarchive/Developer/FreeFlight/SIDATA`, on the container's lavapipe; pixels counted where the greyscale difference exceeds 12.
  Factors 1, 8, 16, 32 and 64 with the after build on `balloon` 800, `bomb` 1904 and `location` 2894, and 8 against 64 on six more frames.
  Cost: `--report-timing` at 640x480, tick 800, one run per factor.
- **Result**:
  - Before against after at factor 8 differ by 0 pixels on all 11 frames: `location` 1500, 2894, 4200 and 5292, `ctry` 300, 700 and 1100, `intro` 1350 and 2500, `bomb` 1904, `land` 600.
  - 8 against 64 differ by 136 pixels on `location` 1500, 3,545 on `location` 2894, 446 on `intro` 2500, 7,291 on `bomb` 1904, 1,025 on `balloon` 800, 598 on `traintnl` 600, and 0 on `ctry` 700, `intro` 1350 and `land` 600.
  - Against 64: 16 differs by 446 pixels on `balloon` 800, 824 on `bomb` 1904 and 2,274 on `location` 2894; 32 by 0, 447 and 1,606.
  - By eye: `balloon` 800's horizon forest band is bare ground at 8 and wooded from 16; its far road turns from grey to a dirt colour at 32; `bomb` 1904's far trees and houses gain detail up to 64; a fence or rail line at the right of `location` 2894 appears only at 64.
  - World build in ms at factors 8, 16, 32 and 64: `balloon` 164, 212, 190, 181; `bomb` 37, 60, 73, 114. The one-frame loop: `balloon` 263, 284, 250, 287; `bomb` 122, 115, 123, 144.
- **Conclusion**: the `0x1B28` cut and the half-pixel cull drop nothing visible on these frames at factor 8; the gate does, past 8. 32 shows the forest and the road for a world build tens of ms longer.
- **Lives in**: [`lod.md` § 4.6](../../../research/playone-exe/lod.md#46-what-the-modern-looks-detail-factor-reaches).
- **Pictures**: `/mnt/project-files/far-scenery-detail/` in the project thread.
