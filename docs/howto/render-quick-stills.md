# Render quick stills of a film

A full render of a film takes minutes on lavapipe in a cloud session (about 10 for a stand-in film in the 2026-12-06 retro, 112 s for one CTRY run below), so iterate on a visual change with stills at a few ticks and keep the full render for the pull request's final pictures.
`mise run frame` renders the listed ticks in one `stuntreel --at-ticks` process per look ([`parity_frame.py`](../../python/scripts/parity_frame.py)).

```bash
mise run frame -- --film ctry --ticks 298,694,1091 --look both --software-only
mise run frame -- --film ctry --ticks 298,694 --look modern -- --clouds --no-detail
mise run frame -- --film "<film>.FLM" --open-models --ticks 300,700,1100 --look both -- --clouds
```

| Flag | What it does |
|---|---|
| `--look mode13h` (default) | the parity strip beside the capture: [Render a film in the native engine](render-a-film.md#render-chosen-ticks-beside-their-capture) |
| `--look modern` | the modern look only; `<film>_<tick>_looks.png` is the capture, then ours |
| `--look both` | both: the parity strip, and a looks sheet of the capture, ours in Mode 13h and ours in the modern look |
| `--film PATH` | any film in place of a reference film's name, such as one on the stand-in island with `--open-models`; its `<film>_<tick>.png` has no capture panel |
| `-- <flags>` | the [modern look's flags](render-the-modern-look.md), passed to the modern render only |

Everything goes to `build/scratch/frame/<film>/`: the Mode 13h render store in `store/`, the modern stills as `modern/tick_NNNNN.png`, and the sheets beside them; each run replaces the last.
A reference film's sheets are drawn for the ticks its capture holds, and the nearest captured ticks are printed for the others.

The modern stills come from `stuntreel --look modern --at-ticks T,T --out-dir DIR`, which writes `DIR/tick_NNNNN.png` and no render store, since the store holds the Mode 13h look that is scored; `--look diagnostic` writes the same way.
Such a run refuses `--workers`, which splits the store, and `--bank-span-ticks` and `--rotor-arm-ticks`, which draw a tick as a capture's page is labelled so the store pairs with it for scoring ([`config/mod.rs`](../../crates/stunt-cli/src/config/mod.rs)).

A still shows what the same tick of a full render shows: the modern look reads nothing from an earlier frame, so clouds drift, smoke streams and explosions age as pure functions of the film tick ([I4]) (`scene/smoke.rs` and `scene/blast/mod.rs` in `stunt-core`, the cloud noise in `mode13h.wgsl`).

## Open-model comparison for a PR

`mise run open-compare -- --group <group>[,<group>]` (or `--ids 0x..,0x..`) draws, for up to `--per-group` (6) shapes of each of those `data/open/props/` group files, the film frame the shape catalog shows it best at: our render with the game's shapes on the left and the same tick with `--force-open-models` on the right, the shape boxed in magenta on both ([`open_compare.py`](../../python/scripts/open_compare.py)).
Both panels use `--look modern --scenery-detail 1 --no-grade --no-vignette`, so the look settings match and the models are what changes.
The frame is each film's `peak_tick` in the catalog: the rendered page with most of the shape's pixels among those where its box is clear of the viewport's edges, else among all, whose label then says `(cut off)`; across films, a whole view wins, then the bigger one.
It needs a schema-2 catalog from `mise run shape-catalog` ([Catalog the stock shapes](catalog-the-stock-shapes.md)), `--films all` for community films to feed the picks, and the kit from `mise run public-assets -- fetch`.
A film with no `.ALL` beside it plays the game side on `<corpus>/stuntisl`'s stock shapes, so a VAULT film plays the game's own shapes on the game side.

Each group gets `build/scratch/open-compare/<group>.png`, up to `--per-group` (6) shapes, most screen coverage first, and `<group>-views.png`, the group's `mise run prop-sheet` views; the paths print one per line, ready to attach in the PR's project thread.
Shapes no catalogued film shows are listed on stderr, and a film whose render fails drops its rows, with a stderr line per failed side.
These labelled sheets are for people: the PR's grade comes from blind sheets a fresh grader reads ([Blind-grade an open-model PR](blind-grade-open-models.md)).
In a cloud session on lavapipe (2026-12-10), `actors-pylon`, `vehicles-road` and `buildings` (18 frames from 7 VAULT films, plus 233 prop-sheet cells) took 89 s with a warm release build, and the ten-film VAULT catalog at `--frame-step 4` took 61 s; one run each.

## Fixed open-model stills for a PR

`mise run open-model-stills` renders five fixed ticks (LOCATION 2000, CTRY 1000, INTRO 1009, INTRUD2 9700, TRAINTNL 584), each as one sheet with the film played on its own `.ALL` beside the same tick with `--force-open-models`.
An open-model PR attaches these sheets in its project thread; merging does not wait on anyone looking at them.
It needs `mise run public-assets -- fetch` for the kit, and `mise run cloud-assets -- fetch corpus-community-films-all` for INTRUD2.
Sheets go to `build/scratch/open-model-stills/<film>_<tick>.png`, or to `--out DIR`; `--films ctry,location` picks films, and arguments after `--` reach `stuntreel` (for example `-- --look modern`).
The `game` panel is our render of the film's archive, not a DOSBox capture, because INTRUD2 has no capture.

## How long it takes

In a cloud session on lavapipe (2026-12-08), CTRY on the stand-in island (`--film … --open-models`, `-- --clouds`) took 6 s for three ticks in both looks, against 112 s for the whole film to video in the modern look with `--clouds`; three captured CTRY ticks in both looks with `--no-build` took 1.5 s.
Each is one run, a smoke check rather than a measurement.
All five open-model stills with a fresh release build took 19 s in a cloud session on lavapipe (2026-12-08), and 18 s with `--no-build`.
