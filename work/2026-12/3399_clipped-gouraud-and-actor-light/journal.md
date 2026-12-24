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
