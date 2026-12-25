---
title: "Web player: a loading film shows a black or frozen picture, with no sign of what it is doing"
started: 2026-12-24
issue: 3406
outcome: "A film-slate panel over the picture names the film and ticks off the load's steps; a load or switch under 0.3 s shows nothing new."
---

# Web player: a loading film shows a black or frozen picture, with no sign of what it is doing

The plan is [a comment on the issue](https://github.com/neilsh/stunt-reel/issues/3406#issuecomment-8021980427).
The code is [`loading.ts`](../../../site/src/player/loading.ts) and its use in [`main.ts`](../../../site/src/player/main.ts).

- [`loading-screen.cjs`](loading-screen.cjs) drives the built player through the loads that end differently.
- [`first-frame.cjs`](first-frame.cjs) times two builds' first moving frame; [`journal.md`](journal.md) has the result.
