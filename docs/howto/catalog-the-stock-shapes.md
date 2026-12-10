# Catalog the stock shapes

List every stock shape of the full game with its name, its polygon kinds, its colour families and what each retail vault film shows of it, ranked by screen coverage.
The catalog holds the game's own shape names, so it is written to the data root and never committed ([`NOTICE.md`](../../NOTICE.md)); [`stock-shapes.md`](../../research/formats/stock-shapes.md) keeps the top of the ranking and the method.
The renderer reads none of it.

## Generate it

The full game (`corpus/stuntisl`) and FreeFlight's island (`corpus/siarchive/Developer/FreeFlight/SIDATA`) must be in the data root; in a cloud session fetch them first:

```sh
mise run cloud-assets -- fetch corpus-stuntisl corpus-freeflight
mise run shape-catalog
```

It renders every tick of the ten `VAULT` films in-process at the reference page (320x200, 185 viewport rows), keeps no render store, and writes `<data root>/catalog/shapes/shapes.json` and `shapes.md`.
`-- --frame-step N` renders every N-th tick and multiplies the tick and pixel-tick figures by N (peak pixels and bounds stay as rendered); `-- --top N` sets the ranking's length in `shapes.md` (40); `-- --out DIR` writes elsewhere.

## Read it

`shapes.md` lists the films, the ranking (each shape's body pixel-ticks, share and running share, the films and roles that show it, and its colour families), then one row per stock shape.
`shapes.json` holds the same rows with every film's figures: whether the film places the shape, as an actor or as scenery, the ticks it is visible, its screen bounding box, its peak and total pixels, the tick, pixels and box of the page to show it at (most pixels among the pages where its box is clear of the viewport's edges, else most pixels), and its shadow pixels.
Its films carry the path they were read from, so `mise run open-compare` can render a shape's peak frame; a catalog written before schema 2 lacks both and must be rewritten.
Both carry the catalog's caveats; the [note's method section](../../research/formats/stock-shapes.md#2-method) explains them.

To look one shape up:

```sh
jq '.shapes[] | select(.id == "0x7F37")' "<data root>/catalog/shapes/shapes.json"
```

## Run it on other films or another tree

The command underneath takes any game tree and films:

```sh
cargo run --release -p stunt-cli -- shape-catalog --game <tree> --sidata <SIDATA> --film <X.FLM> [--film ...] --out <dir>
```

## Rank the open-model gaps

`mise run open-gaps` joins the catalog with the open-model coverage (`data/open`) and the island and film census (`work/2026-12/1928_playone-island-models`), and keeps the shapes still drawn as a box or as a wireframe.
It ranks them by body pixel-ticks over the catalogued films, then by census films, then by near placements, and writes `<data root>/catalog/open-gaps/gaps.csv` and `gaps.md` (ids and figures only).
The GAME file's actor cels and the Smoke sprite are on the sprite path, so they are left out.

To catalogue more films than the ten `VAULT` ones, add `--films`: `kit` takes `<data root>/playone-dist/VAULT/*.FLM`, `community` takes every other distinct film under the corpus, and `all` takes both.
Each extra film runs in its own process under `<out>/films/<slug>/` and is skipped once its `shapes.json` exists, so a film that panics only costs itself.
A film whose bytes match a `VAULT` film is not run twice.

```sh
mise run shape-catalog -- --frame-step 5 --films community
mise run open-gaps -- --top 20
```

`--films all` also reruns the `VAULT` films; use `community` or `kit` to add films alone.
