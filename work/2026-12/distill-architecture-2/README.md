---
title: "Distill docs/ARCHITECTURE.md (second December pass)"
started: 2026-12-22
outcome: "No dated narrative to move; module descriptions trimmed, main.rs's helper-file links replaced by their subjects, repeated links made reference definitions and the decoder section shortened, bringing the page just under its budget"
---
# Distill `ARCHITECTURE.md`, second December pass

The page was 22,642 bytes, over the 20 KB budget (`mise run doc-health`, 2026-12-22), ten days after the [first December pass](../distill-architecture/README.md) left it near 19 KB: rows for the music, sound, CAD-export, palette-swatch and shape-atlas work had grown it back.
The daily gardening routine distilled it again:

- it still holds no dated round, session log or superseded result; its one dated line, the pointer to the closed 2026-10-25 architecture-deepening programme, is listed in `WORK_POINTERS` in `tests/test_doc_invariants.py`, so it stays and this folder has no `journal.md`;
- in module rows the seam cell `— (game data read at run time)` is now `—` alone, and the introduction says what a bare dash in a `crates/` row means;
- the longest module descriptions name each module's subject instead of listing its parts, which the modules' own doc comments state, and the issue numbers in them are gone;
- the `main.rs` row names its helper modules' subjects instead of linking each of its eight helper files; unlike the first December pass, which kept every link, this drops eight code-file links that routed to no note of their own (each shared the row's `flm.md` and `timeline-and-ticks.md`), so a renamed helper no longer fails the check through this page;
- links the table repeats with the same target (`method.md`, `music-driver.md`, `xmidi.md`, `set.md`) became reference definitions;
- the decoder section cites Seam 3 in `docs/SPEC.md` for the single `decode_sod` entry point and its modes, which SPEC already states, and keeps the decode record's contents and why consumers do not re-validate; the history pointer no longer lists the closed programme's four units or its closure note, which its overview holds, and the introduction leaves the format catalog to the `research/formats/` row, which links it.

Every research-note link on the old page is still on it.
Cutting to three quarters of the budget (15 KB) would mean dropping research-note links from rows, which the page exists to route in one hop, so it stops at 20,446 bytes, just under the 20,480-byte budget.
The page grows by a row with each new crate or subcommand; splitting the `stunt-cli` subcommand rows into their own routing page, as `architecture-python.md` was split off, would keep it under budget for longer.
