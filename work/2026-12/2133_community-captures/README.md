---
title: "Capture the community films and track their parity"
started: 2026-12-11
issue: 2133
outcome: ""
---

# Capture the community films and track their parity

Capture, render and score every community film the batch survey (`mise run batch-parity`) finds, and keep the captures in the private bucket for cloud sessions.

## Records

- [`journal.md`](journal.md): the local capture runs, the repeatability check and the video sample, 2026-12-09 to 2026-12-11.
- [`summary-community.txt`](summary-community.txt): `batch-parity --summary` over the 246 non-vault films, then the ledger summary, taken on 2026-12-11 before the last retry.
  It still lists `unknown-soldier`, `unknown-the`, `unknown-unknown` and `windstrm-twiste2` as capture errors; that retry captured and scored all four, so 242 are captured and 236 scored, not its 238 and 232.

## Hand-off

The 242 captured films and 15 sample videos are per-film `on_demand` archives in `manifests/cloud-assets.toml` (`captures-<slug>`, `captures-video-<slug>`), uploaded 2026-12-11.
`captures-<slug>` unpacks into `captures/<slug>/`, inside the `captures` archive's folder, so the nesting rule in `tests/test_cloud_assets.py` allows it only for an `on_demand` archive, and fetch's replace step keeps a nested pinned folder (ADR 0042).
Not captured: `flmonly-mammoth`, `flmonly-mammoth2`, `flmonly-sr71flm` (MAKEONE never builds their `.ALL`) and `ufoact2-briefing` (#2411).
Cloud check, 2026-12-12: fetching `captures-twars2-p`, `captures-collage4-tyler` and `captures-flmonly-remote`, then `batch-parity --stages render,score` on lavapipe, gave the summary's SSIM to three places (0.910, 0.900, 0.926).
Video timing, for sharing the full video pass with cloud sessions (ADR 0071): a cloud session recorded `flmonly-carrier` in 105 s on 2026-12-11, after a 186 s `make-all`; the primary machine's run of all 227 remaining films, started 2026-12-12, took 529 s for `amcrisis-ac`, 17 min for `boz-city` and 62 min for `bondo-bondo` (47.6 MB).
The owner stopped that run after 8 films to leave the rest to cloud sessions: `captures-video-<slug>` for `amcrisis-ac`, `amcrisis-ac2`, `bondo-bondo`, `boz-city`, `boz-end3`, `boz-intro2a`, `britain-bob1` and `britain-bob2` are uploaded and pinned; the other 219 community films have no video yet.
Open: the six score errors (#2411) and `capture-video`'s rejected tick logs (#2443).
