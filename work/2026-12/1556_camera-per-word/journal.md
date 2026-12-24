# Journal: Interpolate the camera's slot angle words per word, as PLAYONE does

## 2026-12-02: the view's words blended per word, then through the 12-bit lookup

- **Question**: does blending the view slot's three angle words one by one between keyframes, by `0x3E6C`'s rule, and building the view from the blended words through the 12-bit lookup, as `PLAYONE` does, raise parity without the per-frame falls of #1547's look-at switch?
- **Method**: on `c2bb8e9` (the camera record carries the view slot's raw words; pixel-neutral, `mise run parity` equals `expected/lavapipe.toml` on every film), `lerp_angle_word` blends each word as `start + ((end - start) * (frac >> 1)) >> 15` on the signed difference, and `view_from_words` masks the blended words (`word & 0xFFF0`) and builds the look-at point and roll.
  `DBG_CAM_PERWORD=0` keeps the look-at blend between keyframes, `1` blends per word (`switches/DBG_CAM_PERWORD.diff`).
  Track: evidence (`0x3E6C`'s angle blend, image `0x3ED4..0x3EF5`, and the builder's lookup at `0x8725`).
  The targets are the issue's; the frames #1547's switch failed the guard on (TRAINTNL 221, BOMB 2983, 2961, 2927, LOCATION 1542) are named here to be explained if they fall.
  One sweep, quoted before it runs:

  ```bash
  mise run sweep -- --var DBG_CAM_PERWORD=0,1 --track evidence \
      --target traintnl:221-257 --target balloon:223-255 \
      --record work/2026-12/1556_camera-per-word --topic camera-per-word-exact \
      --images work/2026-12/1556_camera-per-word/images --jobs 4
  ```
- **Result**: every film rises ([`sweeps/camera-per-word-exact.toml`](sweeps/camera-per-word-exact.toml), [`raw/sweep-camera-per-word-exact.txt`](raw/sweep-camera-per-word-exact.txt)): CTRY 0.9610 to 0.9666, INTRO 0.9441 to 0.9501, LAND 0.9496 to 0.9589, BALLOON 0.9257 to 0.9374, TRAINTNL 0.9382 to 0.9562, BOMB 0.9577 to 0.9641, LOCATION 0.9377 to 0.9409; the seven-film mean goes from 0.9449 to 0.9534.
  The target index agreement rises by +0.1705, and every target frame rises, the least TRAINTNL 221 at +0.0485 (0.8963 to 0.9448); TRAINTNL 243 rises by +0.2141 and BALLOON 232 by +0.3445.
  LAND 562, the keyframe mask's worst fall in #1553, goes from 0.7966 to 0.9358.
  The frames #1547's look-at switch lowered all rise: BOMB 2983 +0.0359, 2961 +0.0876, 2927 +0.0233, LOCATION 1542 +0.0038.
  28 frames fall by more than 0.005, one by more than 0.025: TRAINTNL 584 (-0.0358, [picture](images/traintnl-584-camera-per-word-exact-guard.png)), where the blended view leaves the page's top row uncovered by any layer (321 pixels, none in the baseline) while its prop mismatch falls from 639 to 443 pixels, so the fall comes with a gap in our top row's coverage, not a worse prop match; what should cover that row is not probed.
  The next are LOCATION 4313 (-0.0132, [picture](images/location-4313-camera-per-word-exact-guard.png)), where the platform's front edge moves a row, LOCATION 3477 (-0.0123, not pictured), BALLOON 1057 (-0.0107) and CTRY 925 (-0.0105, [picture](images/ctry-925-camera-per-word-exact-guard.png)), where the barn's front faces draw in another order; the other 23 fall by 0.0103 or less and are not probed one by one.
  The sweep's other pictures are the targets [TRAINTNL 221](images/traintnl-221-camera-per-word-exact.png), [254](images/traintnl-254-camera-per-word-exact.png) and [BALLOON 254](images/balloon-254-camera-per-word-exact.png), and the worst falls [BALLOON 1057](images/balloon-1057-camera-per-word-exact-guard.png) and [INTRO 2663](images/intro-2663-camera-per-word-exact-guard.png).
  `mise run judge -- --recheck` reproduces the winner line.
  For the films the sweep did not picture, `mise run frame -- --var DBG_CAM_PERWORD=0,1` (capture, look-at blend, per word) draws [BOMB 2961](images/bomb-2961-camera-per-word-exact.png) and [LAND 540](images/land-540-camera-per-word-exact.png), whose index mismatch falls from 6.9% to 2.1% of the page.
- **Verdict**: adopted by the evidence track's film-mean branch: every film rises, no target frame falls, and the guard frames #1547's switch failed on now rise.
  Why that switch failed is in #1553's record: it blended per word but left out the 12-bit lookup of each blended word ([most falls are the mask applied to keyframes](../1553_angle12-lookup/journal.md#2026-12-02-most-falls-are-the-mask-applied-to-keyframes-not-to-the-per-word-blend)).
  `mise run parity` on `8460c18` reproduces the switched row, and `expected/lavapipe.toml` is repinned on it.
- **Lives in**: [`timeline-and-ticks.md` § 3.2](../../../research/formats/concepts/timeline-and-ticks.md), [`framing-and-actors.md` § 5](../../../research/parity/drawing/framing-and-actors.md).
