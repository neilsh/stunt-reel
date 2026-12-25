# Journal

## 2026-12-25: outlines only on parts about a pixel wide

- **Question**: what do our models look like when only their parts about a page pixel wide keep an outline?
- **Method**: `stuntreel` on the patched game's `VAULT/LOCATION.FLM` and `BOMB.FLM`, `--look modern --width 1280 --height 800 --headless`, lavapipe.
  Column A draws the game's shapes; column B is our models on `main` at about 5bc2868, without 32-bit depth; column C is our models on this branch with those sides unoutlined.
- **Result**: cables, pylons and the bridge stay whole, and the dark line over the barn at BOMB 300 is gone.
  The stadium's yard lines and base lines draw white, after sides of thin slabs and of boxes of no height lost their outlines (review of #3563: they drew dim grey, then with dark ends, before).
  The floodlight heads at LOCATION 2700 are darker than on `main`: their white streaks were outlines.
- **Verdict**: awaiting the owner's look.
- **Lives in**: [`docs/modern-look.md`](../../../docs/modern-look.md).

![LOCATION 1500, bridge cables](./images/location-1500-bridge-cables.png)
![LOCATION 2700, ballpark](./images/location-2700-ballpark.png)
![LOCATION 4700, stadium yard lines](./images/location-4700-stadium-marks.png)
![LOCATION 5700, pylons](./images/location-5700-pylons.png)
![BOMB 300, line over the barn](./images/bomb-300-line-over-barn.png)
