---
title: "Does the 12-bit angle lookup still raise LAND's terrain loss on 628-760 and 771-1071?"
started: 2026-12-02
issue: 1642
outcome: "Answered: on main (4bc0a7a) the lookup lowers every land run (628-760 -13%, 771-1071 -32%, film -31%); the rise measured at 87f76b8, before #1556's per-word blend and the terrain-line changes, does not hold. A constant view offset and round to nearest lower land; frames 749, 771 and 859 still lose terrain under the lookup, not probed."
---

# Does the 12-bit angle lookup still raise LAND's terrain loss on 628-760 and 771-1071?

The [plan](plan.md) and the [journal](journal.md).
