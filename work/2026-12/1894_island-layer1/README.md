---
title: "Stand-in island layer 1: road, rail and runway network and flat lots, with contact recall"
started: 2026-12-06
issue: 1894
outcome: "Built: layer 1 (motorways, roads, decks, rivers, harbour, paved lots) in data/island/features.toml and map-contacts --stand-in-island recall; flat recall 28.6 % to 61.1 % over 417 films"
---

# Stand-in island layer 1: road, rail and runway network and flat lots, with contact recall

Plan: [`plan.md`](plan.md); per-film recall: [`recall.csv`](recall.csv) (layer 0 is the #1846 file, layer 1 this one).
Scratch derivation (not committed, per the #1846 rule) and pictures: project files `1894-island-layer1/`.
The full-survey output (`contacts.json` per film) stays in the data root under `catalog/map-contacts-1894/`.

Layer 1 adds no rail or runway: every traced rail line and runway cluster lies within its width plus 8 m of a #1846 rail or runway, so the coverage rule drops it.

Handoff: layer 2 (big solids, one box each) is next; solid recall is 1.7 % and only boxes raise it.
Water was added on Neil's ask (2026-12-06): in a partial survey of 259 films, 56 touched a river, harbour, dock or moat placement (scratch count by shape name, project files `1894-island-layer1/`).
