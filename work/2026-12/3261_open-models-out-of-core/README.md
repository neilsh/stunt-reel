---
title: "Open-model code and inputs live inside the stunt-core decoder"
started: 2026-12-24
issue: 3261
outcome: "The decoder no longer calls open-model code; on 2026-12-26 the owner kept the modules in stunt-core and declined the new crate."
---

# Open-model code and inputs live inside the stunt-core decoder

How do we get open-model code and inputs out of the crate that decodes the game's files?

[plan.md](plan.md): an enum for the world source first, then the calls from core into open models, then a separate crate if Neil approves the ADR.
Start with slice 1; nothing blocks it.
