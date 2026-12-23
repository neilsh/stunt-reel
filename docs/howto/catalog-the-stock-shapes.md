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
Each extra film runs in its own process under `<out>/films/<slug>/`, so a film that panics only costs itself; `--jobs N` runs N at once.
A rerun skips a film whose `shapes.json` came from the same film, `.RES` files, catalog schema and frame step, and runs it again otherwise.
`kit` and `community` exit 2 when their films are absent.
A film whose bytes match a `VAULT` film is not run twice.

```sh
mise run shape-catalog -- --frame-step 5 --films community
mise run open-gaps -- --top 20
```

`--films all` also reruns the `VAULT` films; use `community` or `kit` to add films alone.

## Pinned catalog

One catalog of every film is meant for the private cloud archive `catalog-shapes`, so a session need not rebuild it.
Until its first pack is committed, the fetch refuses it as having no pin.
Fetch it by name, into `<data root>/catalog/shapes/`:

```sh
mise run cloud-assets -- fetch catalog-shapes
```

Its films' `path` fields name the builder's files, so `mise run open-compare` and the shape atlas find a film only where the data root sits at the same path.

To build it, on a data root that holds the fetched corpora and the kit:

```sh
mise run cloud-assets -- fetch corpus-stuntisl corpus-freeflight corpus-community-films
mise run public-assets -- fetch
mise run shape-catalog -- --films all --frame-step 5 --jobs 3
```

An `--films all` run without `--limit` writes `<data root>/catalog/shapes/provenance.toml`:

| Field | Meaning |
|---|---|
| `archive`, `schema`, `frame_step` | the archive's name, the catalog schema and the frame step |
| `film_set_sha256` | one digest over every expected film's role, name and content hash |
| `vault_films`, `expected_films`, `catalogued_films` | the `VAULT` films run, the films the run meant to catalog, and the catalogs present afterwards |
| `failed_films` | the slugs of the extra films that failed |
| `built_from_commit` | HEAD at the last run, for information only; a skipped film's own `shapes.json` `commit` names its build |

A failed film makes the run exit 1.
A film folder left over from an older film set makes `catalogued_films` differ from `expected_films`; delete it and rerun.
`mise run cloud-assets -- pack catalog-shapes` refuses unless no film failed and the two counts agree.
Commit a copy of the record as `manifests/catalog-shapes.toml` with the new pin, then upload it ([Publish cloud archives](publish-cloud-archives.md)).
To check an uploaded pin, fetch and verify it on an empty scratch root `S`:

```sh
mise run cloud-assets -- --data-root S fetch catalog-shapes
mise run cloud-assets -- --data-root S verify --cache catalog-shapes
mise run open-gaps -- --data-root S --catalog S/catalog/shapes --out S/open-gaps
```

`open-gaps` reports `over M catalogs`, and `M` is `1 + catalogued_films - vault_films`.
A rerun keeps a film whose schema, frame step, `.RES` files and film file are unchanged.
To refresh after a change to the renderer or the generator, delete `<data root>/catalog/shapes/films/` first.
The record covers neither the `.RES` and `SIDATA` inputs nor the generator, so equal records do not show an equal catalog.
