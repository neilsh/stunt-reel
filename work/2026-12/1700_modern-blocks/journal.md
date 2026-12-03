# Journal: modern-look OP_BLOCK lamps and masses

## 2026-12-03: block census and the class rule

- **Question**: which `OP_BLOCK`s in the town stand-ins are lit windows or lamps, and which are masses, by a rule on their colour alone?
- **Method**: `stuntreel sod-trace` on `SUPERSET.ALL` for the models #1425's census names (`0x0669`..`0x066F`, `0x073D`, `0x036F`), taking the last `COLOR` before each `BLOCK`; palette lumas from `MODE_13H_PALETTE`.
- **Result**: 430 blocks, none under a `SHADE*` colour (no `SHADE` opcode in these models).
  The plan's default lamp rule, not pre-shaded and Rec. 601 luma at least 0.80, takes 72 blocks, 65 of them in index 56, a light grey (208, 204, 204) used at building sizes like every other mass; the rest are lighter greys (57 to 60), a pale green (167) and one yellow (218).
  A vivid rule, brightest channel at least 0.9 and HSV saturation at least 0.85, takes 24 entries, the palette's pure hues (202, 203, 209 to 212, 215 to 218, 240 and 242 to 254) and none of its greys or sky blues (224 to 230 reach 0.80 saturation at most); in the census it takes 3 blocks: 215 in `0x066C`, 216 and 218 in `0x066D`.
  The PR adopts the vivid rule, since a glowing grey building is not a lamp.

## 2026-12-03: the mass rim

- **Question**: does the plan's rim, the outer Mode 13h pixel mixed up to 0.5 toward `FOG_INDEX`, soften the far town?
- **Method**: `stuntreel --headless --look modern --bloom --width 1280 --height 960 --tick-range 1500..=1500 -o` on `bomb` (`target/linked/vault-bomb/BOMB.ALL`), once with `main`'s shader at `a8ddeb0`, once with the plan's rim and once with the adopted rim, canonical lavapipe in a cloud session; the far town's band, page rows 185 to 244 of the left quarter, scaled up four times.
- **Result**: [`images/bomb-1500-far-town-blocks.png`](images/bomb-1500-far-town-blocks.png), top to bottom: `main`, the plan's rim, the adopted rim.
  Most far-town blocks are one to three Mode 13h pixels in half-side, so the plan's rim covers most of each and reads as a pale frame round a dark core.
  The outer half pixel mixed up to 0.3 rounds and softens the squares without the frame, and is adopted (`BLOCK_RIM_WIDTH`, `BLOCK_RIM_FOG`).
  `bomb` 600 has no block in view and renders byte-identical.
