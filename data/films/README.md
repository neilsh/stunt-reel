# Films

The web player's film list and hosting manifest (#2413, step 1 of the film picker plan).
_Source: [`plan-film-picker.md`](../../work/2026-12/2129_web-player/plan-film-picker.md)._

- `catalogue.csv`: one row per distinct `.FLM` under the corpus's `siarchive/Films/`, keyed by the sha256 of its bytes, written by `mise run film-catalogue` (`stuntreel film-catalogue`).
- `sources.toml`: the films sorted by hand as `disney`, `kit` or `unknown`, with the evidence; every other film is `community`.
- `held.toml`: films kept off the project site whatever the catalogue says, each with why ([Take down a hosted film](../../docs/howto/take-down-a-hosted-film.md)).
- `loads.csv`: whether each stock-only community film loads and draws on open models, written by `mise run open-model:film-sweep`, with the commit it ran on.
- `start-here.csv`: the web player library's "Start here" films (#2415), in the order shown, by hand.
  Each is hosted, has a title and no stock shape the open-model audit graded `wrong-kind`, and its still on step 1's contact sheets (#2413) draws as the film means; `name` and `title` are for the reader.
  The site build fails on an id here that is neither hosted nor held.

The site build turns these files into the library's catalogue, `films/catalogue-<hash>.json` (`site/src/player/library/source.ts`): the kit films, the hosted ones `held.toml` does not hold, and the custom-shape and load-failing community films, listed but not playable.

Rerun `mise run film-catalogue` after the corpus, `sources.toml`, `loads.csv`, `titles.csv`, `creators.csv`, `data/open/shapes.csv`, the open-model audit's verdicts, the kit's `PLAYONE.EXE` or the scenery walk change.
The command needs the playone-dist kit in the data root for the `props` count (`mise run public-assets -- fetch`), or `--player <PLAYONE.EXE>`.

Then run `mise run shape:tables -- created`, which rewrites `data/open/shapes.csv`'s `films_create` column, the count the web player's `?debug` inspector shows (#2280); a test fails while the column and `catalogue.csv` disagree.
The count is taken over every catalogue row, hosted or not (407 today); a film whose shapes could not be read (one today) adds nothing.
`shapes` lists only ids that `shapes.csv` held when the catalogue was written, so a newly added id's count reads 0, and is stale, until `film-catalogue` has run again.

## Catalogue columns

| Column | Meaning |
| --- | --- |
| `id` | The first 16 hex digits of `sha256`; the film's object name and link id |
| `sha256`, `flm_bytes`, `gz_bytes` | The `.FLM`'s hash and size, and its size gzipped at the best level |
| `collection` | The top folders it sits in (`FLMOnly`, `FLMUsnd`, `MultiFLM`, `NewPLAY`, `OldPLAY`), `;`-separated |
| `source` | `community`, or its `sources.toml` row's source |
| `hosting` | `hosted`, or `held:<why>`: the source, `unreadable`, `no-actors`, `custom-shapes`, `load-fails` or `unswept` |
| `names` | Every path it has under `siarchive/Films/`, `;`-separated |
| `alls` | Each same-stem `.ALL` beside a name, as `path:<first 16 hex of its sha256>:<bytes>` |
| `ticks`, `cuts`, `explosions`, `titles` | Its 50 Hz length and seek-bar event counts (`stunt_player::events`), explosions being stock shapes `0x0105` to `0x010C` (`EXPLOSION_SHAPES`) |
| `props` | How many props the scenery walk places along the film's camera path through the demo kit island's tree (`PLAYONE.EXE`'s) at scenery detail 1, the classic look's, with every shape the tree names counted (`stunt_core::scene::film_prop_count`); taken before the sub-pixel cull, so at least the static props a load at that detail places; blank when the film does not read or has no slices |
| `shapes` | The stock shape ids its `create` ops bind (those in `data/open/shapes.csv`), space-separated |
| `custom` | How many other (custom) shape ids it binds |
| `wrong_kind` | Its stock ids the open-model audit (#2272) graded `wrong-kind`, as graded on 2026-12-10 |
| `title`, `author`, `year` | Its hand-checked title (`titles.csv`), else its first drawn `0x99` credit, else the readme's title; its creator's initials and year (`creators.csv`) |

A film is hosted only when it is a community film that reads, has actors, binds only stock shapes and loaded in the sweep.
The audit's verdicts are read from its record.
_Source: [#2272's `findings.csv`](../../work/2026-12/2272_open-model-audit/findings.csv)._

- `titles.csv`: hand-checked titles by id. A title wins over the credit; a blank one drops the credit and keeps the readme's title.
- `creators.csv`: creator initials, year and readme title by id, from the curator's readme check (2026-12-11). Initials only, never a full name or an address.

The Pages deploy serves each hosted film not on the held list as `films/v1/<id>.flm.gz` ([ADR 0070](../../docs/adr/0070-the-web-player-hosts-community-film-scripts.md), `mise run film-hosting`); a test fails if a hosted film's hash is a `sources.toml` row.

## Sources

Retail films are matched by hash against the retail game's `VAULT/` films, so a copy under another name (`DINTRO`, `SINTRO`, `DPLANES`, `SPLANES`, `HIGHWAYD`, `HIGHWAYS`) is caught; `kit` marks the two that the demo kit also ships.
The rest were sorted by reading every film's credits text for "Disney": the 1992 promo reels (`SIDEM*`, `SIDM3*`) and the tutorials whose credits read "(C) Disney" are `disney`; a film that only mentions Disney in its story or thanks stays `community`.
