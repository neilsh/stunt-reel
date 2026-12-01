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
`shapes.json` holds the same rows with every film's figures: whether the film places the shape, as an actor or as scenery, the ticks it is visible, its screen bounding box, its peak and total pixels, and its shadow pixels.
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
