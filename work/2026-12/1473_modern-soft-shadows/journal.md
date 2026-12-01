# Journal: soft actor shadows in the modern look

## 2026-12-01: the passes, the pictures and what they cost

- **Question**: does the plan on #1473 (the modern main pass writes a shadow to the plane alone, a mask pass draws the shadows' union into an R8 mask against the main pass's depth, and a composite multiplies the colour by `1 - 0.5 m` through a tent filter with taps half a Mode 13h pixel apart) give the owner's soft, half-dark shadow, leave Mode 13h output alone, and cost the modern loop under the plan's 10% bar?
- **Method**: built on `ad98288` (`main`) in a cloud session (4 vCPUs, Ubuntu `mesa-vulkan-drivers` `25.2.8-0ubuntu0.24.04.5`, llvmpipe), as `crates/stunt-render/src/renderer/shadow.rs` and `shaders/shadow.wgsl`; the code is the commit this entry's commit follows, `COMMIT` below.
  Pictures: `stuntreel --look modern --headless --software-only --width 640 --height 480 --tick-range T..=T -o` on `ad98288` and on `COMMIT`'s tree; each sheet is, left to right, `ad98288`'s render, `COMMIT`'s, then a 4x crop of a shadow edge, `ad98288`'s above `COMMIT`'s.
  No captured frame is in them.
  Cost: the `timing loop` of a 60-frame modern `--video` of `CTRY 400..=459` at 1280x960, release builds, runs interleaved with `ad98288`'s; the command, every run and each stage's build are in [`timings.txt`](timings.txt).
  Stages 1 to 6 were working-tree builds on the way to `COMMIT`, stage 7 is `COMMIT`'s code; stages 4 and 6 split a stage with a temporary `SHADOW_PROF` switch, not committed.
  Mode 13h: `stuntreel --headless --software-only --out-dir` of the whole `CTRY.FLM` and `INTRO.FLM` on both trees, comparing the sha256 of `frames.zst`, `layers.zst` and `palettes.zst`.
- **Result**:
  - [`images/ctry-444-modern-soft-shadow.png`](images/ctry-444-modern-soft-shadow.png): `CTRY.FLM` tick 444, the hero's shadow over grass, black on `ad98288` and half-dark with a soft edge on `COMMIT`.
  - [`images/intro-1009-modern-soft-shadow.png`](images/intro-1009-modern-soft-shadow.png): `INTRO.FLM` tick 1009, a triplane standing on its shadow; no rim shows on its wheels at this size.
  - [`images/ctry-330-modern-soft-shadow.mp4`](images/ctry-330-modern-soft-shadow.mp4): `CTRY.FLM` ticks 330 to 630 (6 s, the low pass), `ad98288` left and `COMMIT` right, 30 fps.
  - Edge width: `a_shadow_edge_is_one_to_two_mode13h_pixels_wide_at_320_and_1280_wide` measured the 10% to 90% span down the centre column across the shadow's lower edge at 1.89 Mode 13h rows at 320x240 and 1.69 at 1280x960 (printed by a temporary `eprintln!` in the test).
  - Mode 13h stores: equal on both films (`CTRY` `276356a4811e47d6`, `b5716d2f01c1c8cd`, `cba93762cd9089e9`; `INTRO` `b7aa3b05b0e62fcf`, `4d0e3bdd077ec4a4`, `1916f08237b0d025`, the first 16 hex digits of each sha256).
  - Cost, medians of [`timings.txt`](timings.txt); `main`'s median drifted from 3949.1 to 4381.8 ms between stages, so each stage is read against its own interleaved `main` runs:

    | Stage | `main` | Branch | Change |
    |---|---|---|---|
    | 1. One pass of 25 taps over the whole view | 4381.8 ms | 6389.3 ms | +45.8% |
    | 2. Stage 1 with one tap | 4337.9 ms | 4938.1 ms | +13.8% |
    | 3. Composite over the shadows' box, four atomics a mask fragment | 3949.1 ms | 5720.2 ms | +44.9% |
    | 5. Each bound read first, written only when a fragment widens it | 4086.7 ms | 4637.6 ms | +13.5% |
    | 7. The filter as an x pass then a y pass (`COMMIT`) | 4225.0 ms | 4456.1 ms | +5.5% |

    Stage 7's five interleaved pairs were `+12.0%`, `+5.4%`, `+4.6%`, `+5.4%` and `+13.3%`.
    Stage 4 split stage 3 (two runs each, `noat`'s 265 ms apart): no shadow passes 4019.8 ms, an empty mask pass 4045.4 ms, the mask pass 5263.4 ms, the mask pass with its atomics never taken 4217.1 ms, every pass 5518.1 ms; so the unconditional atomics cost about 1.0 s of the 1.5 s.
    Stage 6 split stage 5: no passes 4141.0 ms, the mask pass 4139.3 ms, every pass 4525.7 ms; so the 25-tap composite over the box was then the cost, which stage 7's separable filter (10 taps a pixel) cut.
- **Verdict**: adopted at stage 7: the pictures show the owner's half-dark, soft-edged shadow at `PLAYONE`'s place, the GPU tests pass, the Mode 13h stores are unchanged, and the cost's median is `+5.5%`, under the plan's 10% bar, though two of five pairs ran over it.
  Stages 1 and 3 are rejected on cost; the owner signs the picture off on the PR.
- **Lives in**: [`render-a-film.md` § Watch it lit and fogged](../../../docs/howto/render-a-film.md#watch-it-lit-and-fogged) (what the shadow looks like and how it is drawn) and [`lavapipe-render-time.md` § Ruled out](../../../research/parity/lavapipe-render-time.md#ruled-out) (stages 1 and 3).
