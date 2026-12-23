# Browse shapes in the shape atlas

See one stock shape's game original, its open models, game-vs-ours film frames and the notes on its id on one page.
The atlas holds renders of game shapes and, from a local catalog, the game's shape names, so never commit or publish it ([`NOTICE.md`](../../NOTICE.md)).
By default it is written outside the repository; keep a folder you pass with `--out` outside it too.

## Generate it

It needs `SUPERSET.ALL` (`mise run film:archive -- superset`).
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
| `--ref REF ..`, `--pr N ..` | A lane per commit or pull request head ([below](#compare-with-another-version)) |
| `--no-build`, `--archive X.ALL`, `--sidata DIR` | As for `mise run prop-sheet` |
| `--data-root DIR` | The data root to read from (default: the configured one) |

## Compare with another version

> [!WARNING]
> `--ref` and `--pr` build the commit and run its binary with your own permissions, its build scripts included.
> Pass `--pr` only for a pull request you would check out and build yourself.

```sh
mise run shape-atlas -- --ids 0x3F4F --ref a63d85c~1
mise run shape-atlas -- --group planes --pr 2975
```

Each commit adds one lane after the current one: the shape as that commit's `data/open` and binary draw it, labelled from that commit's tables.
The commit needs #2860 (2026-12-19), which added the `back` and `iso` views the atlas draws.
Without `--packs` the label assumes this checkout's default pack order.
`--pr N` fetches `pull/N/head` from `origin`; `--ref` resolves in your checkout, so a shallow clone may need `git fetch --deepen` first.
`--packs` orders the commit's lane too.
The film frames and the pack lanes stay the current tree's.

A commit builds in `.agents/worktrees/shape-atlas-<sha12>` under the primary checkout, with its own `target/`, so its first build compiles from nothing; later runs reuse the folder.
The atlas never removes or resets one, and stops if the folder is not a clean worktree at that commit.
`mise run reap` does not remove them: when done, remove each with `git worktree remove .agents/worktrees/shape-atlas-<sha12>`.

A commit's lane is drawn again when the game shape's hash or `--packs` differ, or with `--redraw`.
With `--no-build`, the commit's binary must already be built.
A commit with no `data/open/features.toml` is refused, one that does not build stops the run, and one whose `shape-views` fails is a note on each page and exit 1.

## Read it

`index.html` has a row per shape generated into that folder, this run's and earlier ones, with a filter box.
Each shape has `<ID>.html` and the card `<ID>.png`, the same content as one picture, which lists the newest twelve issues and pull requests.

- **Lanes**: the game original, the current open model, one per `--ref` or `--pr` commit, and one per pack that covers the id, each in the top, side, front, back and iso views of `shape-views`.
- An id with no `props/` row has no pack lanes, and its current lane says `box` (the `shapes.csv` catch-all) or `no open model`.
- **Film frames**: the game beside the current open models at the catalogued page of up to `--films` films, those showing the shape whole first, then by pixels, boxed as the game shape's box.
- A film frame is kept only if it shows the shape, checked on a Mode 13h render of both sides: the palette is at least a quarter bright, the game side draws the shape, and ours shows at least a tenth as many pixels of it.
  A prop is found by its id; an actor, whose id a render does not record, by the catalogued box and pixel count.
  The next film is tried instead, up to three per frame wanted, and the page names each one passed over and why.
- **Notes**: the prop and pack rows, the stunt-gen recipe's and kind's doc comments, the census and audit figures, and the issues and pull requests whose title or body spells the id (`0x3A80`, `MODEL_3A80`, or `3A80` with a letter and a digit).
  A code offset with the same digits also matches.
- A missing catalog, census file, audit, local name or `gh` listing shows as a note; if `gh` fails, the last listing saved in the output folder is used.
  A catalog with a `provenance.toml` also gets a note naming the commit at its last recorded run.
- A film frame that fails to render is a note on its shape's page, and the run exits 1.

## Rerun it

A rerun compares `shape-views --hash-only` hashes of each lane with the last run's, and draws what differs; [a commit's lane](#compare-with-another-version) has its own rule.
A frame is drawn again when the game or current lane's hashes, or its catalogued film, tick, box or pixel count, differ.
A frame's check is redone under the same rule, and another shape's model changing what hides it needs `--redraw`.
The hashes cover each vertex's position, normal, palette index, flags except the pre-shaded one, and scenery class, the triangle indices and nodes, and the island palette the open models snap to.
Pass `--redraw` after any other change, such as renderer code, textures, the pre-shaded flag, the modern look's colors and smooth normals, sprites, or another shape in a film frame.
