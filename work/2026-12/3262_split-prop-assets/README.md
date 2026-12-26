---
title: "prop_assets.rs mixes pack parsing, placement, model import and palette snapping"
started: 2026-12-24
issue: 3262
outcome: "prop_assets.rs is split by subject (#3339, #3340)"
---

# prop_assets.rs mixes pack parsing, placement, model import and palette snapping

How do we split this file by subject without changing behaviour?

[plan.md](plan.md): move the code into five modules, then the tests.
Start with slice 1; it lands before #3260 slice 1.
