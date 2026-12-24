---
title: "Cut render start-up with an on-disk wgpu pipeline cache"
started: 2026-12-02
issue: 1658
outcome: "Rejected: lavapipe stores no pipeline data in a wgpu pipeline cache and the RTX 4070 runs no faster warm; the draft is kept as pipeline-cache.patch, not merged."
---

# Cut render start-up with an on-disk wgpu pipeline cache

An on-disk wgpu pipeline cache was tried for one-tick start-up (#1658) and rejected; the measurements are in [`journal.md`](journal.md) and the draft in [`pipeline-cache.patch`](pipeline-cache.patch).
