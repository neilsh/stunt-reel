---
title: "Tracker: sand3d shape pack for every discrete open-model object"
started: 2026-12-11
issue: 2394
outcome: "The ordered pack list stays (ADR 0069). The sand3d pack shipped, was frozen on 2026-12-12 and is retired by #2647; its rows are now stunt-gen recipes."
---

# Tracker: sand3d shape pack for every discrete open-model object

Can every discrete open-model object (vehicles, buildings, structures, props, trees and rocks; about 1,500 rows of `data/open/props/`) draw a box-fitted [sand3d](https://github.com/Sandflow-ai/sand3d) model, chosen beside our generators and the Kenney rows from an ordered list of shape packs?
Planes, terrain tiles, roads, signs, flags, plates, markers, hills and letters stay with the generated pack.

- [`decisions.md`](decisions.md): the owner's grilling answers of 2026-12-11 (Q1-Q17), with the joint findings that are deferred.
- [`opcode-census.txt`](opcode-census.txt): which SOD opcodes the 2,462 stock shapes run at rest, the evidence for decisions Q4 and Q5.
- [`plan.md`](plan.md): the phases, requirements and the plan-review decisions; [ADR 0069](../../../docs/adr/0069-open-models-draw-from-an-ordered-list-of-shape-packs.md) is its engine decision.
