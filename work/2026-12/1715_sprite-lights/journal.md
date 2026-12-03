# Journal: explosions light nearby geometry in the modern look

## 2026-12-03: each fiery sprite as a point light

- **Question**: does treating each emissive `OP_ANIMATE` sprite as a point light (strength from its cel's emissive share, colour from its fiery texels, past the sun's cap) light the ground and props round CTRY's and INTRO's explosions visibly, with the Mode 13h look untouched?
- **Method**: `stuntreel --headless --look modern --bloom --width 1280 --height 960 --tick-range T..=T -o` on `CTRY.FLM` 868 and `INTRO.FLM` 2738 (`corpus/stisldem/VAULT`), at `main` `ae7f121` and at the branch, canonical lavapipe in a cloud session; `SPRITE_LIGHT_GAIN` tried at 0.6 (the plan's start) and 1.5, `SPRITE_LIGHT_REACH` at 4 sides; `mise run parity -- --software-only` with `main`'s binary and with the branch's.
- **Result**: `main` beside the branch at a gain of 1.5: [`images/ctry-868-sprite-lights-before-after.png`](images/ctry-868-sprite-lights-before-after.png), [`images/intro-2738-sprite-lights-before-after.png`](images/intro-2738-sprite-lights-before-after.png).
  At 0.6 the light was hard to see: it changed 231,282 pixels of CTRY 868 by a mean of 11 (summed over the three 0-255 channels) and 518,537 of INTRO 2738 by a mean of 3.5.
  At 1.5 the road and verge under CTRY's fireball and the house beside it turn warm, and INTRO's biplane and the sand round the fireball take a warm cast.
  `mise run parity -- --software-only` with `main`'s binary and with the branch's: `cmp` finds every film's `frames.zst`, `layers.zst`, `palettes.zst` and `shapes.zst` byte-identical (28 files, seven films), and both print the same SSIM, IoU and index scores for every film.
- **Notes**: the light's falloff shows faint one-level rings on flat ground in a difference image, under a visible step.
  The sprites cast no shadow of this light (out of scope), and a light steps with its cel at a tick change ([#1718](https://github.com/neilsh/stunt-reel/issues/1718) cross-fades cels).
