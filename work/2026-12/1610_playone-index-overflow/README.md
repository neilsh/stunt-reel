---
title: "Test what PLAYONE does when an archive's id index fills its 10,000-byte region"
started: 2026-12-02
issue: 1610
outcome: "CTRY plays to its end while the id index leaves 3 or more cache nodes (index up to 9,970 bytes), stalls with 2 or 1, and hung at load in the six arms from 9,992 to 11,324 bytes. Recorded in id-index-limit.md and superset.md open question 1."
---

# Test what PLAYONE does when an archive's id index fills its 10,000-byte region

Per-frame memory logs of `CTRY.FLM` on dosbox-automation in a cloud session, the own `CTRY.ALL` padded until its id index nears and passes the 10,000-byte region; the log is [`journal.md`](journal.md), the finding is [`id-index-limit.md`](../../../research/playone-exe/id-index-limit.md).
The arms, logs and one-off scripts are in `<data root>/bench/vault-ctry/1610/`.

## Handoff

The id index limits an archive through the cache nodes it leaves: CTRY plays with 3 nodes and not with 2, and the six indexes of 9,992 to 11,324 bytes tried hang the load.
`pad-all` prints each archive's index bytes.
What the overflowing arms spin on, and how many nodes other films need, are `id-index-limit.md` open question 1.
