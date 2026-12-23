---
title: "Open models: the community shape catalogue is rebuilt every session instead of fetched from a pinned private archive"
started: 2026-12-22
issue: 2715
outcome: "Sessions can fetch the shape catalog of every film as the private `catalog-shapes` archive, built at 969b0ba (407 of 407 films)."
---

# Open models: the community shape catalogue is rebuilt every session instead of fetched from a pinned private archive

Question: can a session fetch the community shape catalog instead of rebuilding it?
The plan is the 2026-12-20 `## Tentative plan` comment on #2715, in two PRs.

## Handoff

- PR A: the `--films all` record, `pack`'s check, the unpinned `[catalog-shapes]` archive and the docs.
- PR B: the catalog is built at 969b0ba (407 of 407 films) and pinned as `v2/catalog-shapes-1ab49be9dd7945e9.tar.zst`.
  On the owner's choice a cloud session uploaded it with `mise run cloud-assets -- put catalog-shapes` ([ADR 0071](../../../docs/adr/0071-cloud-sessions-upload-to-a-locked-bucket.md)).
  On an empty data root, `fetch` and `verify --cache` passed and `open-gaps` reported 398 catalogs.
