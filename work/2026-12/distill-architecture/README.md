---
title: "Distill docs/ARCHITECTURE.md"
started: 2026-12-12
outcome: "No dated narrative to move; link labels shortened, repeated links made reference definitions and the longest module descriptions trimmed, bringing the page under its budget"
---
# Distill `ARCHITECTURE.md`

The page was 25,187 bytes, over the 20 KB budget (`mise run doc-health`, 2026-12-12), having grown back from the 14,214 bytes the [November distillation](../../2026-11/distill-architecture/README.md) left.
The daily gardening routine distilled it again:

- it held no dated round, session log or superseded result: its one dated line, the pointer to the closed 2026-10-25 architecture-deepening programme, is a one-sentence link that `tests/test_doc_invariants.py` lists in `WORK_POINTERS`, so it stays and this folder has no `journal.md`;
- each research-note link in the table labelled with its full path is now labelled with its file name, and each ADR link labelled with its file path is labelled `ADR NNNN`; the targets are unchanged;
- each link the table repeats with the same target became a reference definition below the table;
- after the first five rows, which name each seam's contract type, the seam column gives the seam's number only, as the page's introduction now says;
- the longest module descriptions name each module's subject instead of listing its parts, which the modules' own doc comments state: `link.rs`, both `gouraud.rs`, `world/mod.rs`, `scenery/mod.rs`, `placed.rs`, `unbaked.rs`, `probe.rs`, `slot_order.rs`, `open_model.rs`, `frame.rs`, `stunt-gen`, `data/open/`, `stunt-scene`, `shape_catalog`, `map_contacts`, `shape_boxes`, `shape_views`, `stunt-score` and `main.rs`'s helper files, whose links stay;
- a stray empty cell closing the `stunt-render` row was removed.

Every link target on the old page is still on it.
Cutting to three quarters of the budget (15 KB) would mean dropping research-note links from rows, which the page exists to route in one hop, so it stops near 19 KB.
