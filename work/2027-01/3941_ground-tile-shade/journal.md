# Journal

## 2027-01-01: black ramps run to entry 15 under the film's sun

**Question.**
Does running a ramp that starts on the blacks (entries 0–15) to its own top entry, not 12, give the ground tiles the floor's colour, and what does it do to black hulls?

**Method.**
Modern-look frames on lavapipe at base `fbaf98ee` and with the change to `modern_ramp_entry`, each beside the captured frame, at 320x185.
The figure is the mean per-channel absolute difference from the capture over the pixels the change moves.

**Result.**

| film, tick | pixels changed | before | after |
| --- | --- | --- | --- |
| `twars2-a` 8307 | 16,180 | 25.9 | 4.9 |
| `twars2-a` 9176 | 13,150 | 30.1 | 10.8 |
| `twars2-e` 12674 | 50,670 | 25.5 | 4.1 |
| `twars2-e` 6788 | 24,442 | 33.4 | 34.4 |
| `twars2-g` 1389 | 672 | 25.9 | 14.4 |
| `twars2-g` 551 | 4,359 | 34.1 | 49.5 |
| `ctry` 14 | 8 | 42.2 | 40.5 |
| `ctry` 276 | 10 | 26.6 | 23.5 |
| `ctry` 804 | 8 | 33.2 | 40.8 |
| `intro` 2300 | 30 | 65.3 | 57.5 |

The other 14 frames rendered (`ctry` 540, 1068, 1333; `intro` 12, 771, 1530, 3059, 3818; `location` 12, 1717, 3356, 4984, 6623, 8262) do not change in the modern look.
The Mode 13h frames of all 24 are byte-identical before and after.

By eye, the tiles at `twars2-a` 8307 and `twars2-e` 12674 take the floor's colour, and the black hulls in the `twars2-g` frames stay black.
At `twars2-g` 551 a hull band that was already lighter than the original gets lighter still.
The dark ground shapes at `twars2-e` 6788 do not come back: the plan on [#3941](https://github.com/neilsh/stunt-reel/issues/3941) puts them down to the flat fill of view-clipped polygons, which the modern look leaves out ([`modern-look.md`](../../../docs/modern-look.md)).

Reference films, original on the left, then ours before and after:
[`ctry` 276 and 804, `intro` 2300](images/ctry-intro-ground-tile-shade.png).

**Verdict.**
Adopted: the large ground areas move to the floor's colour, against one hull band in `twars2-g` 551 that gets worse, a mean 1.0 worse at `twars2-e` 6788 and 8 pixels worse at `ctry` 804.

**Lives in:** [`docs/modern-look.md`](../../../docs/modern-look.md).
