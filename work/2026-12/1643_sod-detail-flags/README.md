---
title: "What sets the SOD complex1..3 detail flags in PLAYONE, and which branch it draws, is unknown"
started: 2026-12-02
issue: 1643
outcome: "work:0x8068..0x806A, most likely complex1..3 (hypothesis), are 0xFF from startup and live on BOMB and CTRY; no walked or scanned IFVIS/BVIS tests them; no renderer change"
---

# What sets the SOD complex1..3 detail flags in PLAYONE, and which branch it draws, is unknown

The [plan](plan.md) and the [journal](journal.md) hold the work; [`sod.md`](../../../research/formats/sod.md) Q-SOD-05 holds the answer.
No renderer change follows: no walked or scanned `IFVIS`/`BVIS` in the corpus carries a `complex` section, and `vm.rs` would draw one as `PLAYONE` does.
