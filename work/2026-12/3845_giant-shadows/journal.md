# Journal

## 2026-12-28: giant shadows black out the scene

- **Question**: do the three causes on [#3845](https://github.com/neilsh/stunt-reel/issues/3845) (round shadows at half size, flat ground hiding a shadow, a tilted plane under a slot that does not move) account for the films' black frames that we draw as sky or sea?
- **Method**: `mise run batch-parity -- --films collage4-elbarto,ufoact2-part01d,twars2-e3teaser --stages render,score --rerun render --software-only` on lavapipe, on `ffb8891` and on the fix (`4c51695` and the commit after it, which picks the shadow pipeline by the camera).
  [`black.py`](black.py) then counts, per scored tick, the pixels of the top 168 rows that are black in the capture and not in ours.
- **Result**: the figures for the three named ticks are in [`blackout.csv`](blackout.csv).
  Mean SSIM rose from 0.9100 to 0.9527 on `collage4-elbarto`, from 0.9679 to 0.9710 on `ufoact2-part01d` and from 0.9663 to 0.9741 on `twars2-e3teaser`.
  All 92 scored ticks of `collage4-elbarto` from 4456 to 5472 failed the 10% limit before, and none after, the worst at 0.05%.
  With the first commit alone, `ufoact2-part01d` 7410 stayed at 30.36%: both actors there are culled, so the frame painted no actor and the shadow kept the old pipeline.
  Pictures, original on the left: ![original, before and after](images/blackout-original-main-fix-4c51695.png)
- **Verdict**: adopted; the three ticks and the 92-tick span are within the limit, and no score fell.
- **Lives in**: [`actor-shadow.md`](../../../research/playone-exe/actor-shadow.md), [ADR 0081](../../../docs/adr/0081-actors-are-painted-over-each-other-in-the-scenery-walks-order.md).
