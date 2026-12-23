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
- PR B, after PR A merges: build with `mise run shape-catalog -- --films all --frame-step 5 --jobs 3`, `mise run cloud-assets -- pack catalog-shapes`, commit the pin and `manifests/catalog-shapes.toml`, and have the owner run `mise run cloud-assets -- upload catalog-shapes`.
  Verify by [Catalog the stock shapes](../../../docs/howto/catalog-the-stock-shapes.md#pinned-catalog), then write `outcome`.
