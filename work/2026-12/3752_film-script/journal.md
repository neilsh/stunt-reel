# Films as text: journal

## 2026-12-28: the interp word order

`flm.md` §§ 3.3 and 3.4 and `flm_slice.ksy` gave `interp`'s angle words as `rx, ry, rz`, while `FlmPlayer` and `FlmDocument` read them as `rz, rx, ry`.
The test, on the ten films of `builds/patch3/VAULT`: for each drawn slot with `SIF_MOVES` and `SIF_ROTATES` that moved 2 to 200 m horizontally since its last `interp` at an earlier tick (pairs at one tick are skipped, which leaves `BALLOON` and `PLANES` with none), compare the direction of travel with the heading `180° − word` of each reading.

| Film | Samples | `rz, rx, ry`: median heading error | `rx, ry, rz`: median heading error |
| --- | --- | --- | --- |
| BOMB | 236 | 0.1° | 0.7° |
| CTRY | 76 | 0.2° | 123.0° |
| HIGHWAY | 62 | 0.1° | 6.6° |
| INTRO | 370 | 0.0° | 15.7° |
| LAND | 106 | 0.0° | 90.0° |
| LOCATION | 304 | 0.0° | 44.8° |
| TOD | 171 | 0.0° | 90.0° |
| TRAINTNL | 102 | 0.1° | 95.3° |

The player is right and the two pages were wrong.
