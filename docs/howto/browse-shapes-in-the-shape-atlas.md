# Browse shapes in the shape atlas

See one stock shape's game original, its open models, game-vs-ours film frames and the notes on its id on one page.
The atlas holds renders of game shapes and, from a local catalog, the game's shape names, so never commit or publish it ([`NOTICE.md`](../../NOTICE.md)).
By default it is written outside the repository; keep a folder you pass with `--out` outside it too.

## Generate it

It needs `SUPERSET.ALL` (`mise run superset-all`).
Film frames also need the game files, the free kit (`mise run public-assets -- fetch`) and a shape catalog ([Catalog the stock shapes](catalog-the-stock-shapes.md)).
Community films in the catalog need their files too: in a cloud session, `mise run cloud-assets -- fetch corpus-community-films-all`.

```sh
mise run shape-atlas -- --ids 0x072B,0x063C
mise run shape-atlas -- --group vehicles-air,planes
mise run shape-atlas -- --all
```

`--ids` takes shape ids, `--group` the file stems under `data/open/props/`, and `--all` every id with a prop row plus every other shape in the archive.

| Flag | Effect |
|---|---|
| `--packs P,..` | The shape-pack order of the current lane, and the packs that get a lane (default: the shared order) |
| `--films N` | Film frames per shape (3); `0` skips them |
| `--catalog DIR` | The shape catalog (default `<data root>/catalog/shapes/`) |
| `--out DIR` | Where to write (default `<data root>/catalog/atlas/`; a cloud project thread passes `/mnt/project-files/atlas/`) |
| `--redraw` | Draw every picture again |
| `--no-build`, `--archive X.ALL`, `--sidata DIR` | As for `mise run prop-sheet` |
| `--data-root DIR` | The data root to read from (default: the configured one) |

## Read it

`index.html` has a row per shape generated into that folder, this run's and earlier ones, with a filter box.
Each shape has `<ID>.html` and the card `<ID>.png`, the same content as one picture, which lists the newest twelve issues and pull requests.

- **Lanes**: the game original, the current open model, and one per pack that covers the id, each in the top, side, front, back and iso views of `shape-views`.
- An id with no `props/` row has no pack lanes, and its current lane says `box` (the `shapes.csv` catch-all) or `no open model`.
- **Film frames**: the game beside the current open models at the catalogued page of up to `--films` films, those showing the shape whole first, then by pixels, boxed as the game shape's box.
- **Notes**: the prop and pack rows, the stunt-gen recipe's and kind's doc comments, the census and audit figures, and the issues and pull requests whose title or body spells the id (`0x3A80`, `MODEL_3A80`, or `3A80` with a letter and a digit).
  A code offset with the same digits also matches.
- A missing catalog, census file, audit, local name or `gh` listing shows as a note; if `gh` fails, the last listing saved in the output folder is used.
- A film frame that fails to render is a note on its shape's page, and the run exits 1.

## Rerun it

A rerun compares `shape-views --hash-only` hashes of each lane with the last run's, and draws what differs.
A frame is drawn again when the game or current lane's hashes, or its catalogued film, tick, box or pixel count, differ.
The hashes cover each vertex's position, normal, palette index, flags except the pre-shaded one, and scenery class, the triangle indices and nodes, and the island palette the open models snap to.
Pass `--redraw` after any other change, such as renderer code, textures, the pre-shaded flag, the modern look's colors and smooth normals, sprites, or another shape in a film frame.
