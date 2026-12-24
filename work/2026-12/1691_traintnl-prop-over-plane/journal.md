# Journal: a prop over the biplane at TRAINTNL 1189 (#1691)

Every run below is on `main` `c09379d` plus the uncommitted switches in [`switches/DBG_WALK_CLIP-DBG_NO_WORLD.diff`](switches/DBG_WALK_CLIP-DBG_NO_WORLD.diff), on lavapipe (`llvmpipe`), against the cloud `captures` archive's `vault-traintnl` capture, ordinal 108 (film tick 1189).
`DBG_WALK_CLIP` is the span clip of #1664: 1 discards a walked fragment past its span (`main`), 0 draws it with the fan's index, 2 draws it as index 250 (not #1664's switch of that name, whose 2 meant fill only).
`DBG_NO_WORLD=1` draws the world mesh's base and decal slices as empty.

## 2026-12-03: the prop shows where our plane draws nothing, not over a nearer fragment

- **Question**: does the tunnel prop (shape word 1523) paint over the biplane's underside at TRAINTNL 1189 because we depth-test 3D actors against world props where `PLAYONE` orders them by its scenery walk ([`scene-walk-actors.md`](../../../research/playone-exe/scene-walk-actors.md) § 2), the issue's plan's H1?
- **Method**: `mise run frame -- --film traintnl --ticks 1189 --crop 109,43,213,115 --scale 4 --software-only`, with `--var DBG_WALK_CLIP=1,0,2` and, uncropped, `--var DBG_NO_WORLD=0,1`.
  [`region.py`](region.py) lists the pixels of columns 156 to 180, rows 90 to 102 (both inclusive) that differ from the capture, split by the render store's shape plane; [`beat.py`](beat.py) counts the pixels where the `DBG_NO_WORLD=1` render has an actor layer (16 or more) and `main` a world prop's shape word; [`dump.py`](dump.py) prints each pixel of a box with its layer and shape word; [`clipcount.py`](clipcount.py) lists the pixels the `DBG_WALK_CLIP=2` render marks 250, with the capture's, the unclipped and the clipped index.
  `mise run scene-walk -- <data root>/builds/patch3/VAULT/TRAINTNL.FLM --tick 1189 --slot 0` replays the plane's entry through the image's tree.
  Output: [`raw/traintnl-1189.txt`](raw/traintnl-1189.txt).
- **Result**: shape word 1523 is shape `0x05F2`, the tunnel portal at `(1160, 0, 7273)`, and its differing pixels in the region are index 148; the red line the issue names is column 160, rows 93 to 100, index 19 on layer 16, the plane's own fill where the capture shows 64.
  11 prop pixels in the region differ from the capture, all on row 93: columns 168 to 173, where the capture shows 64, and columns 175 to 178 and 180, where it shows 16.
  The walk draws the portal at step 68195 and the plane, slot 0 (`0x7F04`, view depth 2.6 m), at step 68198, after it, so `PLAYONE` paints the plane over the portal (the portal's view depth is 27.3 m).
  No actor fragment on the frame loses the depth test to a world prop (`beat.py`: 0 pixels); with the world drawn empty, row 93's columns 168 to 173, 175 to 178 and 180 show the clear index 195 on layer 2.
  With `DBG_WALK_CLIP=0` the plane draws 64 on columns 168 to 173 and the five pixels at 175 to 180 remain the portal's; `DBG_WALK_CLIP=2` marks all six of 168 to 173 as clipped fragments and none of the other five.
  Over the whole frame the clip discards 93 topmost fragments; the capture matches the clipped page on 67 of them and the unclipped one on 7, the six among them.
  Column 160's red is in both clip renders on rows 94 to 100; on row 93 the unclipped render draws 64 there.
  [The picture](images/traintnl-1189-span-clip-gap.png) shows the capture, `main` and `DBG_WALK_CLIP=0`, crop 109,43 to 213,115, four times.
- **Verdict**: H1 rejected: the walk order and our depth test agree that the plane covers the portal, and the portal shows only where the plane draws no fragment.
  Six of the 11 pixels are fragments of the underside's walked faces that the span clip discards and the capture shows in that face's colour; the other five, and the red column, are not explained here and go to [#1702](https://github.com/neilsh/stunt-reel/issues/1702).
  No render change was swept.
  `[Bounded Observation]`: one frame, lavapipe at `c09379d`.
- **Lives in**: [`scene-walk-actors.md`](../../../research/playone-exe/scene-walk-actors.md) Ruled out, and [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1.
