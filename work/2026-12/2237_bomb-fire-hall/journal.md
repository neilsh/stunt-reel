# Journal: BOMB 400 fire hall (#2237)

## 2026-12-10: The house is 0x0672, the fire hall

The house drawn where the game shows the "church" at BOMB tick 400 is shape 0x0672, not 0x0670.
In the game 0x0672 is a fire hall: a white front with three maroon doors and a spire on a hose tower.
Our `data/open` drew it through the city-tiles `split = true` row of `prop_assets.toml`, which put a Kenney Suburban house over the whole lot.
That `split` row comes first in `prop_assets.toml`, and `pick_row` takes the first row naming an id, so an `id = 0x0672` row added below it changed nothing.
That is why the earlier remap of 0x0672 left the frame unchanged.

How it was found: a temporary edit to `fs_diagnostic` and `fs_diagnostic_plane` that writes the shape word as the pixel colour (low byte red, high byte green, layer blue), then reading the colours at the house's pixels.
The game render (`--game builds/patch3`) and the open-model render both gave the word 0x0673 there.
A world prop's word is its shape id plus one (`world_stream.rs`, `prop_shape`), so the shape is 0x0672.
`docs/howto/render-a-film.md` now says so.
The prop sheet of 0x0672 shows the fire hall, and a new generator on 0x0672 changes the frame.

The fix is a new `lot:fire_hall` generator laid out from the game's views.
The hall takes the lot's `-x` half, its white front with three doors stands on the `-x` edge facing the street, and the `+x` half is paved.
0x0672 leaves the split row and moves to `buildings-lots.toml`.

[`images/bomb-400-fire-hall.png`](images/bomb-400-fire-hall.png): BOMB tick 400, left to right: the game (`--game builds/patch3`, the .ALL path), open models at f0c45d3 (the Kenney house), and open models with this change.
All three are `--look modern --no-grade --no-vignette --scenery-detail 1` at 640x480, and the open-model panels use `--force-open-models`.
[`images/prop-sheet-0672-fire-hall.png`](images/prop-sheet-0672-fire-hall.png): `mise run prop-sheet -- --ids 0x0672 --views top,front,side`, ours beside the game's shape.
