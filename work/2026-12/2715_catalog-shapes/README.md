---
title: "Open models: the community shape catalogue is rebuilt every session instead of fetched from a pinned private archive"
started: 2026-12-22
issue: 2715
outcome: ""
---

# Open models: the community shape catalogue is rebuilt every session instead of fetched from a pinned private archive

Question: can a session fetch the community shape catalog instead of rebuilding it?
The plan is the 2026-12-20 `## Tentative plan` comment on #2715, in two PRs.

## Handoff

- PR A: the `--films all` record, `pack`'s check, the unpinned `[catalog-shapes]` archive and the docs.
- PR B: the catalog is built at 969b0ba (407 of 407 films) and pinned as `v2/catalog-shapes-1ab49be9dd7945e9.tar.zst`; the packed file is not in the bucket yet.
  A copy is in the project files under `2715-catalog-shapes/`.
  Left: upload it, verify by [Catalog the stock shapes](../../../docs/howto/catalog-the-stock-shapes.md#pinned-catalog), then write `outcome` and merge.
