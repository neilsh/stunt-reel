---
title: "Check the SOD decoder against SITools shape sources and their compiled BINs"
started: 2026-12-02
issue: 1666
outcome: "The 10 shipped SITools source/BIN pairs agree with the opcode table except `PERS`, whose operands were reversed; `vm.rs` now decodes the `ifvis … ifnot` else branch (no shape in `SUPERSET.ALL` changes)."
---

# Check the SOD decoder against SITools shape sources and their compiled BINs

The SITools `.SOD` macro sources checked against their compiled BINs; findings in [`journal.md`](journal.md).
