---
title: "Open-model code and inputs live inside the stunt-core decoder"
started: 2026-12-24
issue: 3261
outcome: ""
---

# Open-model code and inputs live inside the stunt-core decoder

How do we get open-model code and inputs out of the crate that decodes the game's files?

[plan.md](plan.md): an enum for the world source first, then the calls from core into open models, then a separate crate if Neil approves the ADR.
Start with slice 1; nothing blocks it.
