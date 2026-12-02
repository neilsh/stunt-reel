# Journal: Build view and actor rotations from PLAYONE's 12-bit angle lookup

## 2026-12-02: view and actor words through the builder's 12-bit lookup

- **Question**: does building the view and every actor rotation from the slot angle words with their low 4 bits cleared (`word & 0xFFF0`, the builder `0824:04E5`'s `word >> 4` lookup into 4096-entry tables, [`coordinates-and-units.md` § 3.4](../../../research/formats/concepts/coordinates-and-units.md)) raise parity, and which part, view or actors, moves which frames?
- **Method**: on `e2914ba`, two switches (`switches/DBG_ANGLE12.diff`): `DBG_ANGLE12_VIEW` masks the view slot's three words at each keyframe (the camera's forward and its roll), `DBG_ANGLE12_ACTOR` masks every actor slot's words before the slerp.
  Exact `sin`/`cos` of the masked angle stand in for the tables, which differ from it by at most about 0.5 BAM (the plan on #1553).
  Track: evidence (image `0x8725`, the builder's lookup).
  One sweep, quoted before it runs:

  ```bash
  mise run sweep -- --var DBG_ANGLE12_VIEW=0,1 --var DBG_ANGLE12_ACTOR=0,1 \
      --track evidence --record work/2026-12/1553_angle12-lookup --topic angle12 \
      --target bomb:1580-1912 --target land:540-540 --target land:606-606 \
      --images work/2026-12/1553_angle12-lookup/images
  ```

- **Result**: every film rises with the view words masked ([`sweeps/angle12.toml`](sweeps/angle12.toml), [`raw/sweep-angle12.txt`](raw/sweep-angle12.txt)).
  Mean SSIM over the seven films goes from 0.9314 to 0.9447 with the view alone and to 0.9449 with view and actors: CTRY 0.9512 to 0.9610, INTRO 0.9272 to 0.9441, LAND 0.9452 to 0.9496, BALLOON 0.9147 to 0.9257, TRAINTNL 0.9221 to 0.9382, BOMB 0.9335 to 0.9577, LOCATION 0.9258 to 0.9377 (view and actors).
  The target index agreement rises by +0.0376 (view alone; +0.0368 with actors), with no target frame falling: the worst target frame is BOMB 1607 at +0.0245, and LAND 540 rises from 0.8056 to 0.9097.
  The actors alone move no film by more than +0.0003, and added to the view they move each film by -0.0001 to +0.0006, inside the 0.002 noise floor.
  103 frames fall by more than 0.005 with the view alone, 101 with both; the worst are LAND 562 (-0.1229), INTRO 2729 (-0.1017), BOMB 3004 (-0.0722), LOCATION 6271 (-0.0551) and LAND 551 (-0.0544).
  `mise run judge -- --recheck` reproduces the winner line.
  The sweep's pictures (capture, baseline, view mask) are the targets [BOMB 1607](images/bomb-1607-angle12.png), [1662](images/bomb-1662-angle12.png), [1717](images/bomb-1717-angle12.png), [1772](images/bomb-1772-angle12.png), [1882](images/bomb-1882-angle12.png), [LAND 540](images/land-540-angle12.png) and [606](images/land-606-angle12.png), and the worst fall of each film: [BOMB 3004](images/bomb-3004-angle12-guard.png), [LAND 562](images/land-562-angle12-guard.png), [CTRY 661](images/ctry-661-angle12-guard.png), [INTRO 2729](images/intro-2729-angle12-guard.png), [BALLOON 496](images/balloon-496-angle12-guard.png), [TRAINTNL 386](images/traintnl-386-angle12-guard.png) and [LOCATION 6271](images/location-6271-angle12-guard.png).
- **Verdict**: adopted, view and actors, by the evidence track's film-mean branch: every film rises and no guard fails.
  The sweep names the view alone the winner, because the actor term is within noise; the plan on #1553 adopts the actors as well when they lower no film's mean by more than 0.002 against the view alone, and they lower none.
  The entry below explains the 103 falls.
  `mise run parity` on the committed code reproduces the both-switches row to four places, and `expected/lavapipe.toml` is repinned on it.
- **Lives in**: [`coordinates-and-units.md` § 3.4](../../../research/formats/concepts/coordinates-and-units.md).

## 2026-12-02: most falls are the mask applied to keyframes, not to the per-word blend

- **Question**: why do 103 frames fall when the view's words are masked, though `PLAYONE` masks them?
- **Method**: on `e2914ba` with the switches of the entry above, three probes.
  1. A census ([`switches/census_tmp.rs`](switches/census_tmp.rs), a throwaway player test): for each captured tick inside a slice whose view slot does not change, the view direction three ways, each compared with `PLAYONE`'s model, which blends each word with `0x3E6C`'s integer rule and then masks it: our look-at blend of the full words (baseline), our look-at blend of the masked keyframes (the switch), in degrees.
     [`falls.py`](falls.py) joins it with the sweep's frames into [`raw/falls.txt`](raw/falls.txt).
  2. `mise run parity-probe -- register` on every falling tick of six films, baseline and switch ([`raw/register-falls.txt`](raw/register-falls.txt)).
  3. A second sweep, quoted here before it ran, adding two values to the view switch inside `interpolate_trajectory` (`switches/DBG_ANGLE12.diff`): `2` reads each keyframe's elevation and heading words back from its look-at direction (exact while pitch stays inside ±90 degrees) and its roll word from its roll, blends each word by `0x3E6C`'s rule, masks it, and builds the view from the result; `3` does the same without the mask.

     ```bash
     mise run sweep -- --var DBG_ANGLE12_VIEW=0,1,2,3 --track evidence \
         --record work/2026-12/1553_angle12-lookup --topic angle12-perword --no-build --jobs 4
     ```
- **Result**:
  1. The census does not sort the falls: on 59 of the 103 the masked keyframe blend sits closer to `PLAYONE`'s view than the baseline does, 28 further, 16 within 0.01 degrees.
     Across all 1,687 scored ticks the switch sits closer on 1,325 and further on 102.
  2. The register probe does not sort them either: of 81 falling ticks with backdrop edges in both renders, the switch's backdrop agrees better (by more than 0.01) on 12, the same on 24 and worse on 45; on TRAINTNL 364, 386 and 397 and BOMB 2718 the switch's backdrop agrees at 1.000 one or two render ticks later, a timing error the baseline's view had hidden.
  3. The second sweep sorts them ([`sweeps/angle12-perword.toml`](sweeps/angle12-perword.toml), [`raw/sweep-angle12-perword.txt`](raw/sweep-angle12-perword.txt)).
     Blending per word and then masking (`2`) raises the seven-film mean from 0.9314 to 0.9514 and every film above the keyframe mask: CTRY 0.9649, INTRO 0.9467, LAND 0.9576, BALLOON 0.9344, TRAINTNL 0.9545, BOMB 0.9625, LOCATION 0.9393.
     Only 12 frames fall by more than 0.005, the worst LOCATION 3752 at -0.0190 and INTRO 2729 at -0.0175; 93 of the 103 keyframe-mask falls are gone, among them LAND 562 (-0.1229 to +0.0185) and BOMB 3004.
     Blending per word without the mask (`3`) reaches only 0.9333, with 97 frames falling and the worst at -0.0367.
     On #1556's frames, blending per word then masking moves TRAINTNL 221 by +0.0183, BOMB 2983 by +0.0463, BOMB 2961 by +0.0635, BOMB 2927 by +0.0612, LOCATION 1542 by +0.0140, TRAINTNL 243 by +0.2124 and BALLOON 232 by +0.3469; without the mask they move by -0.0235, -0.0367, -0.0362, -0.0328, -0.0247, +0.1723 and +0.3344.
- **Verdict**: control.
  Most of the falls belong to the keyframe-masking class the plan on #1553 named: between keyframes `PLAYONE` masks the blended word, and our player blends masked keyframes.
  Blending per word before masking clears 93 of the 103 and shrinks the rest; ten still fall by more than 0.005 under it, none by more than 0.025 (keyframe mask, then per word then mask): INTRO 2729 -0.1017, -0.0175; LAND 749 -0.0356, -0.0123; LOCATION 562 -0.0208, -0.0091; LAND 320 -0.0143, -0.0113; INTRO 2333 -0.0132, -0.0077; LOCATION 3752 -0.0128, -0.0190; LAND 771 -0.0091, -0.0079; BALLOON 188 -0.0076, -0.0071; INTRO 1211 -0.0072, -0.0072; INTRO 2509 -0.0066, -0.0066.
  On INTRO 2729 (an explosion over the desert, no backdrop edge for the register probe) the masked keyframe blend already matches `PLAYONE`'s view in the census, so what its remaining fall is stays open, as do the other nine.
  No guard frame is left unexplained by more than 0.025 once the mask goes where `PLAYONE` applies it; neither change is right alone: each of the two candidate rules, per-word blending (#1556) and the 12-bit mask (#1553), fails the per-frame bound on its own, and together they pass it with the largest gain either has shown.
  #1553 lands the keyframe mask; #1556 moves the mask into the per-word blend once the camera record carries the words.
- **Lives in**: [`coordinates-and-units.md` § 3.4](../../../research/formats/concepts/coordinates-and-units.md), [`timeline-and-ticks.md` § 3.2](../../../research/formats/concepts/timeline-and-ticks.md).
