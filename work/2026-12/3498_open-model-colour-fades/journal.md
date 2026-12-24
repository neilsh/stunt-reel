# Journal

## 2026-12-24: Fade the island palette after recolouring it

- **Question**: do open-model films lose their blue-grey cast when the fade follows the recolouring, and do daylight frames stay as they are?
- **Method**: `stuntreel --headless --software-only` in both looks, built at `dd86ee3` (before) and `905d997` (after), with `--force-open-models` on TRAINA 5950 and 9000, THEM2 10490, DOGFITE 2860, UFO2 4180, CITY 2457, COL5-1 1350 and CTRY 300 and 700, and without it on CITY 2457 and 8430.
  Colour is the mean, over a frame, of each pixel's highest channel less its lowest, out of 255 ([`compare.txt`](compare.txt)).
- **Result**:

  | Shot | Modern before | Modern after | Mode 13h before | Mode 13h after |
  |---|---|---|---|---|
  | TRAINA 5950 (no colour) | 13.5 | 5.1 | 12.6 | 0.0 |
  | THEM2 10490 (no colour) | 9.4 | 5.0 | 10.6 | 0.0 |
  | DOGFITE 2860 (half colour) | 50.8 | 24.7 | 50.3 | 22.3 |
  | UFO2 4180 (part colour) | 27.4 | 21.3 | 27.6 | 21.2 |
  | CITY 2457 (night) | 18.3 | 12.3 | 18.5 | 9.0 |

  CTRY 300 and 700 in both looks, and CITY drawn without `--force-open-models`, are byte-equal before and after.
  Ground that drew navy at night draws a dark olive.
- **Verdict**: adopted; it removes the colour a film's fade had taken out, and leaves these daylight frames byte-equal.
- **Lives in**: [`island_palette.rs`](../../../crates/stunt-core/src/island_palette.rs) and [the open-model colour rules](../../../docs/open-models/README.md#colour).

![Modern look, before and after](images/before-after-modern.png)

![Mode 13h look, before and after](images/before-after-mode13h.png)
