# Error readout

Part of the [`improving-render-parity`](SKILL.md) skill.

Run it on every film after a batch of render PRs, not after each one: a run costs about 14 Haiku passes and the tie-breaks.
It says which kinds of error the render makes and on how many frames.
Each sheet holds the capture and render, then an overlay (grey where they agree, magenta where the capture is brighter, green where the render is) and an index-mismatch map (each pixel whose palette index differs, coloured by the render layer drawn there), then a close-up of the largest actor (capture, render and index map, enlarged up to 8x) over the map's key; the button bar, HUD timer and cursor are masked grey (`bench/panels.py`, `bench/mismatch.py`).
The index map paints a real mismatch bright, and a near miss (both colours found within 2 px in the other picture) or a shade-only pixel (within 15 degrees of hue, or two greys, and within 48 luma) faint; the key and `run.json`'s `mismatch_classes` count each class per layer, and the brief tells graders faint pixels alone are no error, except a whole ground field a shade off (`ground-shade-wrong`) and the flown aircraft's faces in another shade or dither (`aircraft-shading`); the 2 px reach, 15 degrees and 48 luma are conventions (#1458).
A misregistration shows as paired magenta and green fringes in the overlay: a whole background shift is `background-misregistration`, and an actor or prop drawn away from where the capture shows it while the ground lines up is `object-misaligned`, which names no cause (placement or frame timing, #1110).
The categories are `research/parity/error-categories.toml`.
Each one's `look` names the panel a grader reads first for it, and the brief lists the categories under those panels (close-up, overlay, index map, then capture and render), so changing a `look` changes the categories digest and starts a new readout series (#1462).

```
- [ ] 1. Render the film on lavapipe (`mise run parity -- --films <film> --software-only`, or `mise run batch-parity -- --only <film>` for a batch film run from WSL, since batch-parity has no software-only flag; [`render-on-lavapipe.md`](../../../docs/howto/render-on-lavapipe.md)); a GPU render is not the baseline's class, and `errors-make` and `errors-score` read this render, failing with "has no render.json" when it is missing
- [ ] 2. mise run parity-bench -- errors-make --film <film>   (12 sheets, brief.md and brief-2.md)
- [ ] 3. Dispatch two `light`-model subagents at once (`Haiku` on Claude Code, `Gemini 4 Hydrogen` on Antigravity), one per brief; each one's whole prompt: "Read build/parity/bench/<film>/errors/<brief>: it is your whole instruction"
- [ ] 4. mise run parity-bench -- errors-disputes --film <film>
- [ ] 5. If it names disputed or routed sheets, dispatch one tie-break subagent (`Sonnet` on Claude Code, `inherit` on Antigravity) the same way on brief-tiebreak.md; it stays `Sonnet` until the baseline is refreshed, since every committed baseline was graded with it (`graders` in `research/parity/readouts/baseline.toml`)
- [ ] 6. mise run parity-bench -- errors-score --film <film> --against research/parity/readouts/<film>.json
- [ ] 7. When refreshing the baseline: copy each film's build/parity/bench/<film>/errors/readout.json over research/parity/readouts/<film>.json and update baseline.toml (commit, adapter, render_digest, disputed), in its own PR
```

The previous readout is the committed baseline, `research/parity/readouts/<film>.json`, with the commit and adapter it came from in [`baseline.toml`](../../../research/parity/readouts/baseline.toml).
`errors-score` refuses it when the render picked other ticks or the categories changed; then refresh the baseline.
It also refuses a baseline whose `pairing` differs from the run's. A readout records `pairing: render_tick` when its captures carry the slot words, and each page's sheet shows the render at `render_tick`, the tick the scorer counts (#1172); the committed baselines are at `render_tick` since the 2026-11-27 refresh.
Refresh all seven films together, per batch of render PRs (for example with the class-agreement batch), as step 7 says.

`errors-score` lists the categories whose count of sheets graded 2 or more moved by `min_change` or more (4 in `error-categories.toml`) as `changes since …`, then the smaller moves on one `below min_change (4): …` line (`none` when no count moved).
`changes since …: none` alone does not say the grades are unchanged, and both lines reading `none` does not either: grades can differ at equal counts.

Haiku misreads a frame now and then, a different frame each pass, so two fast passes that agree are trusted and the tie-break pass grades the sheets where they disagree whether some category is clear (2 or more).
It also grades routed sheets: an undisputed real sheet whose index-mismatch fraction passes `ROUTE_MISMATCH` (0.06), with no category at 2 or more in either pass, or with an `other` note.
`readout.json`'s `disputed` stays comparable with the baseline, and `routed` is counted apart.

For batch films, print the `batch.md` readout table with `mise run parity-bench -- errors-table --films <slugs>` and paste it whole (it reads `build/parity/batch/<film>/report/report.json`, so for the reference films copy `build/parity/report/<film>_current/report.json` there first); write the prose under it from that table.

Skip `--against` for a film with no baseline file (a newly pinned reference) or for a calibrating run: a calibration grades only ticks the recapture holds, so `compare` refuses it.

Calibrate (`errors-make --calibrate --recapture DIR`, 48 sheets, then `errors-score`; the recapture is `capture-ref --film corpus/stuntisl/VAULT/CTRY.FLM --out <data root>/bench/vault-ctry/recapture`, and a cloud session needs `DOSBOX_AUTOMATION_EXE` to name a copy of dosbox-automation's install outside `/root`, whose `drives/y` mount the mount policy refuses) only when the categories, the sheet layout or the grading model change; it must print `calibration PASS`.
When `other` names the same new kind of error on two or more frames, add a `[[category]]` block, give it an example with `errors-example --film <film> --tick <tick> --category <id>`, and calibrate.
