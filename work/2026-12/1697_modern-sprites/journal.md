# Journal: OP_ANIMATE sprites in the modern look

## 2026-12-03: sprites as smoothed, feathered quads laid over the scene

- **Question**: does drawing each modern sprite as one textured quad, its art filtered by hand from the atlas, its silhouette feathered and laid over the scene, read like mockup panel 4, with the Mode 13h look untouched?
- **Method**: `stuntreel --headless --look modern --bloom --width 1280 --height 960 --tick-range T..=T -o` on `CTRY.FLM` 868 and `INTRO.FLM` 2738, at `main` `e9f5fe9` and at the branch, canonical lavapipe in a cloud session, beside the Mode 13h render; luma read from `--no-antialias` renders without `--bloom`; `mise run parity -- --software-only` at both commits.
- **Result**: Mode 13h, `main` and the branch, left to right: [`images/ctry-868-sprites-before-after.png`](images/ctry-868-sprites-before-after.png), [`images/intro-2738-sprites-before-after.png`](images/intro-2738-sprites-before-after.png), and a 1:1 crop of `INTRO` 2738, `main` beside the branch: [`images/intro-2738-sprites-zoom.png`](images/intro-2738-sprites-zoom.png).
  `mise run parity -- --software-only` at `e9f5fe9` and at `7a6f4e6`: `cmp` finds every film's `frames.zst`, `layers.zst`, `palettes.zst` and `shapes.zst` byte-identical (28 files, seven films), and every film's SSIM and IoU delta against `expected/lavapipe.toml` is 0.
  The brightest sprite pixel after the white mix, fog and `modern_finish` has Rec. 709 luma 0.965 on both films, over the bright pass's 0.86 to 0.90 ramp; the strongly red pixels under 0.86 average 0.78 (`CTRY`) and 0.76 (`INTRO`), so most of the orange stays out of the bloom, while yellow-white texels bloom.
- **Notes**: a first version filtered bilinearly (the plan's default) and feathered the bilinear coverage; the art kept visible texel steps and a checker of the cels' dithered orange and yellow, and its edge was narrower than panel 4's.
  Panel 4's mockup blurred the colour by a Gaussian of 0.5 texel and the mask by 0.9, so the shader now takes the 4x4 nearest texels with Gaussian weights, 0.5 texel for the colour and 0.7 for the coverage (`SPRITE_SOFT`).
  An isolated texel's filtered coverage is about 0.33 (alpha 0.07), so it nearly vanishes; a one-texel-thick line peaks near 0.58 (alpha 0.72), and a solid block of three by three or more stays opaque.
  The mockup drew the fire over the INTRO plane's wings; the branch keeps the walk's draw order, so the wings drawn after the sprite still cross it, as in Mode 13h.
