---
title: "The 161 mise tasks are hard to find, and their names and flags are inconsistent"
started: 2026-12-22
issue: 3007
outcome: "Landed: tasks live in mise-tasks/<area>.toml, tagged by file, with one-sentence descriptions, one meaning for each flag that clashed and three renames behind aliases; ADR 0076 holds the naming rule."
---

# The 161 mise tasks are hard to find, and their names and flags are inconsistent

`mise.toml` holds 161 tasks in one file, with long descriptions, inconsistent flags and a few misleading names.
The owner chose the plan with a few renames on 2026-12-22.

- [`plan.md`](plan.md): the nine PRs, their order and the trials behind them.
- [`names.csv`](names.csv): each task's area file, its count of live `mise run` mentions at `054f780`, and its name in the full scheme that was not adopted.
- [`quiz/`](quiz/prompt.md): the name quiz's prompt, requests and answers, and [the repeat with the new descriptions](quiz/described-repeat.md).
