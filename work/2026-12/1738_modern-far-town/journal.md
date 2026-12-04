# Journal: modern-look scenery detail for the far town

## 2026-12-04: a detail factor on bomb's far town

- **Question**: does multiplying every `SP_1NODE` threshold in the modern look replace the far town's `OP_BLOCK` stand-ins with the houses' own models, at what cost, and does anything go missing?
- **Method**: a throwaway switch on `7191b37`: `STUNT_LOD_SCALE` multiplied the threshold in `GateView::lod_keeps_subtree` and the depth in `lod_reach`.
  `stuntreel --headless --software-only --look modern --bloom --width 1280 --height 960 --tick-range T..=T -o` on `corpus/stuntisl/VAULT/BOMB.FLM` with `--all captures/vault-bomb/archives/BOMB.ALL` and `--sidata corpus/siarchive/Developer/FreeFlight/SIDATA`, at ticks 1500 and 1904 and factors 1, 1.5, 2, 3, 4, 8 and 32, on the container's lavapipe (`/usr/share/vulkan/icd.d/lvp_icd.json`, 4 vCPUs); 1904 at 8 again with `--all target/linked/superset/SUPERSET.ALL` (`mise run superset-all`).
  A temporary `eprintln!` in the walk's `SP_1NODE` arm listed every gate's position, stand-in and split distance.
  Cost: the whole film at 640x480 with `--video`, three alternating rounds of factors 1, 4 and 8, wall time of each run.
- **Result**:
  - With the switch, which scaled every gate, from 4 up every far city block descends to its houses' models; at 1904 no `OP_BLOCK` square is left in the town band.
  - From 3 up the lighthouse island east of the town, a chain of gates at `[I1]` x −4872, z 8016 with split distances 1000, 500, 200 and 60 (stand-ins `0x033C`, `0x0339`, `0x0338` and `0x0335`..`0x0337`), vanishes with `BOMB.ALL`, leaving a boat; with `SUPERSET.ALL` the same frame draws the detailed lighthouse and jetty.
    `BOMB.ALL` lacks the finer shapes, and `ScnWalk::place` skips a shape `models` lacks without a word.
  - Wall time, rounds 1 to 3: factor 1 54.1, 55.6 and 57.3 s (mean 55.7 s); 4 63.5, 64.6 and 63.8 s (64.0 s, +15%); 8 64.3, 63.6 and 68.7 s (65.5 s, +18%).
    Ticks 1400..=1950 at 640x480 build 4,315 un-baked prop nodes at 1 and 6,697 at 8.
- **Verdict**: Neil chose factor 8 with a fallback for missing shapes ([plan](https://github.com/neilsh/stunt-reel/issues/1738#issuecomment-7407664229)).
- **Lives in**: [`lod.md` § 4.5](../../../research/playone-exe/lod.md#45-a-films-archive-lacks-the-finer-models-its-camera-never-needs).

## 2026-12-04: which gates keep `PLAYONE`'s split distance

- **Question**: which rule keeps the lighthouse's stand-in without leaving town blocks as squares?
- **Method**: `--scenery-detail 8` (this PR's `place_props`) with a temporary `eprintln!` for every placed and every missing shape, naming the innermost `near` gate it stands behind; the BOMB walk is the film's whole camera path.
  Then renders as in the entry above at 1904 and 1500.
- **Result**:
  - 603 gates have a missing shape directly behind them: 594 have none placed, 9 have some placed.
  - Keeping every gate with a missing shape at `PLAYONE`'s split distance left the town-centre block (raw 6832, 0, 5584, `ext` 63, split 100) as squares at 1904: 25 shapes placed, 14 missing (`0x0220`, `0x0223`, `0x0226` twice each, `0x0598` three times, `0x0666`, `0x0671`, `0x0673`, `0x06B5`, `0x06CA`).
    Without the fallback the same block at 1904 looks the same with `BOMB.ALL` as with `SUPERSET.ALL`.
  - Keeping a gate only when more shapes behind it are missing than placed draws that block's houses and keeps the lighthouse's stand-in: [`images/bomb-1904-far-town-detail-1-vs-8.png`](images/bomb-1904-far-town-detail-1-vs-8.png), [`images/bomb-1500-far-town-detail-1-vs-8.png`](images/bomb-1500-far-town-detail-1-vs-8.png).
- **Verdict**: adopted, the majority rule (`place_props`).
- **Lives in**: [`lod.md` § 4.5](../../../research/playone-exe/lod.md#45-a-films-archive-lacks-the-finer-models-its-camera-never-needs), [§ 5](../../../research/playone-exe/lod.md#5-ruled-out).

## 2026-12-04: the other films at 8

- **Question**: does `--scenery-detail 8` lose anything on the other reference films?
- **Method**: `--scenery-detail 1` and `8` at 640x480 on `location` 1500 and 2894, `land` 89 and 600, `intro` 1350 and 2500, `ctry` 700, `balloon` 800 and `traintnl` 600, each film's `corpus/stuntisl/VAULT` film and capture archive.
- **Result**: [`images/other-films-detail-1-vs-8.png`](images/other-films-detail-1-vs-8.png).
  `intro` 1350 is identical; the others gain detail (`location`'s far houses and road markings, `traintnl`'s rail ties, `balloon`'s far bushes); nothing that shows at 1 is gone at 8 at these ticks.
- **Verdict**: no change to the default.
