---
title: "What sets the SOD complex1..3 detail flags in PLAYONE, and which branch it draws, is unknown"
started: 2026-12-02
issue: 1643
outcome: "PLAYONE holds complex1..3 set (work:0x8068..0x806A, 0xFF from startup, live 0xFF on BOMB and CTRY) and no walked or scanned corpus shape tests them; no renderer change"
---

# What sets the SOD complex1..3 detail flags in PLAYONE, and which branch it draws, is unknown

The [plan](plan.md) and the [journal](journal.md) hold the work; [`sod.md`](../../../research/formats/sod.md) Q-SOD-05 holds the answer.
No renderer change follows: no walked or scanned shape in the corpus carries a `complex` section, and `vm.rs` would draw one as `PLAYONE` does.
