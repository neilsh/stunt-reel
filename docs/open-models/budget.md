# Budget

The load and size budget an open-model pull request reports against main's: what is measured, what gates, and how a deliberate growth is waived.
Part of the [open-models brief](README.md).

## Per model

A row's model may spend `stunt_gen::budget` triangles ([`recipe.rs`](../../crates/stunt-gen/src/recipe.rs)), from the `tris` column of [`shapes.csv`](../../data/open/shapes.csv) and the shape's placement count: ten times the game shape's triangles, clamped to 200-2,000, cut to `max(60, 100000 / count)` for a shape the island places often, and never below the game's own count.
The placement count is `near` in `shapes.csv` plus, for a far version, its `placed` in [`far-shapes.csv`](../../data/open/far-shapes.csv).
A recipe builds within it, and the `stunt-gen` pack's gates ([`stunt_gen_gates.rs`](../../crates/stunt-scene/src/packs/stunt_gen_gates.rs)) hold each row's model to it.

## Per pull request

`mise run open-model-budget` prints the island's figures for the checkout:

| Figure | What it counts | Gates |
|---|---|---|
| open-assets base zip bytes | The base zip the web player always downloads (`mise run open-assets`): the default and `generated`-alone fits' files, every non-film pack table and any file two order zips would share, deflated at level 9 with fixed timestamps; the `people` zip (fetched only for a film that needs it, #2491) and the per-pack order zips (fetched only for a non-default Shape packs order, #2403) are reported by `mise run open-assets`, not gated | yes |
| placed island triangles | The sum over props of the mesh's triangles times its shape's `near` placements in `shapes.csv`; a prop without a mesh counts 0 | yes |
| placed far-version triangles | The same sum over far versions, by `placed` in `far-shapes.csv` | no |
| native fit ms | The best of three `load_open_models` calls, release build | no |
| native peak memory bytes | The process's peak resident memory (`VmHWM`, Linux only) | no |
| wasm fit ms, wasm heap bytes | With `--wasm`: the player's own `fit_open_models` under `bun` on the base and `people` zips (the default order's whole fit), best of three, and the heap after it | no |

The two gated figures are deterministic: the same tree and toolchain give the same bytes and count on any machine (another `zlib` build could deflate to other bytes).
Timings and memory vary by runner, so they only report.
_Source: [#2510 decisions](https://github.com/neilsh/stunt-reel/issues/2510#issuecomment-7646446079)._

What the fit costs today, natively and as wasm, is in [Open-model load time § 1](../../research/render-perf/open-model-load.md#1-what-the-load-costs).

## The check

The `Open-model budget` workflow ([`open-model-budget.yml`](../../.github/workflows/open-model-budget.yml)) runs on a pull request that touches the open-model data, packs, the crates that fit them or `Cargo.lock`.
A pull request measures its own figures, and the base revision's copy of the budget script compares them with the committed [`data/open/rules/baseline.json`](../../data/open/rules/baseline.json) under the base rules and waiver handling (#2656), so a pull request editing the script or the rules cannot change its own verdict.
Growth past the threshold in that compare fails the check unless waived, and its message says the head figures were measured by the pull request's own code; a missing or invalid trusted baseline fails distinctly (exit 2), naming the baseline.
A pull request could fake its own figures, but one that could do so could also edit the workflow; that risk is accepted (#2656).
A manual run still compares locally: `mise run open-model-budget -- --baseline <main's figures> --gate` fails when a figure [`data/open/rules/budget.toml`](../../data/open/rules/budget.toml) switches on grows past its `threshold_percent` (10) over main's, and writes the table to the job summary.
With no main figures to compare with, a manual run prints the figures and passes.
Push and weekly runs measure main and keep the figures as a workflow artifact for the owner-approved bootstrap of the committed baseline; a run never commits.

A deliberate growth names its figure on a line of the pull request body, outside fenced code, with the reason after it:

```
Waived: budget triangles (the new trees are the point of this PR)
```

`zip` and `triangles` are the names; `Waived: budget zip, triangles (reason)` waives both.
Editing the body reruns the check ([`pr_body.budget_waivers`](../../python/stunt_reel/pr_body.py)).

The check starts optional; after about a week of figures, Neil decides whether it becomes a required check.

## In the browser

After each deploy of the site from main, the Pages workflow's `load-figures` job ([`pages.yml`](../../.github/workflows/pages.yml)) opens the deployed player in headless Chromium on lavapipe ([`browser-load.cjs`](../../tools/open-model-budget/browser-load.cjs)), once for the kit's default film and once each for the library's FARMWAR, ACCIDENT and BACKSTAB.
For each it keeps the open-model fit in the worker, the time until the worker hands the models to the page, the worker's heap, the film's load time and the page's heap.
[`open_model_load.py`](../../python/scripts/open_model_load.py) adds them to a history kept in the Actions cache and uploaded with the run, writes a table to the job summary, and warns on a figure that grew past the same `threshold_percent` over the median of the last 5 runs.
It never fails: browser timings vary by runner.

## Before you push

Run `mise run open-model-budget -- --save build/open-model-budget/main.json` on main, then `mise run open-model-budget -- --baseline build/open-model-budget/main.json --gate` on the branch.
A pull request whose models change the load also runs `mise run wasm-player` and `mise run open-model-budget -- --wasm`, and puts that table in its body ([evidence](../../.agents/skills/improving-render-parity/pr-evidence.md)).
