# Journal

## 2026-12-26: Close actors drawn in their shape's unit

- **Question**: does holding an actor's register unit to its shape's own, `2^(1 − scale_index)` m, fix the faults of #3639 without harming other films?
- **Method**: `main` at `49af275` against the change (`e1ee600`), lavapipe.
  The figures were measured at `e1ee600`.
  A later commit leaves scale index 0 on the distance's unit, as `main` does: the reference films were rendered again and did not move, the community films were not.
  The seven reference films with `mise run parity -- --software-only`; seven community films with `mise run batch-parity -- --stages render,score`, every scored page.
- **Result**: per film in [`films.csv`](films.csv), the fault tick ranges per page in [`pages.csv`](pages.csv).
  Equal palette indices on `twars2-b`'s 43 fault pages rose from 0.9424 to 0.9682, 43 up and none down by over 0.001.
  On `egalloc5` ticks 7150 to 7920 they rose from 0.8377 to 0.8560, 47 up and 23 down.
  No reference film lost 0.002 SSIM: `intro` moved most downward, by 0.00017, and `balloon` most upward, by 0.0004.
  All seven community films rose in mean SSIM, `twars2-b` from 0.9422 to 0.9495.
  Single pages fall too: 212 `twars2-b` pages lose over 0.01 SSIM.
  Of the reference films' largest falls, `bomb` tick 1970 (SSIM down 0.017), `balloon` 827 (0.009) and `intro` 2927 (0.005) look close to `main` by eye, with edges moved by about a pixel.
  On ticks 892, 1717 and 2718 a black seam one row high and about 39 pixels long opens between ground sheets.
  Ticks 3895 (SSIM 0.952 to 0.928) and 13839 (0.985 to 0.974), from two other runs of those pages, look close by eye; the rest were not looked at.
- **Verdict**: adopted, because the unit is `PLAYONE`'s own and no reference film reaches the 0.002 margin.
  The pages that got worse are left to [#3662](https://github.com/neilsh/stunt-reel/issues/3662).
  That expected floors cause them is a guess.
  Each picture is the capture, `main`, then the change:
  `twars2-b` [tick 6667](images/twars2-b-6667-register-unit.png) and [tick 892](images/twars2-b-892-register-unit.png),
  `egalloc5` [tick 7911](images/egalloc-egalloc5-7911-register-unit.png) and [tick 7228](images/egalloc-egalloc5-7228-register-unit.png).
- **Lives in**: [`scene-walk-actors.md` § 7](../../../research/playone-exe/scene-walk-actors.md#7-the-unit-a-close-actor-is-drawn-in).

## 2026-12-26: The unit and the tie order, live

- **Question**: what unit and order does `PLAYONE` draw `egalloc5`'s two tunnel copies in?
- **Method**: `mise run debug-x -- --plan tools/dosbox-x/plans/actor-registers.toml --film <siarchive>/Films/MultiFLM/egalloC/EGALLOC5.FLM --build patch3`.
- **Result**: the run ended at its stop tick.
  Film ticks 7290 to 7343 hold 18 draws of the tunnel, two per page with origin words (10, 11, 11), 1/16 m, and draw matrices turned opposite ways, in the same order on each page.
  The planning run also [reported](https://github.com/neilsh/stunt-reel/issues/3639) that the order is slot 7 then 8 and that a replay from these words gives all 169 registers and 184 facing flags; neither was rechecked here.
- **Verdict**: control; the unit is the shape's own.
- **Lives in**: [`scene-walk-actors.md` § 7](../../../research/playone-exe/scene-walk-actors.md#7-the-unit-a-close-actor-is-drawn-in).

## 2026-12-26: Trials set aside

- **Question**: would replaying every vertex in whole numbers do better than the clamp?
- **Method**: the planning run's trial patch on `ae31d19`, lavapipe; figures as reported [on the issue](https://github.com/neilsh/stunt-reel/issues/3639), not rerun.
- **Result**: better on the faults (`twars2-b` 0.9720, `egalloc5` 0.8622), but `land` lost 0.030 SSIM.
- **Verdict**: set aside for the `land` regression, whose cause was not found.
- **Lives in**: [#3662](https://github.com/neilsh/stunt-reel/issues/3662).
