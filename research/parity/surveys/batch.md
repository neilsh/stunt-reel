---
summary: "Corpus films through `batch-parity`: the community pixel baseline (94 scored films), and the October survey's score spread, stage costs and capture failures."
sidebar_label: "Batch survey: corpus films"
---
# Batch Parity Survey: Every Distinct Corpus Film

`[Bounded Observation]`, 2026-10-30.
The survey was stopped on purpose after **79 of 529** distinct films were scored (about 15%): enough to characterise the failure modes and the score spread, and the remaining films would cost tens of hours at 200 s per capture.
The numbers in sections 1 to 3 are the ledger at that point (`--summary` regenerates them); resuming is just `mise run batch-parity`.
The plan is [`work/2026-10/batch-parity/plan.md`](../../../work/2026-10/batch-parity/plan.md).

## Community baseline

`[Bounded Observation]`, 2026-12-23, one run on `c22d983` with canonical lavapipe in a cloud session ([#2625](https://github.com/neilsh/stunt-reel/issues/2625)).
Every score is in [`community/scores.toml`](../community/scores.toml), the baseline that `mise run community-parity -- --data-root <root> compare --baseline research/parity/community/scores.toml --candidate <candidate.toml>` reads.
`compare` flags `|delta SSIM| >= 0.002` for review; it is advisory, and no refresh cadence is set.
Sections 1 to 3 below are the October survey with its later notes, and the 236 scores of the first community capture run are history, not this baseline.

* **Coverage.** 242 pinned captures: 96 pixel films (own `.ALL` beside the `.FLM`) and 146 open-model films.
  Of the 96, 94 are scored and two are unscored (`collage4-exit`, `collage4-exit2`: all 51 frames of each have fade level 0.0, under the 0.25 minimum for scoring).
* **Spread** (94 films, mean over scored frames): SSIM median 0.9215, 10th percentile 0.8693, 90th percentile 0.9536, range 0.5746 to 0.9751; 66 films reach 0.90 and 5 are below 0.80.
  IoU median 0.9871, 10th percentile 0.9475, range 0.8290 to 1.0.
* **Lowest SSIM:** `ufoact2-devscn23` 0.575, `twars2-a` 0.663, `twars2-t` 0.764, `twars2-u` 0.773, `twars2-b` 0.788, `egalloc-egalloc1` 0.825.
  Their IoU is 0.99 or more.
  **Lowest IoU:** `britain-bob1` 0.829, `britain-bob2` 0.896.
* **Captions missing.** These renders were given no `PFONT.BIN`, so the captions a community film sets are not drawn, and their ink counts against it on scored frames ([#3349](https://github.com/neilsh/stunt-reel/issues/3349)).
  Renders since that fix name the corpus's font, so a rescore of such a film can differ from this baseline.
* **Capped captures.** 17 captures stop short of a longer film near tick 22,000, at the 2,000-frame cap: 16 at ticks 22,001 to 22,003 and `collage3-col3-1` at 21,947 of 33,000.
  Their scores cover only the start of the film.
* **Repaired films.** The six whose score stage failed at capture time now score.
  Three have a sibling `.ALL` and are in the baseline: `collage4-romrod`, `egalloc-egalloc2`, `twars2-i`.
  Three have none and are scored against the `.ALL` in their capture archive, outside the baseline: `flmonly-busman` 0.932 SSIM / 0.977 IoU, `flmonly-paraescp` 0.959 / 0.979, `flmonly-petro` 0.977 / 0.968.
* **The four small videos are complete.**
  `collage4-exit`, `collage4-exit2`, `flmonly-bigfoot` and `flmonly-bomberpl` each end `hold`, decode to the frame count in `meta.json` (816, 816, 898, 889) and end on the film's last tick (565, 565, 623, 616).
* **Open-model lane** (146 films, `open-model-score`, [columns](../measurement/open-models.md)): 8,370,138 of 8,593,378 contact ticks matched (97.4%), 1,343 `actor_in_rock` and 142 `missed_solid` placement-film cases (per-film counts summed), no pass threshold.
  Per film: _Source: [`open-model-lane.md`](../../../work/2026-12/2133_community-captures/open-model-lane.md)._
* **Cost** (4-core container, `--jobs 2`): about three hours for the 96 renders, median 146 s a film.
  Films can pass the default 600 s render limit (`--render-timeout`): `boz-intro2a` took 723 s alone, and was rendered with the limit raised to 2400 s; no other setting differed.
  `windstrm-twiste2` took 575 s beside one other render.

## 1. How to Run

```
mise run batch-parity                       # resumable: finished stages are skipped
mise run batch-parity -- --films SLUG,...    # named films
mise run batch-parity -- --limit N          # the first N films by slug
mise run batch-parity -- --retry-errors     # rerun stages whose latest record is an error
mise run batch-parity -- --jobs N            # N films at once (default 1)
mise run batch-parity -- --rerun render     # rerun render and every later stage
mise run batch-parity -- --summary          # counts, failing films, lowest and highest SSIM
mise run batch-parity -- --summary --films SLUG,...  # one report row per film
```

Each distinct film (579 `.FLM` files, 529 after de-duplication by sha256, [`batch_films.py`](../../../python/stunt_reel/batch_films.py)) goes through four stages ([`batch_parity.py`](../../../python/scripts/batch_parity.py), [`batch_stages.py`](../../../python/stunt_reel/batch_stages.py)): `archive` (`MAKEONE` through `make_all`; skipped when a sibling `.ALL` exists, 260 films), `capture` (`capture_playone_reference`), `render` (`stuntreel --headless`) and `score` (`stuntreel parity`).
The stages stop at a film's first error.
A capture whose `meta.json` shows a stuck film clock (first and last `film_tick` equal) or fewer than 2 frames is recorded as `capture invalid: ...`, not ok.
A capture runs the build the film's `references.toml` row names, else `<data root>/builds/patch3` from `mise run game-builds`; a film with no row whose patch3 run stalls is retried on `builds/unpatched`, and the capture prints the row to commit ([`capture_run.py`](../../../python/stunt_reel/capture_run.py), [ADR 0029](../../../docs/adr/0029-references-name-each-films-builds-and-reference.md)).
Without the tree a capture is an error naming the task.
The append-only ledger is `build/parity/batch/ledger.jsonl` ([`batch_ledger.py`](../../../python/stunt_reel/batch_ledger.py)), one record per stage run (`slug`, `stage`, `status`, `message`, `seconds`, `ssim`, `iou`); the latest record per slug and stage wins.
Per film, `build/parity/batch/<slug>/report/` holds `report.json` and the contact sheets, copied to `frames/`, and the render is kept: since the render store ([ADR 0027](../../../docs/adr/0027-renders-store-planes-in-per-second-zstd-chunks.md)) one is a few megabytes, where per-tick files ran to 2 to 5 GB per film and were deleted after scoring.
With `--jobs N` each worker runs one film's stages in order; ledger appends and progress lines share one lock, `--max-renders M` (default 2) caps simultaneous renders, and a render waits, polling every 30 s, while less than `--min-free-gb` (default 8) is free under the batch root.
A run that renders or scores first builds the release binary (`--no-build` skips it), and every progress line also goes to `build/parity/batch/batch.log` in UTF-8.
`--rerun STAGE` reruns that stage and every later one whatever the ledger says; a forced render or score first removes its old output, while a forced capture or archive only adds a new run; a later stage the run does not reach (left out of `--stages`, or after a forced stage that failed) is recorded as a `stale` error and its output removed, so a resume reruns it ([ADR 0022](../../../docs/adr/0022-captures-are-add-only-beside-a-read-only-corpus.md)).
Nothing here touches `references.toml`: the survey scores whatever capture it makes and pins nothing.

Since 2026-11-03 the `render` and `score` stages are the film parity operation of [`parity_pipeline.py`](../../../python/stunt_reel/parity_pipeline.py), the same code the single-film loop (`mise run parity`) runs, so the survey now also runs `check_render`.
The `score` stage refuses a render whose film identity conflicts with the capture's (the `.FLM` name, size or hash, or, since #361, the archive hash when both sides record one; a render or capture made before either recorded it skips the archive check silently), or that holds no planes for a captured tick, and records an `error` naming the cause instead of a score.
The results below predate the check, so a rescore can turn a row from a score into an error; a score of a render the check refuses was not parity evidence.

## 2. Results

By latest record per film and stage: archive 47 ok and 40 skipped (sibling `.ALL`), no errors; capture 80 ok and 5 errors; render and score 79 ok. 79 films scored.

* **Scores** (`[Bounded Observation]`, 79 films): median 0.68, 10th percentile 0.53, 90th percentile 0.79, range 0.004 to 0.924. 35 films score 0.70 or more; one reaches 0.88 (`vault-balloon`, 0.9236). 4 are below 0.1 and 7 below 0.5.
  For scale, the two pinned films score about 0.78 (CTRY) and 0.68 (INTRO) with the render tuned for them, so the untuned corpus lands in the same band; no film outside those two is near the 0.90 sign-off.
* **By family** (median, count): `flmonly` 0.73 (36), `desperat` 0.69 (3), `boz` 0.66 (3), `collage4` 0.63 (7), `collage5` 0.60 (9), `egalloc` 0.56 (11); `flmonly` is the best-behaved and `egalloc` the worst, but small families and noisy captures limit what that says.
* **Degenerate scores.**
  (`vault-balloon` was rescored in [section 5](batch-vault-films.md#5-retail-vault-films-on-the-render-store): 0.678 over 108 frames.)
  `vault-balloon` scored 0.9236 with IoU 0.0 and index agreement 0.0 over 3 frames, and its survey capture `frames/002` holds 3 frames at `film_tick` 0, the stuck-clock signature ([`../playone-exe/dosbox-x-legacy.md`](../../playone-exe/dosbox-x-legacy.md#5-measured-behaviour) § 5).
  Films below 0.05 (`collage4-elbarto` 0.0042, `flmonly-act5` 0.0071, `egalloc-egallo10` 0.0114, `flmonly-act1` 0.0196) had one scored frame with IoU about 0.83 and index agreement near 0.
  Neither group is parity evidence; the capture-validity check (§ 1) now rejects the stuck-clock case at capture time, but these scores predate it.
* **Capture stalls are intermittent.**
  `no new frame after 2001 trap hits (0 frame(s) captured, 6 to 9 indices on the page)` after the dialog settled.
  Five films still end in a capture error: `collage4-exit`, `collage4-exit2`, `flmonly-bigman`, `flmonly-count` (stalls) and `flmonly-colprt2` (`capture invalid: only 1 frame(s)`).
  But `amcrisis-ac`, `egalloc-egalloc0` and `egalloc-egalloc5` stalled on the first pass and captured fine on a retry (305 s, 146 s, 311 s), so a stall is not a property of the film.
  Each stall costs about 207 s.
  These were DOSBox-X debugger stalls (no trap hit).
  Re-run on dosbox-automation with both `PLAYONE` builds ([`../playone-exe/patch3.md`](../../playone-exe/patch3.md) § 3), `collage4-exit`, `collage4-exit2` and `flmonly-count` capture whole (`COUNT` is only 92 ticks long).
  The driver's default skip list (`KNOWN_CAPTURE_STALLS`) is now `flmonly-bigman`, which replays a tick apart from boot to boot so a dump pass disagrees with its trace (`--skip` adds slugs, `--films` or `--retry-errors` runs them); `vault-location` left it once the stride plan made it capturable ([section 6](batch-vault-films.md#6-the-suspects-on-the-stride-plan)).
* **Archive timeouts** (`exit 124`, 900 s) hit films of 323 KB or more under the original `cycles = 8000` conf; `MAKEONE` plays in real time, so these were long films, not hangs.
  Under `core = dynamic` and `cycles = max` they were retried and none remains an error ([`../makeone-exe/driving.md`](../../makeone-exe/driving.md) § 8).
* **Orphaned emulators.**
  A timeout killed only the direct Python child on Windows, so each left a `dosbox-x.exe` and a 12 MB stage directory.
  The runner now kills the process tree and `make_all` gets a 90 s head start on its own timeout.
* **HTTP 500 under `--jobs 4`** (`[Bounded Observation]`, [#2225](https://github.com/neilsh/stunt-reel/issues/2225)).
  In the community-film batch on Legion (2026-12-09), about 60 of 246 captures failed with `HTTP Error 500` from the dosbox-automation REST server partway through their window passes; two of them, rerun one at a time, captured fine.
  The client then dropped the reply body, so the cause is unknown.
  Not reproduced in a 4-core cloud container (2026-12-10): 4 films at once ran up to 32 emulators at a load average of about 70, each emulator at about 16% of a core against the 23% it takes at full speed, and of 6 films, 3 captured, `ufoact2-briefing` failed on an unrelated check (`final offset is 367223, expected the file size 364544`), and 2 were still capturing after 40 minutes when the run was stopped; none logged an HTTP error.
  At Legion's rate of about 1 in 4, the five films that reached their passes (`ufoact2-briefing` stopped before them) running with no HTTP error happen by chance about a quarter of the time, so this one run does not rule out CPU starvation; Windows or Legion's load may also matter.
  On Linux a port race cannot cause it: a second emulator on a taken port keeps running with its API off (`failed to bind ... the API is off`), and its client sees `401` until the 30 s launch timeout, a launch failure rather than a mid-pass `500`; Windows bind rules were not tested.
  Since #2225 the error names the request and the start of the reply body, and a pass that gets one runs again on a fresh emulator, at most twice ([`plan.py`](../../../python/stunt_reel/tac/plan.py) `PASS_RETRIES`); a retry replays the same script from boot, and passes the same skew check against pass 1 as a first try.
* **Disk full.**
  The first full run died after 12 films (`WinError 112`): nothing deleted the render output.
  Fixed; see § 1.
* **Frame sampling did not work.**
  An experimental `--sample-frames K` (a stride in trap hits between dumps, removed again) announced a stride of 2 on `vault-balloon` yet captured 112 frames either way, 10 to 11 ticks apart: guest time follows the host clock, so skipped dumps do not widen the spacing ([`../playone-exe/dosbox-x-legacy.md`](../../playone-exe/dosbox-x-legacy.md#5-measured-behaviour) § 5).

The suspects rescored: `vault-balloon` scores 0.678 over 108 frames ([section 5](batch-vault-films.md#5-retail-vault-films-on-the-render-store)), and the four below 0.05 score 0.535 to 0.807 over hundreds of frames ([section 6](batch-vault-films.md#6-the-suspects-on-the-stride-plan)).
The stalls at the dialog were the DOSBox-X debugger harness, not the films: on dosbox-automation `collage4-exit`, `collage4-exit2` and `flmonly-count` capture whole on either build ([#28](https://github.com/neilsh/stunt-reel/pull/28), [#29](https://github.com/neilsh/stunt-reel/pull/29)), and only `flmonly-bigman` stays on the known-stalls list ([#77](https://github.com/neilsh/stunt-reel/issues/77)).
The heavy-load dips under `--jobs 8` were the same harness ([#83](https://github.com/neilsh/stunt-reel/issues/83)).

## 3. Cost

Median stage times, from the ledger: archive 68 s (mixed settings; 7 to 27 s at `cycles = max`), capture 200 s (mean 229, 90th percentile 460, max 722), render 16 s, score 1.2 s.
At the original settings archive generation was 44% of wall time and capture 52%; timeouts and failed captures were 37.5% of it.
Capture is wall-paced (about 0.25 s per frame, 4 s of boot), and no DOSBox-X setting, `turbo` or frame sampling cut it, so serial capture over all 529 films would take about 36 hours.
Eight captures at once on an idle machine finished in 64 s with the tick spread unchanged at 0 to 2 ticks ([`../playone-exe/dosbox-x-legacy.md`](../../playone-exe/dosbox-x-legacy.md#5-measured-behaviour) § 5); `--jobs 8` is therefore the lever, with simultaneous renders capped by `--max-renders`.

## Ruled out

- **De-duplicating by name.**
  The same film appears under several folders (`NewPLAY`, `OldPLAY`, `Morganroth`); only the content hash identifies it.
- **Keeping per-tick rendered frames.**
  Gigabytes per film before the render store; the compact store ([ADR 0027](../../../docs/adr/0027-renders-store-planes-in-per-second-zstd-chunks.md)) is now kept with the report and contact sheets.

## Open questions

1. How many of the other 74 scored films pass the validity rule?
   They have not been checked against it.
2. Resume to cover the remaining 450 films, or sample the families (`egalloc`, `collage4`, `collage5`) where scores are lowest?
   Long films are now capturable but cost about 0.1 s per tick ([section 6](batch-vault-films.md#6-the-suspects-on-the-stride-plan)), so a full resume costs hours per hundred long films; sampling the low families first is the cheaper next step.
3. Why do `ufoact2-devscn23` and `twars2-a` score low on SSIM with IoU near 1?
   Their frames have not been inspected.
