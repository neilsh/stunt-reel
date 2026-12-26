# Journal

## 2026-12-26: patch 131 draws in `PLAYONE.EXE`, and `island-mosaic` used FreeFlight's anchors

`[Bounded Observation]`, unpatched `PLAYONE.EXE` (`3c93493c5ec4eb64e4942ccaaa77d3fdb658fb5b5ab0f2454e57590ffe9977f4`, 102,703 bytes; `corpus/stuntisl/PLAYONE.EXE` and `playone-dist/PLAYONE.EXE` are byte-identical), `corpus/siarchive/Developer/FreeFlight/SIDATA/ANCHORPT.DAT` and `SCENERY.scn`, and `corpus/stuntisl/VAULT/LOCATION.FLM`.

### Why the two strips appeared

Issue #3656 reported two grey-ground strips beside the city channel (`x 3779, z 49`, about 0.3 ha; `x 4037, z -162`, about 0.7 ha) where the `island-mosaic` `game` panel drew water, also from 110 m up.

- `SP_GROUND` node `0x008C` in `SCENERY.scn` (`splitdist = 2499`, `ext = 1084`, centre `(3275, 0, -7)`) has coarse polygon `0x00A6` (colour `14`, 4 corners: `(2348, 144)`, `(3012, 596)`, `(4292, -384)`, `(3448, -384)`) over child `SP_GLEAF` `0x0600` (polygon `0x060E`, `MAP.BIN` record `131`, colour `14`, 8 corners: `(2348, 144)`, `(2408, 292)`, `(3012, 596)`, `(3440, 384)`, `(3936, -44)`, `(4292, -384)`, `(3448, -384)`, `(3248, -298)`).
- In `playone-dist/PLAYONE.EXE` (unpacked length 200,524, table at `0x15D44`), anchors `19`, `22`, `51`, `68` and `71` have `y = 0`.
  `ours` (`--force-open-models`) uses that table, so `ground_split::tree_ground` draws `0x060E` inside `splitdist = 2499` and gates `0x00A6` off.
- In `FreeFlight/SIDATA/ANCHORPT.DAT`, those five anchors have `y = -32768`.
  `island_mosaic.py`'s `game` variant passed `--sidata siarchive/Developer/FreeFlight/SIDATA`, so `terrain.rs`'s `patch_corners` rejected `MAP.BIN` record `131` (the same polygon as leaf `0x060E`) via `AnchorPoint::is_valid`, and `ground_split::verified_groups` left `0x00A6` ungated.
  `ground_split::tree_ground` applies the same `drawn()` check, and keeps the group under `PLAYONE.EXE` because that table has `y = 0` on anchors `51`, `68` and `71`.
- Between `0x00A6`'s NE edge `(3012, 596) -> (4292, -384)` and `0x060E`'s NE edge `(3012, 596) -> (3440, 384) -> (3936, -44) -> (4292, -384)` lies an 8.22 ha crescent (shoelace area) of colour-`14` grey ground.
  The two strips in #3656 are the uncovered parts of that crescent: `x 3758..3802` east of `0x02C9`/`0x02E6` and west of `0x0309` (about 0.37 ha around `x 3779, z 49`), and the waterfront beside `0x0324`/`0x0325` (around `x 4037, z -162`).

### Mosaics before and after switching `island_mosaic.py` to `--player`

Rendered on the release binary (`--look modern --no-vignette --no-build --game corpus/stuntisl`) over `s1` (`3720..3840`, `0..120`, height `110`, step `60x50`) and `s2` (`3960..4120`, `-240..-80`, height `110`, step `60x50`), with a blue-water mask `B - R > 40`:

- Before (default `--sidata`): `s1` had `557,128` game-only water pixels and `1,585` ours-only; `s2` had `186,088` game-only and `56,128` ours-only.
- After (default `--player playone-dist/PLAYONE.EXE`, matching `open_compare.py` and `open_model_stills.py`): `s1p` has `46,699` game-only (the wider open-model bridge deck) and `1,696` ours-only; `s2p` has `1,626` game-only (1-px edge alignment) and `56,153` ours-only.
- `s1` loaded `1,099,790` vertices / `1,880,964` indices with `ANCHORPT.DAT` vs `1,099,798` / `1,880,982` with `PLAYONE.EXE` (+8 vertices, +18 indices: one octagon, `0x060E`).
- `LOCATION.FLM` showed the same +8 / +18 delta (`5,510,861 / 10,178,700` vs `5,510,869 / 10,178,718`).

