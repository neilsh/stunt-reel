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
- [`summary-community.txt`](summary-community.txt): `batch-parity --summary` over the 246 non-vault films, one report row each, then the ledger summary, as of 2026-12-11.

## Hand-off

The 242 captured films and 15 sample videos are per-film `on_demand` archives in `manifests/cloud-assets.toml` (`captures-<slug>`, `captures-video-<slug>`), uploaded 2026-12-11.
`captures-<slug>` unpacks into `captures/<slug>/`, inside the `captures` archive's folder, so the nesting rule in `tests/test_cloud_assets.py` and fetch's replace step need the change that keeps a nested pinned folder; that lands with this manifest.
Not captured: `flmonly-mammoth`, `flmonly-mammoth2`, `flmonly-sr71flm` (MAKEONE never builds their `.ALL`) and `ufoact2-briefing` (#2411).
Open: the six score errors (#2411) and `capture-video`'s rejected tick logs (#2443).
