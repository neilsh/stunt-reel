# Journal: TRAINTNL 243's train and track offset

## 2026-12-02: the offset is the camera's turn, interpolated per word

- **Question**: why do TRAINTNL 243's train and its track sit about 10 px off the capture's, at every tick offset from -2 to +2 (#1547)?
  Is it the camera (the whole view) or the train's placement (the actors and their track prop)?
- **Method**: `main` `f264cd5`, canonical lavapipe in a cloud thread.
  Baseline `mise run parity -- --films traintnl` scored 0.9222066, equal to `expected/lavapipe.toml`.
  `parity_probe.py shift --reach 20 --world-reach 16` on that render, then `mise run frame -- --film traintnl --ticks 210,221,232,243,254,265`.
  The camera candidate is [`switches/DBG_CAM_PERWORD.diff`](switches/DBG_CAM_PERWORD.diff): in `interpolate_trajectory`, it takes each slice end's view direction (look-at point minus eye) to a heading (`atan2(x, z)`) and an elevation (`asin(y / |f|)`), lerps the heading the short way and the elevation linearly, and rebuilds the look-at point at the same distance from the lerped eye.
  Our player builds the view's forward axis from `Ry(-ry) * Rx(rx) * Rz(rz)` with roll innermost, so the forward axis depends on the pitch and heading words alone, and lerping heading and elevation is lerping those two words, as `0x3E6C` does ([`timeline-and-ticks.md` § 3.2](../../../research/formats/concepts/timeline-and-ticks.md#a-slot-moving-far-within-one-slice-is-not-a-cut)); it reads them back from the float look-at point, not from the slot's raw words, and leaves out `0x3E6C`'s fixed-point rounding.
  Swept with `mise run sweep -- --var DBG_CAM_PERWORD=0,1 --track evidence --target traintnl:221-257 --target balloon:223-255 --record <this folder> --topic camera-per-word --images <this folder>/images --no-build --jobs 4`; the targets are the slice pairs #1072's census put over 0.5 degrees ([`census.txt`](../../2026-11/1072_slot-angle-interpolation/census.txt)).
  Per-frame figures from the recorded [`sweeps/camera-per-word.toml`](sweeps/camera-per-word.toml), extracted to [`target-frames.txt`](target-frames.txt) (film, tick, SSIM baseline and candidate, index agreement baseline and candidate; then film, SSIM baseline, candidate, change).
- **Result**:
  - `shift` puts our actor silhouette's best offset at `dy` 10 (tick 232) and 20, the probe's reach (243, 254), and 0 at every other captured tick from 155 to 353; the flat ground gives the world shift nothing to hold on to, so the probe cannot split camera from actor here.
  - The frame panels show the train and its track moving together, and the camera turning fast to follow the train past it: the `shift` probe puts our silhouette high (`dy` 10 to 20) from 232 to 254 and nowhere else from 155 to 353, the three captured ticks in #1072's traintnl slice pairs 221 to 257, where the census found our lerped look-at direction up to 2.13 degrees off the per-word one (slice 233 to 245, which holds 243).
    At the 256 px focal length 2.13 degrees is `256 * tan(2.13°)` = 9.5 px.
  - With the switch, tick 243's index mismatch on the `mise run frame -- --var DBG_CAM_PERWORD=0,1` sheet falls from 28.2 % to 5.4 %, and the frames from 232 to 254 rise; tick 221 of each film is listed for comparison (TRAINTNL 221 is the first tick of the census pair 221 to 233; BALLOON 221 lies before balloon's pairs, which start at 223):

    | Film | Tick | SSIM before | after | Index agreement before | after |
    |---|---|---|---|---|---|
    | traintnl | 221 | 0.9265 | 0.8997 | 0.9544 | 0.9340 |
    | traintnl | 232 | 0.7891 | 0.9291 | 0.8097 | 0.9605 |
    | traintnl | 243 | 0.7356 | 0.9075 | 0.7174 | 0.9447 |
    | traintnl | 254 | 0.7477 | 0.9323 | 0.7523 | 0.9600 |
    | balloon | 221 | 0.8150 | 0.8963 | 0.9318 | 0.9694 |
    | balloon | 232 | 0.6014 | 0.9359 | 0.7160 | 0.9732 |
    | balloon | 243 | 0.6582 | 0.9172 | 0.8254 | 0.9707 |
    | balloon | 254 | 0.7684 | 0.9227 | 0.8651 | 0.9742 |

    Both films' 265 rise too (TRAINTNL 0.8657 to 0.9352, BALLOON 0.8924 to 0.9234); the census explains neither those nor BALLOON 221's rise.
    BALLOON 232 was the lowest-SSIM scored frame of the 2026-12-01 worst-frame survey, and TRAINTNL 243 its fourth.
  - Film SSIM: ctry 0.9505 to 0.9492, intro 0.9270 to 0.9271, land 0.9443 to 0.9428, balloon 0.9146 to 0.9225, traintnl 0.9222 to 0.9273, bomb 0.9334 to 0.9335, location 0.9249 to 0.9238.
  - TRAINTNL 221, the first captured tick of the target pairs, falls by 0.0268; a slice start should agree under both rules, so this is unexplained (the capture's pairing may put it inside the slice).
  - The sweep's verdict: `winner: none adopts (best DBG_CAM_PERWORD=1: target-frame guard traintnl:221 -0.0269)`; 124 frames fall by more than 0.005, the largest BOMB 2983 (-0.0404), and 152 frames outside the targets move by more than 0.005 (ctry 11, intro 4, land 13, balloon 3, traintnl 4, bomb 52, location 65).
    These are not guard failures: the adoption rule's per-frame guard counts target frames only, and CTRY, LAND and LOCATION fall less than the 0.002 film-mean guard.
    The listed fallers' pictures (BOMB 2983, [`images/bomb-2983-camera-per-word-guard.png`](images/bomb-2983-camera-per-word-guard.png)) show edges across the whole view moving, not one object (index mismatch 6.2 % to 7.8 %); outside the target pairs the census put the direction change at 0.38 degrees or less, `256 * tan(0.38°)` = 1.7 px.
  - #1553's 12-bit angle words (`PLAYONE` clears each camera word's low 4 bits, #1538) move the view by at most 15 BAM, 0.082 degrees, `256 * tan(0.082°)` = 0.37 px: too small for a 10 px offset.
- **Pictures** (capture, then `f264cd5`, then `f264cd5` with the switch; written by the sweep's `--images`):
  [`traintnl-221`](images/traintnl-221-camera-per-word.png) shows the target frame that fails the guard;
  [`traintnl-254`](images/traintnl-254-camera-per-word.png) and [`balloon-254`](images/balloon-254-camera-per-word.png) show target frames realigned;
  [`balloon-1046`](images/balloon-1046-camera-per-word-guard.png), [`ctry-276`](images/ctry-276-camera-per-word-guard.png), [`intro-2454`](images/intro-2454-camera-per-word-guard.png), [`land-683`](images/land-683-camera-per-word-guard.png), [`bomb-2983`](images/bomb-2983-camera-per-word-guard.png) and [`location-1542`](images/location-1542-camera-per-word-guard.png) show each other film's largest faller outside the targets (TRAINTNL's, 298 at -0.0100, has no picture).
- **Verdict**: the offset is the camera, not the train's placement: our player lerps the look-at point across a slice where `PLAYONE` lerps each angle word, and in the three traintnl slice pairs where the camera turns fastest the two directions part by up to 2.13 degrees.
  The approximating switch fixes TRAINTNL and BALLOON 232 to 254 but fails the adoption rule's per-frame guard on target frame TRAINTNL 221 (-0.0269), so it is not adopted; that fall and the 124 listed fallers may be the approximation's, not per-word interpolation's; a fix interpolates the slot's raw words, with #1553's quantisation, in a follow-up.
