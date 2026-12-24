# The web player keeps the fitted open models between visits

## Status

Accepted 2026-12-23 ([#3254](https://github.com/neilsh/stunt-reel/issues/3254)), under Neil's request that day to make loads faster, cached ones included.
Amends [ADR 0068](0068-the-web-player-fits-open-models-in-a-worker.md), whose worker's bytes "are never stored and carry no version".

## Context

A film drawn on the open models waits for the worker's fit, its encoding and the page's decode on every visit, though the zips, the wasm and the pack order are the same as last time.
With everything else cached that was 0.6 to 0.8 s of the wait on one laptop ([open-model load](../../research/render-perf/open-model-load.md) section 5).

## Decision

* After it posts the models to the page, the fit worker writes the same bytes to Cache Storage (`stunt-reel-fitted-v1`).
* The entry's address names what made them: the wasm's content-hashed file name, the sha256 of each zip fitted, and the pack order unless it is the default.
  The encoding still carries no version, because a new build has a new wasm name.
* One entry is kept, about 40 MB, or 51 MB with the posed people; writing it drops the others.
* The page looks for the entry as soon as it starts, beside the wasm's download, and starts the worker only when there is none.
  It looks first for models fitted with every lazy zip, which serve any film.
* Kept models that do not decode are fitted again without another look at the store, and the page asks for their deletion.
* The dev server (`mise run site-serve`) keeps nothing, because its wasm's address does not change with its content.
* A browser without Cache Storage, or one that refuses the write, fits on every visit as before.

## Consequences

* A return visit starts no fit worker, fetches no open-models zip and decodes the kept bytes.
* The first visit after a deploy that changes the wasm or a zip fits again.
* The site takes up to about 51 MB more of the visitor's disk, which the browser may evict.
* A visitor who once played a film with the posed people decodes them on later visits too.

## Considered options

* **Fit only what the film draws.** Shortens the first visit as well, but a second film needs a second fit, and the island's own rows are about 60% of the generator rows ([open-model load](../../research/render-perf/open-model-load.md) section 5).
* **Compress the entry.** Saves disk, but the page would inflate it on every visit; not measured.
* **Ship the fitted models.** ADR 0068 rejected the download.
