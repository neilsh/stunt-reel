# Journal: BALLOON 232's canopy

## 2026-12-02: the canopy is the camera's per-word turn

- **Question**: why is the striped "envelope" of `balloon` tick 232 (SSIM 0.601, the worst scored frame of the seven references) turned a few degrees off the capture's, when no tick offset of the whole render fixes it ([#1546](https://github.com/neilsh/stunt-reel/issues/1546))?
- **Method**: commit `f264cd5`, lavapipe (`VK_DRIVER_FILES` the lavapipe ICD, `--software-only`), the `vault-balloon` capture and corpus fetched with `mise run cloud-assets -- fetch --replace-unmarked`.
  [`switches.patch`](switches.patch) adds throwaway `DBG_` switches to `FilmTimeline::sample` (`DBG_ACT_DT` and `DBG_CAM_DT` take the actors or the camera from another tick, `DBG_AX`/`DBG_AZ` turn shape `0x7F08` about its own x or z axis, `DBG_CAMROLL` adds camera roll, `DBG_PERWORD=1` interpolates the camera's look direction as yaw and pitch angles) and prints each slot's quaternion and animate word from `stuntreel film-slots`; it is never committed.
  Single ticks ran through `mise run frame -- --film balloon --ticks 232 --software-only --var <switch>=<values>` and were measured with [`canopy_metric.py`](canopy_metric.py) (index agreement, IoU of the canopy's indices 16 and 48 and of the dark stripe 16 alone, the figure's centroid over indices 160 to 179); [`slot_words.py`](slot_words.py) turns slot 0's quaternion back into its three angle words.
  The film-wide verdict is `mise run sweep -- --var DBG_PERWORD=0,1 --track evidence --target balloon:223-255 --target traintnl:221-257 --topic per-word-camera --record <this folder>`; figures in [`sweeps/per-word-camera.toml`](sweeps/per-word-camera.toml).
- **Result**:
  - The "envelope" is not the balloon: it is the canopy of the paraglider, slot 0, shape `0x7F08`, whose suspension lines meet at the pilot's hands; the eye stands 1.1 m below that slot and looks up, and the balloon (slot 10, `0x412D`) is out of view.
    The shape has one `IPG`, no `OP_ANIMATE` and no rotation op (`stuntreel sod-trace`), so canopy and pilot are one rigid body.
  - The pilot is off too: its centroid sits at (174.0, 96.4) against the capture's (170.8, 87.6), 9 rows low; the sun disc sits 3 columns left and 2 rows low.
  - Slot 0's words hold still through the slice: roll −1.57 to −1.58 degrees and pitch −15.31 at each tick sampled from 221 to 255, yaw 83.9 to 86.8.
    Moving the actors alone by −2 to +2 ticks (`DBG_ACT_DT`) leaves index agreement at or below its 0.716 at every offset (−1 keeps 0.716, the others 0.672 to 0.699), and turning `0x7F08` about its own x axis by ±3 or ±6 degrees lowers it (0.645 to 0.698).
    Turning it about its own z axis by −4 or −5 degrees lines the stripes up (dark-stripe IoU 0.415 to 0.739, agreement 0.790) but drops the pilot further (centroid row 99.9); camera roll moves agreement by at most 0.005.
  - The eye does not move from tick 221 to 243 (DOS (2383.17, −324.27, 2077.61)), while the look-at point swings round the vertical: it lies at DOS (2548.9, −1305.6, 2165.4) at 221, (2340.7, −1307.4, 2229.0) at 232 and (1996.1, −1210.9, 2306.5) at 243.
    Our player lerps that point, 1000 m ahead, between the two slices; `PLAYONE`'s `0x3E6C` lerps each angle word ([`timeline-and-ticks.md` § 3.2](../../../research/formats/concepts/timeline-and-ticks.md#a-slot-moving-far-within-one-slice-is-not-a-cut)), so near the vertical a fast yaw turns the view like a roll about the eye's foot.
  - `DBG_PERWORD=1` (yaw and pitch of each slice's look direction lerped, the yaw the short way) at tick 232: index agreement 0.716 to 0.973, canopy IoU 0.764 to 0.970, dark-stripe IoU 0.415 to 0.957, pilot centroid (170.9, 87.8) against the capture's (170.8, 87.6).
  - The sweep: `balloon` 0.9146 to 0.9225 and `traintnl` 0.9222 to 0.9273 (`mean_ssim_scored`), mean of seven 0.9310 to 0.9323.
    `balloon` 221, 232, 243 and 254: SSIM 0.815, 0.601, 0.658, 0.768 to 0.896, 0.936, 0.917, 0.923; 298 0.868 to 0.867.
    `traintnl` 232, 243 and 254: 0.789, 0.736, 0.748 to 0.928, 0.908, 0.932; its 221 falls 0.927 to 0.900.
    The other five films fall: `ctry` −0.0013, `land` −0.0014, `location` −0.0010, `intro` +0.0001, `bomb` +0.0001; 124 frames fall more than 0.005 (123 outside the targets), the worst `bomb` 2983 by 0.0404, a shift of a row or two over the whole view.
  - The coordinator's lead from #1553, that `PLAYONE` drops each camera word's low 4 bits before its table lookup, moves a word by at most 16/65536 of a turn, 0.088 degrees, too little for the 2 to 3 degrees here.
- **Verdict**: cause found, prototype rejected by the adoption rule (`winner: none adopts`, the target-frame guard `traintnl` 221 −0.0269 and 123 frames outside the targets down more than 0.005).
  The prototype rebuilds angles from the record's look-at point rather than interpolating `PLAYONE`'s raw words, so its losses on the five other films are not evidence against per-word interpolation; [#1556](https://github.com/neilsh/stunt-reel/issues/1556), filed from #1547's matching sweep the same day, carries the raw words on the camera record and sweeps that.
  At tick 232 nothing specific to the canopy remains: under the switch the canopy and the pilot both land on the capture's; ticks 221, 243 and 254 were scored, not inspected.
- **Lives in**: [`framing-and-actors.md`](../../../research/parity/drawing/framing-and-actors.md#ruled-out), Ruled out; the camera rule itself in open question 7 there and [#1556](https://github.com/neilsh/stunt-reel/issues/1556).
