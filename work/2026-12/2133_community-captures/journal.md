# Journal

## 2026-12-09 to 2026-12-11: local capture runs

Serial `batch-parity -- --retry-errors` runs on the primary Windows machine, ledger `build/parity/batch/ledger.jsonl`.
Of 246 non-vault films, 242 captured, rendered and carry `sound_samples: "stubbed"`; 236 scored.

- Not captured: `flmonly-mammoth`, `flmonly-mammoth2`, `flmonly-sr71flm`: the `archive` stage's MAKEONE run never returned (one at 1427 s with an automation HTTP 500, the others at the 2400 s `--archive-timeout`); the cloud investigation found their `.FLM` files cannot build.
- Not captured: `ufoact2-briefing`, twice: `final offset is 367223, expected the file size 364544`.
- Score errors, all `render has no render planes for 1 captured tick(s)`: `collage4-romrod` (tick 10727), `egalloc-egalloc2` (14852), `flmonly-busman` (7647), `flmonly-paraescp` (9110), `flmonly-petro` (10905), `twars2-i` (19440).
- Capture errors that a later serial retry cleared: 30 DOSBox exits with an automation `HTTP Error 500` on 2026-12-09, and `twars2-f`, `twars2-g` (`Invalid link state 5800 when reconfiguring MCB chain`).

## 2026-12-11: repeatability

Twenty captured films were recaptured with `capture-ref --out` (ten one at a time, ten four at once) and compared with `capture-compare` against their batch capture, paired by `film_tick`.
All 19 that completed had every paired page identical, equal palettes on every paired tick, and zero differing pixels; the `--shift 3` pass found nothing to place.
The twentieth, `flmonly-devil` in the four-at-once set, stopped on its last window pass with an automation `HTTP Error 500`.

| Set | Films | Identical pages |
|---|---|---|
| one at a time | collage4-tyler, collage5-col5-1, egalloc-egalloc9, flmonly-carrier, pittjet-pitjet3a, szilla-sz4, twars2-p, ufoact2-part02b, collage4-josh, collage5-col5-7 | 732/732, 489/489, 800/800, 376/376, 679/679, 672/672, 834/834, 781/781, 747/747, 377/377 |
| four at once | egalloc-egalloc3, flmonly-remote, szilla-sz1, twars2-e3teaser, ufoact2-devscn23, collage4-todd, collage5-col5-5, egalloc-egalloc7, szilla-promoz | 592/592, 432/432, 1027/1027, 385/385, 451/451, 590/590, 666/666, 936/936, 200/200 |

## 2026-12-11: video sample

`capture-video` on the same twenty films, one at a time, sound stubbed: 15 recorded, each ending `hold` (the film's end, not the 30000-frame cap), 70–205 s each, `capture.avi` 0.8–18 MB (107 MB together).
Three were refused with `video log: film_tick falls` by one or two ticks (`twars2-p`, `collage4-todd`, `ufoact2-part02b`, #2443); two ended in a Lua script error after 457 s (`szilla-sz1`, `egalloc-egalloc7`).

## 2026-12-11: private bucket

The 242 frame captures (with `archives/` where `make-all` built the `.ALL`) and the 15 videos packed at zstd 19 to 318 MiB in 257 archives, the largest 17 MiB.
The frames compress to about 1–1.5 % of their raw 14 GiB.

## 2026-12-12: cloud videos, alphabetical rows 9-76

`capture-video` recorded 68 community films in a cloud thread (2 at a time, sound stubbed), each packed and put as `captures-video-<slug>` (`capture.avi` + `meta.json`).
Four ended `hold` after under 1,000 frames and are near-empty: collage4-exit and collage4-exit2 (816 frames, 0 palette changes; both listed as capture stalls in `batch_stages.py`), flmonly-bigfoot (898), flmonly-bomberpl (889).
The bucket lock refuses re-putting a pinned key, so a better recording of these four needs a new key.
Rows 1-8 (amcrisis through britain-bob2) are Legion's.

## 2026-12-23: first community baseline

- **Question**: what do the pinned community captures score, and are the four small videos complete?
- **Method**: on `c22d983`, `batch-parity --community-evidence --software-only` over the 96 pixel films in 12 batches of 8, `community-parity collect` per batch and `merge`, then `open-model-score --films` over the other 146 in four shards, in a 4-core cloud container.
  `boz-intro2a` passed the fixed 600 s render limit twice and was rendered through a wrapper that set `batch_parity._RENDER_TIMEOUT` to 2400 s.
- **Result**: 94 films scored (SSIM median 0.9215), 2 unscored, and `compare` of the baseline with itself shows no drift and no `not comparable` film.
  The raw file is [`scores.toml`](../../../research/parity/community/scores.toml); the open-model figures are [`open-model-lane.md`](open-model-lane.md).
- **Verdict**: adopted as the advisory baseline.
- **Lives in**: [`batch.md`](../../../research/parity/surveys/batch.md#community-baseline).