### Live `PLAYONE.EXE` check on `LOCATION.FLM` tick 3776

- Copied `corpus/stuntisl/VAULT/LOCATION.FLM` to `build/scratch/3656/loc_copy.flm`, built `LOC_COPY.ALL` with `film_archive.py make --game corpus/stuntisl --out build/scratch/3656/loc_all` (990,628 bytes, 66.9 s), and captured ticks up to 3923 with `capture_playone_reference.py --stride 37 --max-frames 106` (frame `0100` is film tick `3776`).
- Rendered tick `3776` at `320x200` (`--look modern --no-vignette`) with `--sidata` and with `--player`: `927` pixels differ above the UI bar (`y < 185`), and `695` of those are blue water (`B - R > 40`) in `loc3776_sidata` and not in `loc3776_player`.
- Note: `modern` (`320x200`) and Mode 13h (`320x185` above the bar) differ slightly in vertical crop, so the raw pixel overlay mixes the ground wedge with adjacent buildings.
- Inside those `695` pixels in `dosbox_loc` frame `0100`, `PLAYONE.EXE` draws `0` pixels of index `208` (ocean), `218` of index `14` (grey ground, RGB `[117, 105, 105]`), and `477` of building indices (seven near-neutral greys: `58`: 186, `47`: 125, `50`: 87, `53`: 21, `43`: 21, `49`: 18, `54`: 1; and warm tan `147`: 18, RGB `[158, 130, 121]`).
- Visually in `dosbox_loc` frame `0100`, the diagonal colour-`14` shoreline extends past the left white boxes and L-shaped building, matching `loc3776_player` and not `loc3776_sidata`.

### Ruled out

- **A missing or misdrawn `stunt-gen` water tile as the cause of #3656**: the difference persists when rendering the game's own shapes with `--sidata` vs `--player`, and live `PLAYONE.EXE` draws patch `131` (`0x060E`) at `LOCATION.FLM` tick `3776`.
- **Synthetic top-down `hold1.flm` / `hold1_s.flm` as a live DOSBox check**: both rendered up to `59,038` pixels of index `208` (`59,032..59,038` on `hold1` ticks 1–6; `59,033..59,038` on `hold1_s` ticks 1–3), `92` of index `198` down column `160` (`y = 0..91`) and `1` pixel of index `15` at `(160, 92)` in `dosbox-automation`, so they did not frame `(3779, 49)` in `PLAYONE.EXE`.

## 2026-12-26: the pinned captures show patch 131

`[Bounded Observation]`, lavapipe, `crates/` at `2882850`, captures archive `v2/captures-a172b8ea8ad2cdfa`, `playone-dist/PLAYONE.EXE` as above.
This replaces the crop-mismatched mask of the live check above as the evidence: it compares Mode 13h renders, which have the capture's geometry.

- Ran `mise run parity -- --software-only` as is, then again with `parity_pipeline.py`'s `--sidata <FreeFlight SIDATA>` temporarily replaced by `--player <data root>/playone-dist/PLAYONE.EXE` (not committed).
- SSIM, `--sidata` to `--player`: CTRY `0.9766` to `0.9763`, INTRO `0.9702` to `0.9702`, LAND `0.9750` to `0.9750`, BALLOON `0.9640` to `0.9641`, TRAINTNL `0.9681` to `0.9681`, BOMB `0.9710` to `0.9710`, LOCATION `0.9536` to `0.9545`.
- Per pixel, rows `0..185`, each captured page against both renders of its `render_tick`, over pixels where the two renders differ (capture equals `SIDATA` / equals `--player` / neither): CTRY `794` / `873` / `1,525`; INTRO `1,359` / `740` / `4,032`; LAND `1,797` / `696` / `588`; BALLOON `55` / `123` / `5`; TRAINTNL `0` / `11` / `0`; BOMB `142` / `38` / `1,426`; LOCATION `3,855` / `36,571` / `3,009`.
- LOCATION, pixels where `SIDATA` renders `208` and `--player` renders `14`: `29,186`; the capture holds `14` on `28,116` and `208` on `73`.
  Tick `6700` has the most (`2,496`, of which the capture holds `14` on `2,486`): grey ground runs along the channel's waterfront as in the `--player` render.
