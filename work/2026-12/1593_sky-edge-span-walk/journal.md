# Journal: CTRY 485's banked sky band edges

## 2026-12-02: the bands fill from span tables walked along the clipped edge

- **Question**: which band edges moved at `ctry` 485 under #1589's integer projection, which way, and why?
- **Probe**: on `e50cefb` (`main` after #1589), `mise run frame -- --film ctry --ticks 485 --software-only`, the view's matrix logged from `SkyCamera::layout`, and per column the first row of each band colour in the capture and in our render.
  The matrix from the view words and the camera's axes rounded to Q15 agree within 4 in every word, so the view matrix is not the cause.
  The view is banked: the screen rows' vertical words are `-4103` and `31669`, so `0x8C6D` halves them to `ux = -65`, `uy = 494`, and each band edge runs down to the right by about one row in 7.6 columns.
  Edges 1 to 6 are off the view; for edges 7 to 14 the capture's first band rows differ from ours: ours sits a row higher on columns of edges 7 and 8 and a row lower on columns of edges 9 to 14, on 14 to 159 of each edge's 75 to 220 scored columns.
  So the edges' projected points are right and the rows they fill between them are not.
- **The rule**: the band drawer does not use a polygon filler.
  `0x8E6C..0x9090` writes the span table at `[work:0x1952]` itself, one of four branches by the signs of `work:0x80C2` and `0x80C8`, from the two clipped segments: the previous edge's (`work:0x7450..0x7458`) and the current one's (`0x745C..0x7464`), as `0xBBF3` returns them (`mise run re-tool -- disasm 0x8E6C 0x9090`, `0xBBF3 0xBCDD`).
  `0xBBF3` clips a segment to the left and right columns, then to the top and bottom rows of `work:0x41C0..0x41C6`, moving each cut point's other coordinate by a quotient `idiv` truncates.
  Along each segment, from its upper end, a row's span end is that end's column plus or minus `k` times the step `work:0x41E2:0x41E0`, a 16.16 value accumulated with `add`/`adc` or `sub`/`sbb` and its integer word stored, so `floor(column ± k · step)` on row `k`; on rows outside the segment the span runs to the view's edge.
  The step is `|uy| / |ux|` in 16.16 (`0x8C88..0x8CA4`, two `div`s), not the clipped segment's own slope, and is left as it was when `ux` is 0.
  Each branch's fill spans a run of rows given in its table's header: with `work:0x80C8` non-negative, from the previous segment's upper-end row to one above the current segment's lower-end row (`0x8EAB..0x8EB3` for `work:0x80C2` non-negative, `0x8FA0..0x8FA8` for it negative); with `0x80C8` negative, from the current segment's upper-end row to one above the previous segment's lower-end row (`0x8F22..0x8F2A`, `0x9017..0x901F`).
  The band below an edge is drawn after the band above it, so a row's span end goes to the band below.
  Within a row the edge splits the columns at that span end; rows above the segment's upper end belong to the band above and rows from its lower end on to the band below (with `work:0x80C8` negative, the view upside down, the bands climb the screen and the band past the edge lies above it).
  Our layout instead tested each pixel against the straight line through the edge's projected point, `ux · x + uy · y`: the same line, but not the rows that floor the walk from the clipped end.
- **Check**: a model of these routines fed the logged matrix reproduces the capture's first band row on every scored column of edges 7 to 14 at `ctry` 485 (75 of 75, 149 of 149, 182 of 182, 197 of 197, 211 of 211, 220 of 220, 175 of 175, 132 of 132).
- **Method**: `SkyLayout` gains each drawn edge's clipped span and the walk's step; `sky_index` in `mode13h.wgsl` tests each pixel against the span table's split.
  `DBG_SKY_SPAN=0` keeps the line test, `1` follows the spans.
  Rendered with `1`, our first band rows match the capture's on every column the model matches but one column of edge 13, where the scene differs.
  Track: evidence (`0x8E6C`'s span tables, `0xBBF3`'s clip, `0x8C88`'s step).
  One sweep, quoted before it runs:

  ```bash
  mise run sweep -- --var DBG_SKY_SPAN=0,1 --track evidence --target ctry:485-485 \
      --record work/2026-12/1593_sky-edge-span-walk --topic sky-edge-span-walk \
      --images work/2026-12/1593_sky-edge-span-walk/images --jobs 4
  ```
- **Result**: the sweep adopts by the evidence track's film-mean branch ([`sweeps/sky-edge-span-walk.toml`](sweeps/sky-edge-span-walk.toml), [`raw/sweep-sky-edge-span-walk.txt`](raw/sweep-sky-edge-span-walk.txt)): CTRY 0.96760 to 0.97128, INTRO 0.95437 to 0.95562, BALLOON 0.94081 to 0.94109, TRAINTNL 0.95943 to 0.95997 and LOCATION 0.94603 to 0.94708 rise; LAND and BOMB do not move.
  CTRY 485 rises by +0.0118 in SSIM and +0.0122 in index agreement, its uncovered pixels 741 to 17 ([picture](images/ctry-485-sky-edge-span-walk.png)).
  No frame falls by more than 0.005, and no scored frame of any film falls by more than 0.0005; frames outside the target that rise by more than 0.005: CTRY 28, INTRO 20, BALLOON 1, TRAINTNL 1, LOCATION 56.
  `mise run judge -- --recheck` reproduces the winner line.
- **Verdict**: adopted by the evidence track's film-mean branch.
  The rule replaces the line test with no switch: `SkyLayout` holds each drawn edge's clipped span and the walk, the uniform carries them, and `beyond_sky_edge` in `mode13h.wgsl` splits the rows; `a_banked_view_splits_the_rows_where_the_walk_reaches` pins edge 12's span and eight of the capture's first rows at 485.
  `mise run parity` on the committed tree (`e4e168b`, lavapipe) reproduces the switched row on every film, and `expected/lavapipe.toml` is repinned on it; after a doc-comment fix in `f32e125` it is rerun, unchanged on every film, and repinned again.
  The switch is kept as [`switches/DBG_SKY_SPAN.diff`](switches/DBG_SKY_SPAN.diff), against `e50cefb`.
- **Pictures for the films the sweep did not picture**: each film's frame that rose most, capture, `DBG_SKY_SPAN=0`, `1`: [CTRY 56](images/ctry-56-sky-edge-span-walk.png) (+0.0160), [INTRO 2872](images/intro-2872-sky-edge-span-walk.png) (+0.0302), [BALLOON 529](images/balloon-529-sky-edge-span-walk.png) (+0.0088), [TRAINTNL 1211](images/traintnl-1211-sky-edge-span-walk.png) (+0.0062) and [LOCATION 7745](images/location-7745-sky-edge-span-walk.png) (+0.0292, uncovered pixels 1,256 to 69).
- **Lives in**: [`palette-and-shading.md`, Sky Bands](../../../research/formats/concepts/palette-and-shading.md#sky-bands); `0xBBF3`, `0x8C45` and `work:0x41E0` in the memory map.
