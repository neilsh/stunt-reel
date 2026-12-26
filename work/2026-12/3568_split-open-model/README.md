---
title: "open_model.rs mixes island building, prop shapes and mesh fitting"
started: 2026-12-26
issue: 3568
outcome: ""
---

# open_model.rs mixes island building, prop shapes and mesh fitting

Plan: [`plan.md`](plan.md) (based on `b1e33fb`).
Splits `crates/stunt-core/src/world/open_model.rs` into `crates/stunt-core/src/world/open_model/{mod,island,shape,fit}.rs` with all 33 public re-exports and 48 tests (45 default + 3 `serde`-gated) preserved.
The plan's map was carried out in full as a trial on `b1e33fb`; the plan records what the trial needed beyond a plain move.
