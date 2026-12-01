---
title: "The pages ADR 0057 pairs on location's and intro's worst frames lie one to three ticks early"
started: 2026-11-29
issue: 1232
outcome: "LOCATION 2003 and 2080 are pages read after their own pass's copy, which show the slot clock; INTRO 1343 and 2696 lie in runs where most pictures match our render later whatever their words, and INTRO 1508 shows a state no slot pass had reached, cause open. A stale-page pairing is proposed against ADR 0057, not adopted."
---

# The pages ADR 0057 pairs on location's and intro's worst frames lie one to three ticks early

The question: why five pages match a render one to three ticks after ADR 0057's `render_tick`.
[`journal.md`](journal.md) holds the measurement, on the full-rate recordings' per-frame words and pictures; [`proposal.md`](proposal.md) the pairing change it suggests, for the owner.
The scripts beside them write the `.txt`, `.csv` and `.csv.gz` files the journal cites.

Handoff: the finding is in [`capture.md` § 4](../../2026-12/1504_dosbox-x-notes/capture.md#4-observed-results).
Next, if the owner accepts the proposal: a harness and scorer change that amends ADR 0057, and a look at what puts INTRO's scene ahead of our render at ticks 1300..1349 and 2650..2799.
