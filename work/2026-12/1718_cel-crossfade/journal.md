# Journal: cross-fading a modern sprite's cels

## 2026-12-04: a centred cross-fade, byte-identical without one

- **Question**: does fading a sprite's drawn cel with its neighbouring frame near a frame switch smooth the modern look's explosions, with the Mode 13h look and a sprite with no fade untouched?
- **Method**: the plan's centred blend (the drawn frame at least half, the nearer neighbour up to half by the fraction of the bank word through the frame; `cel_blend` in `crates/stunt-core/src/scene/sprite.rs`), carried to `sprite_colour` in `mode13h.wgsl` as a second `ModelUniform` word pair.
  Canonical lavapipe in a cloud session; `main` at `784db8c` beside the branch's working tree, built before a lint-only rewrite of `cel_blend`'s index arithmetic that its unit tests cover.
  `mise run parity -- --software-only` at both, then `cmp` of every store file.
  A third binary, the branch with the fade's uniform write switched off, rendered `stuntreel --headless --look modern --bloom --width 640 --height 480 --tick-range T..=T -o` at `CTRY.FLM` 860, 868, 876, 884 and `INTRO.FLM` 1508, 2730, 2738, 2746 beside `main`.
  Clips: `--fps 50 --video` of `CTRY` 840–900 and `INTRO` 2700–2760 in the Mode 13h look, the modern look with `--bloom` at `main`, and the same at the branch, left to right, played at half speed.
- **Result**: the parity stores are byte-identical (`frames.zst`, `layers.zst`, `palettes.zst` and `shapes.zst` of seven films, 28 files), and every film's SSIM and IoU match `main`'s to the printed four places.
  The eight modern frames without the fade's write are byte-identical to `main`'s, so in those eight frames the shader's path without a fade draws as before.
  Clips: [`images/ctry-840-900-crossfade.mp4`](images/ctry-840-900-crossfade.mp4), [`images/intro-2700-2760-crossfade.mp4`](images/intro-2700-2760-crossfade.mp4); four consecutive frames of each, the same three panels: [`images/ctry-crossfade-strip.png`](images/ctry-crossfade-strip.png), [`images/intro-crossfade-strip.png`](images/intro-crossfade-strip.png).
  At the branch the explosion's cels change by a mix of two cels where `main` swaps one cel for the next.
- **Notes**: the explosion's light (#1715) still keys on the drawn cel alone (decision 6 of the [issue's plan](https://github.com/neilsh/stunt-reel/issues/1718#issuecomment-7395288698)); its stepping was not measured.
  Fading a cel with itself at half weight moves no channel by more than 1 of 255 (`fading_a_cel_with_itself_changes_nothing` in `crates/stunt-render/tests/gpu/modern_sprite.rs`).
