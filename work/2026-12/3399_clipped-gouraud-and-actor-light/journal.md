# Journal

## 2026-12-24: the flat fill of a clipped Gouraud polygon

- **Question**: does filling a Gouraud polygon flat when a corner is clipped, as `PLAYONE`'s flat route does ([#3420](https://github.com/neilsh/stunt-reel/issues/3420)), match the captures better, and move no reference film?
- **Method**: commit `ef30244` against `629503c` (`main`), cloud lavapipe (`llvmpipe (LLVM 20.1.2, 256 bits)`), 320x200.
  `stuntreel --at-ticks` for the matching-pixel shares (equal palette indices over rows 0 to 184), `mise run batch-parity -- --stages render,score --rerun render --software-only` for four community films, and `mise run parity -- --no-build --software-only` for the seven reference films.
  The routes were re-read with `mise run re-tool -- disasm 0x995C 0x99C9` and `0x9A24 0x9A92` on the unpatched image.
- **Result**: `twars2-b`'s matching pixels rose from 36.6% to 52.2% at tick 210, 45.9% to 58.4% at 221, 36.7% to 49.6% at 441 and 39.5% to 52.0% at 452.
  All four community films' mean SSIM rose ([community-scores.csv](community-scores.csv)).
  The seven reference films' `ssim` equals the lavapipe expected table's to four decimals.
  A Modern-look still of `twars2-b` tick 441 is byte-identical on both trees.
  The picture is the capture, `main` and the change at tick 441: ![twars2-b tick 441](images/twars2-b-441-flat-walls.png)
  The walls are still a shade off, which is [#3421](https://github.com/neilsh/stunt-reel/issues/3421).
  The other three films, capture, `main` and the change, each at the frame that gained the most matching pixels among every 4th captured page:
  `britain-bob1` tick 8262, 51.7% to 73.7%: ![britain-bob1 tick 8262](images/britain-bob1-8262-flat-fill.png)
  `britain-bob2` tick 6788, 50.4% to 86.1%: ![britain-bob2 tick 6788](images/britain-bob2-6788-flat-fill.png)
  `collage4-todd` tick 4060, 93.1% to 98.6%: ![collage4-todd tick 4060](images/collage4-todd-4060-flat-fill.png)
- **Left over**: 43 of `twars2-b`'s 1,324 paired frames fell by more than 0.005 SSIM (worst 0.0172), in three runs: film ticks 6624 to 6766, 7129 to 7162 and 9780 to 10044.
  At ticks 6666, 7151 and 9801 the changed pixels are graded ground seen as a dark strip.
  At 9801 the capture holds the flat colour 7 on 826 of the 2,040 changed pixels and colour 15, which `main` drew, on 959.
  At 6666 and at 7151 it holds 7 on only 26 of 921 and 15 on 627, so most of the strip is not in the capture there.
  The picture is the capture, `main` and the change, from the top: ![twars2-b tick 9801](images/twars2-b-9801-moon-ground.png)
  Why `PLAYONE` shows colour 15 there is not established.
  Candidates, neither tested: a plate actor paints over that ground (`[Hypothesis]`), or `PLAYONE` sets no clip flag on that object (`0x9126..0x914D`); the plan's trial of the exact condition, over every 8th captured page at `6e3fa0ae`, gave the same film mean as the corner test.
- **Verdict**: adopted on the community films, as no reference film moved (the plan's decision 2).
- **Lives in**: [`terrain-shade.md` § 5](../../../research/playone-exe/terrain-shade.md#5-index-composition) and [ADR 0062](../../../docs/adr/0062-per-frame-gouraud-polygons-are-filled-by-playones-edge-walk.md).

## 2026-12-24: the actor's light in integers

- **Question**: does turning the light in `PLAYONE`'s integers, `2 * ((R · L) >> 16)` with the floored `R` of `0x8725` ([#3421](https://github.com/neilsh/stunt-reel/issues/3421)), match the captures better than the float rotation, without lowering a film or slowing `LOCATION`?
- **Method**: this change against `cfe550f` (`main`, with #3420), two release builds, cloud lavapipe (`llvmpipe (LLVM 20.1.2, 256 bits)`).
  `stuntreel --at-ticks 209,210,221,441,451,452,9835` on `twars2-b` at 320x200 for the matching-pixel shares (equal palette indices over rows 0 to 184 against the capture page of that film tick).
  `mise run batch-parity -- --films twars2-b,britain-bob1,britain-bob2,collage4-todd --stages render,score --rerun render --software-only --no-build` once with each binary, and `mise run parity -- --no-build --software-only` likewise for the seven reference films.
  `mise run ab -- --span 3680..=3979 --adapter lavapipe --rounds 4 --order alternate` for the loop time on `LOCATION`.
  The arithmetic was read with `mise run re-tool -- disasm` on the unpatched image: `0x8725..0x8811` (each product, or sum of two products, floored with `shl ax, 1; rcl dx, 1`), `0x895D..0x8967` calling `0x88FB..0x895C` (the three products summed to a high word) and `0x1D20..0x1D56` (the sum doubled).
  How far the read-back angle words move the light was measured with a Python copy of the rule, 6,000 random poses (seed 3421) for each of the lights `(99, 32766, -17)`, `(-12259, 30310, 2147)` and `(0, 32766, 0)`, comparing the film's words with the set of the same rotation that the quaternion gives back.
  With the pitch past 90 degrees 88 to 89% of the sampled poses differ, by up to 4 units in this sample; at exactly 90 degrees 78 to 79% differ, by up to 6 in this sample.
  Neither figure is a bound.
  Below 90 degrees the words come back unchanged (the test `the_angle_words_are_read_back_from_the_quaternion`).
- **Result**: the matching pixels of `twars2-b` rose from 52.2% to 91.1% at tick 210, 58.4% to 95.0% at 221, 49.6% to 96.8% at 441 and 52.0% to 98.4% at 452, and stayed at 94.0% at 9835.
  ![twars2-b tick 441](images/twars2-b-441-actor-light.png)
  The four community films' mean SSIM did not fall ([actor-light-community-scores.csv](actor-light-community-scores.csv)): SSIM barely sees one colour level.
  `twars2-b`'s mean index agreement rose from 0.9472 to 0.9656; the other three changed by under 0.00001.
  No frame of the four fell by more than 0.0005 SSIM.
  The reference films' mean SSIM over scored frames, `main` then this change: `ctry` 0.976591 and 0.976591, `intro` 0.970418 and 0.970419, `land` 0.974598 and 0.974598, `balloon` 0.963610 and 0.963650, `traintnl` 0.968006 and 0.968006, `bomb` 0.970902 and 0.970902, `location` 0.953593 and 0.953594.
  The largest frame fall among them is 0.00018, on `balloon`.
  `expected/lavapipe.toml` is repinned on this change.
  On `balloon` at tick 1057, the captured tick that gained the most matching pixels, all 142 changed pixels match the capture: ![balloon tick 1057](images/balloon-1057-actor-light.png)
  `LOCATION`'s median loop time was 3355.9 ms before and 3226.7 ms after, faster in 2 of 4 rounds, with byte-identical render stores ([actor-light-summary.md](actor-light-summary.md)).
- **Verdict**: adopted on the community films (the plan's decision 2).
  Of the reference films only `traintnl`'s mean fell, from 0.96800610 to 0.96800596, far under the 0.002 noise floor.
- **Lives in**: [`light.md` § 1.3](../../../research/playone-exe/light.md#13-a-rotated-actor-is-lit-by-r--l).
