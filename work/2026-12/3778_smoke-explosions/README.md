---
title: "fix(render): smoke and explosions stop short or go missing in the modern look"
started: 2026-12-29
issue: 3778
outcome: ""
---

# fix(render): smoke and explosions stop short or go missing in the modern look

Why do the modern look's smoke columns and explosions stop short, go missing or take the wrong colour, and is it one cause?

It is not one cause: [plan.md](plan.md) names eight faults in our particle rules and splits the fixes into five PRs.
[`switches/DBG_OFF.diff`](switches/DBG_OFF.diff) is the trial of all of them, on `7733dc4`, each behind a `DBG_OFF` name.
