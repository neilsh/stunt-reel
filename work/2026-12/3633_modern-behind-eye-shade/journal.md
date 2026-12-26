# Journal

## 2026-12-26: our actors shade in perspective in the viewer looks

- **Question**: does reading a Gouraud face's shade in perspective keep a smooth face of ours that reaches behind the eye within its corners' shades in the modern and diagnostic looks, and what else changes ([the plan](https://github.com/neilsh/stunt-reel/issues/3633) holds the planning trial).
- **Method**: GPU test `a_smooth_face_reaching_behind_the_eye_keeps_to_its_corners_shades` (`crates/stunt-render/tests/gpu/unplaced.rs`) over the three looks at 640x480, lavapipe, corners' shades `0x20` to `0x40`.
  Film renders, lavapipe, 640x480, `49af275` against this branch, both built `--release`.
  Seven reference films from `builds/patch3`, 24 ticks spread over each: with the game's shapes (`--game builds/patch3 --player builds/patch3/PLAYONE.EXE`) in the modern, diagnostic and Mode 13h looks, and with our models (`--force-open-models --open-models=data/open`) in the modern look.
  `ATA.FLM` (`--force-open-models`, modern): ticks 664, 725 and 740, then every 12th tick from 20 to 3980 (331 ticks), and the three ticks again with `--open-models` set to `ae31d19`'s `data/open` (before #3654 rebuilt the planes).
- **Result**:
  On `main`'s renderer the test fails with 77,387 (modern) and 78,570 (diagnostic) pixels outside the corners' shades, and the Mode 13h look passes; on the branch all three pass, and `cargo test -p stunt-render --test gpu` passes 377 with 1 ignored.
  Game's shapes: 168 of 168 modern and 168 of 168 diagnostic frames pixel-identical; all 195 Mode 13h store and preview files byte-identical.
  Our models, reference films: 166 of 168 frames identical; the other two change no more than 50 pixels by over 8 levels.
  `ATA` with today's planes: 328 of 331 frames identical, the other three change 1 or 2 pixels, none by over 8 levels, and ticks 664, 725 and 740 are identical: the wedge is no longer drawn there on `49af275`.
  `ATA` with `ae31d19`'s planes: ticks 664, 725 and 740 change 19,410, 16,282 and 18,360 pixels by over 8 levels.
  Before, tick 725 has the black and yellow wedge and all three have a reddish band on the lower-left sand face; after, none has either ([picture](images/ata-664-725-740-before-after-49af275.png), before left, after right).
- **Why the wedge is lavapipe's** (from the planning trial at `ae31d19`, a scratch shader writing each version of the shade to the page, lower-left 300x80 pixels): at tick 725 the perspective shade gave indices 85 to 93, the exact ratio `shade_w / w` 82 to 93, and lavapipe's `linear` value 82 to 108, finite, so the non-finite guard passes it.
  Drawing tick 725 with the exact ratio removed the wedge and kept the reddish band, which the perspective shade removed.
- **Not checked**: a real GPU.
