# Render quick stills of a film

A full render of a film takes minutes on lavapipe in a cloud session (about 10 for a stand-in film in the 2026-12-06 retro, 112 s for one CTRY run below), so iterate on a visual change with stills at a few ticks and keep the full render for the pull request's final pictures.
`mise run frame` renders the listed ticks in one `stuntreel --at-ticks` process per look ([`parity_frame.py`](../../python/scripts/parity_frame.py)).

```bash
mise run frame -- --film ctry --ticks 298,694,1091 --look both --software-only
mise run frame -- --film ctry --ticks 298,694 --look modern -- --clouds --no-detail
mise run frame -- --flm "<film>.FLM" --open-models --ticks 300,700,1100 --look both -- --clouds
```

| Flag | What it does |
|---|---|
| `--look mode13h` (default) | the parity strip beside the capture: [Render a film in the native engine](render-a-film.md#render-chosen-ticks-beside-their-capture) |
| `--look modern` | the modern look only; `<film>_<tick>_looks.png` is the capture, then ours |
| `--look both` | both: the parity strip, and a looks sheet of the capture, ours in Mode 13h and ours in the modern look |
| `--flm PATH` | any film in place of a reference `--film`, such as one on the stand-in island with `--open-models`; its `<film>_<tick>.png` has no capture panel |
| `-- <flags>` | the [modern look's flags](render-the-modern-look.md), passed to the modern render only |

Everything goes to `build/scratch/frame/<film>/`: the Mode 13h render store in `store/`, the modern stills as `modern/tick_NNNNN.png`, and the sheets beside them; each run replaces the last.
A reference film's sheets are drawn for the ticks its capture holds, and the nearest captured ticks are printed for the others.

The modern stills come from `stuntreel --look modern --at-ticks T,T --out-dir DIR`, which writes `DIR/tick_NNNNN.png` and no render store, since the store holds the Mode 13h look that is scored; `--look diagnostic` writes the same way.
Such a run refuses `--workers`, which splits the store, and `--bank-span-ticks` and `--rotor-arm-ticks`, which draw a tick as a capture's page is labelled so the store pairs with it for scoring ([`config/mod.rs`](../../crates/stunt-cli/src/config/mod.rs)).

A still shows what the same tick of a full render shows: the modern look reads nothing from an earlier frame, so clouds drift, smoke streams and explosions age as pure functions of the film tick ([I4]) (`scene/smoke.rs` and `scene/blast/mod.rs` in `stunt-core`, the cloud noise in `mode13h.wgsl`).

## How long it takes

In a cloud session on lavapipe (2026-12-08), CTRY on the stand-in island (`--flm … --open-models`, `-- --clouds`) took 6 s for three ticks in both looks, against 112 s for the whole film to video in the modern look with `--clouds`; three captured CTRY ticks in both looks with `--no-build` took 1.5 s.
Each is one run, a smoke check rather than a measurement.
