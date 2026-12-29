# Journal

## 2026-12-28: giant shadows black out the scene

- **Question**: do the three causes on [#3845](https://github.com/neilsh/stunt-reel/issues/3845) (round shadows at half size, flat ground hiding a shadow, a tilted plane under a slot that does not move) account for the films' black frames that we draw as sky or sea?
- **Method**: `mise run batch-parity -- --films collage4-elbarto,ufoact2-part01d,twars2-e3teaser --stages render,score --rerun render --software-only` on lavapipe, on `ffb8891` and on the fix (`4c51695` and the commit after it, which picks the shadow pipeline by the camera).
  [`black.py`](black.py) then counts, per scored tick, the pixels of the top 168 rows that are black in the capture and not in ours.
- **Result**: the figures for the three named ticks are in [`blackout.csv`](blackout.csv).
  Whole-film mean scored SSIM rose from 0.9100 to 0.9527 on `collage4-elbarto`, from 0.9679 to 0.9710 on `ufoact2-part01d` and from 0.9663 to 0.9741 on `twars2-e3teaser`.
  All 92 scored ticks of `collage4-elbarto` from 4456 to 5472 failed the 10% limit before, and none after, the worst at 0.05%.
  With the first commit alone, `ufoact2-part01d` 7410 stayed at 30.36%: both actors there are culled, so the frame painted no actor and the shadow kept the old pipeline.
  Pictures, original on the left: ![original, before and after](images/blackout-original-main-fix-4c51695.png)
  `mise run parity -- --software-only` on the fix: the seven reference films' mean SSIM is between −0.0000000 and +0.0000442 of the lavapipe expected scores.
  Some frames of `ufoact2-part01d` score worse than on `ffb8891`: 17 scored ticks fall by more than 0.001 and 8 by more than 0.005, the worst by 0.011 (tick 6227, 0.9578 to 0.9452).
  No tick of the other two films falls by more than 0.001.
  At 6227 ours draws a black shadow on the water under a ship that the capture does not have, and at 6458 the capture's shadow is narrower than ours.
  Both ships' slots (9 and 10, flags `0x17`) do not move, so ours lays their shadows level at `y = 0`; on `ffb8891` flat ground hid one and a code-8 box 6 m below ground the other.
  A throwaway patch that set both shadows' height (not committed; rendered without the credits font, so 260 text pixels of the capture's black are missed at every height) left 912 pixels of the top 168 rows black in ours alone at 0.9 m on tick 6458, against 3484 at 0 m, but no height tried (0 to 2 m) removed the shadow at tick 6227.
- **Verdict**: adopted; the three ticks and the 92-tick span are within the limit and each of the three films' mean rose.
  The worse frames are left open as [#3855](https://github.com/neilsh/stunt-reel/issues/3855) ([`actor-shadow.md` § Open questions](../../../research/playone-exe/actor-shadow.md#open-questions)).
- **Lives in**: [`actor-shadow.md`](../../../research/playone-exe/actor-shadow.md), [ADR 0081](../../../docs/adr/0081-actors-are-painted-over-each-other-in-the-scenery-walks-order.md).

## 2026-12-29: the level plane keeps to the parity look

Review of PR 3856 found that the level plane reached every look and the viewer's flown plane.
A still actor on a hill lost its shadow under the hill in the modern look, and a parked plane taken over kept the level plane in flight.
The scene now carries the level matrix beside the ground one (`ActorDraw::still_shadow_matrix`), none for a flown slot, and only the parity look draws through it.
An orthographic view draws the same shadow with or without the painted pipeline (dropping the projection check changed no pixel of it), so its test pins the page and cannot tell the two apart.
