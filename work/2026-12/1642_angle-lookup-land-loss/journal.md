# Journal: does the 12-bit angle lookup still raise LAND's terrain loss on 628-760 and 771-1071

## 2026-12-02: on `main` the lookup lowers every LAND run

- **Question**: does the 12-bit lookup still raise `land`'s terrain loss on 628-760 (+11%) and 771-1071 (+8%), as [`terrain-loss.md` § 3](../../../research/parity/drawing/terrain-loss.md#3-playones-12-bit-angle-lookup-cuts-the-terrain-loss) measured at `87f76b8`, before #1556 blended the view's words one by one; and if so, does a constant view-angle offset or rounding to nearest recover it?
- **Method**: lavapipe, `main` at `4bc0a7a`, `land` only, a temporary switch ([`switches/DBG_A12.diff`](switches/DBG_A12.diff), the [plan](plan.md)'s): `DBG_A12_VIEW` and `DBG_A12_ACTOR` take 0 (the lookup), 1 (all 16 bits) or 2 (round to nearest, +8 then mask); `DBG_VIEW_OFF=roll:pitch:yaw` adds raw units to the view's words after the lookup.
  Each variant ran `mise run parity -- --software-only --no-build --films land`; #1551's [`terrain_split.py`](../1551_terrain-loss-split/terrain_split.py) split each tree's terrain loss, and [`runs_tab.py`](runs_tab.py) compared the runs.
  With the switch unset the film scores 0.9637, its pinned row to four places.
- **Result**: the rise is gone ([`raw/runs-a16.txt`](raw/runs-a16.txt), all 16 bits for view and actors, against the lookup).

  | Run | Share | Lookup against 16 bits, `87f76b8` | Lookup against 16 bits, `4bc0a7a` |
  |---|---|---|---|
  | 12-155 | 19.8% | | −21.1% |
  | 166-375 | 34.2% | | −25.4% |
  | 386-507 | 5.4% | | −14.6% |
  | 518-617 | 21.9% | −27% | −59.0% |
  | 628-760 | 8.3% | +11% | **−13.3%** |
  | 771-1071 | 10.5% | +8% | **−32.4%** |
  | film | | −8.7% | −31.1% |

  Shares are of the 16-bit render's terrain loss.
  The view carries 30.9 of the 31.1 points: with only the view's words at 16 bits the runs move as above to within 0.6 points ([`raw/runs-a16view.txt`](raw/runs-a16view.txt)); with only the actors' at 16 bits the film's terrain loss is 0.9% higher (386-507 5.2%, 166-375 1.6%) and 628-760 and 771-1071 do not move ([`raw/runs-a16actor.txt`](raw/runs-a16actor.txt)).
  Film SSIM: lookup 0.9637, all 16 bits 0.9504, view at 16 bits 0.9504, actors at 16 bits 0.9636.
  In the two runs three frames still lose terrain under the lookup: 749 (terrain loss 0.0027 to 0.0080, SSIM 0.9557 to 0.9436), 771 (0.0024 to 0.0072, 0.9523 to 0.9470) and 859 (0.0013 to 0.0029, 0.9739 to 0.9716); every other frame of the two runs moves by less than 0.0014.
  Elsewhere 320 (0.0386 to 0.0443, SSIM −0.0023) and 298 (+0.0023) rise too.
  With the actors through the lookup, a constant post-lookup view offset of one table step lowers the film's SSIM every way (yaw ±16: 0.9560 both; pitch +16: 0.9325, −16: 0.9222; roll +16: 0.9583, −16: 0.9591), and the view's words rounded to nearest lower it to 0.9488 ([`raw/view-variants.txt`](raw/view-variants.txt)); only film SSIM was read for these, and the plan's ±8 and ±1 offsets were not run.
- **Verdict**: the rise does not hold on `main`.
  Between `87f76b8` and `4bc0a7a` the view's words came to be blended one by one before the lookup (#1556), where the § 3 switch masked them at keyframes and blended a look-at, and terrain borders took lines at their plane's depth (#1578) and the walk's order (#1633); which of these removed the rise was not separated.
  Floor with no offset scores best of the eight view lookups tried, as the builder's `word >> 4` reads; a one-step constant view offset and rounding to nearest are ruled out as levers on `land`.
  Frames 749, 771 and 859 (and 320 outside the two runs) are left; not probed.
- **Lives in**: [`terrain-loss.md` § 3](../../../research/parity/drawing/terrain-loss.md#3-playones-12-bit-angle-lookup-cuts-the-terrain-loss).
