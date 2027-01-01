# CTRY road dots

## 2026-12-31: Ground order beside the road

**Question** — Why does Patch #3 hide blue dots above the road at tick 331, and does it match the capture better?

**Method** — On `b3f34ad` with Mesa 25.2.8 as the sole Vulkan ICD (llvmpipe LLVM 21.1.7), run:

```sh
mise run parity -- --films ctry --software-only
mise run frame -- --film ctry --ticks 331 --look both --scale 3 --software-only
```

The baseline scored 0.9768 SSIM and 0.9973 IoU on 114 of 121 frames.
The adapter differs from the pin.
Log the reference call at `parity_pipeline._execute` and replay its Mode 13h arguments with fresh output directories.
Use NewPLAY's VAULT CTRY, the linked archive, FreeFlight SIDATA with SCENERY.scn present, the demo font, 320×200 with 185 viewport rows and `--software-only`.
Stock's compressed frame plane matched the sheet source byte for byte.
Before comparing NewPLAY's `--player PLAYONE.EXE` (logged as Patch #3), select x 120–159 and y 18–31 inclusive, from the top left.
Repeat with `--at-ticks 320,331,342` for the neighbouring captures.
The untagged probe build reproduced both original index planes at 331.

The [pixel table](pixels.csv) gives native palette indices at each coordinate except for the last two columns.
Reproduce the columns with these temporary probes:

- `s`, `p` are stock and player.
  For `sa` and `pa`, exchange just `Island.anchors` in `read_island` before scene assembly.
- For `tree`, call `tree_ground` on file scenery in `world/assemble.rs`.
  For `map`, supply the stock map to the player island and explicitly select map areas and `verified_groups` on image scenery.
  These preserve the respective walks.
- For `st` and `pt`, replace the terrain palette index in `terrain.rs` with the zero-based area index on stock and player respectively.
  Read tags on terrain pixels, leaving other layers in their original colours.
  Match areas to leaves by ordered anchor indices and check colour, word index and group membership before reordering.
- For `late`, remove area 4 and insert it at index 77 on stock before `TerrainSurface::new`.
  For `early`, move player area 48 to index 14.
  Remap coarse and fine group indices by the same permutation and construct gates and `GroundOrder` from the reordered areas.
  Neither move edits a polygon or the walk.

| MAP record | Leaf word (decimal) | Stock area | Player area | Colour | Gate |
| --- | --- | --- | --- | --- | --- |
| 4 | 413 | 4 | 48 | 195 | none |
| 8 | 21486 | 8 | 131 | 163 | none |
| 70 | 160 | 62 | 17 | 205 | coarse, 749 |
| 83 | 691 | 75 | 14 | 231 | fine, 749 |
| 84 | 704 | 76 | 15 | 231 | fine, 749 |
| 85 | 717 | 77 | 16 | 231 | fine, 749 |

**Result** — [Capture, stock, player and the two order controls](images/road-b3f34ad.png) show the blue seam giving way to green.
Count matches to capture across 560 pixels and newly wrong pixels where stock matched.
The capture has neither blue index in these crops.
Each grouped column agrees pixel for pixel in the crop.

| Tick | Runs | 231 | 205 | Matches | Newly wrong |
| --- | --- | ---: | ---: | ---: | ---: |
| 320 | s, sa, map, early | 4 | 0 | 551 | 0 |
| 320 | p, pa, tree, late | 4 | 0 | 544 | 7 |
| 331 | s, sa, map, early | 24 | 2 | 527 | 0 |
| 331 | p, pa, tree, late | 2 | 0 | 515 | 12 |
| 342 | s, sa, map | 6 | 18 | 500 | 0 |
| 342 | p, pa, tree, late | 0 | 0 | 489 | 12 |
| 342 | early | 6 | 18 | 493 | 7 |

At 331 the player replaces 1, 11 and 10 bright pixels from records 83, 84 and 85 respectively, two blue-grey pixels from 70 and 12 grey pixels from 8 with record 4's green.
The capture has 163 at those 36 coordinates and at (143, 25) and (153, 28), where records 84 and 85 still draw 231.
At 342 the reverse move restores the blue counts but differs from stock at eight crop pixels.

**Verdict** — Control for attribution under the [owner decision](https://github.com/neilsh/stunt-reel/issues/3851#issuecomment-8273829150).
The order change loses capture matches at 331 and supplies no rule for restoring the captured grey.
No correction was tested for adoption.

**Lives in** — [Parity attribution](../../../research/parity/surveys/attribution.md#ctrys-far-road).
