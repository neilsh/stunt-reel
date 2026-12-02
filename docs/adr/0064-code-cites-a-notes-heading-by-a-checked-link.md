# Code cites a note's heading by a checked link

## Status

accepted 2026-12-02 for [#1539](https://github.com/neilsh/stunt-reel/issues/1539), on the owner's [decision](https://github.com/neilsh/stunt-reel/issues/1539#issuecomment-7327217020) approving the plan in [#1527](https://github.com/neilsh/stunt-reel/issues/1527#issuecomment-7324515151).
Supersedes in part [ADR 0041](0041-dated-records-live-in-work-folders.md): its last rule on links into dated records, that code cites a document "by its path or a registered anchor token, never by a heading", now allows a heading the check resolves.
The rest of ADR 0041 stands.

## Context

ADR 0041 kept headings out of code citations so that distilling a note, which rewrites its headings often, broke no citation.
Code that needed a part of a note cited it by section number in prose instead (`sod-vm-generators.md section 8.8` in `sod.ksy`), and no check reads a section number.
When a note is re-cut or distilled the number goes on pointing at whatever the new section 8.8 is, or at nothing, and nobody is told.
The SOD VM re-cut ([#1527](https://github.com/neilsh/stunt-reel/issues/1527)) would leave 41 such code comments, in 25 files, pointing at renumbered sections.

`tests/test_doc_invariants.py` already resolves every Markdown link's `#fragment` against the target's headings (`markdown_links.anchors_of`, `anchor_matches`), so a heading that moves fails the gate where a section number would go stale.
Its code scan read `.rs`, `.py`, `.wgsl` and `.toml` only, so Kaitai schemas and Ghidra scripts were not checked at all.

## Decision

* **Code may cite a heading.**
  A comment, docstring or string in code may cite `<path>.md#<heading>`, repo-relative, as well as the path alone or a registered anchor token (`[MEM-*]`, `[FMT-*]`, `[I*]`).
  A section number in prose is not a citation any check reads, so code cites the heading instead; nothing enforces this, and the [#1540](https://github.com/neilsh/stunt-reel/issues/1540) sweep removes the existing ones.
* **The heading must resolve.**
  `test_code_heading_citations_resolve` fails any such citation whose file exists but has no anchor matching the fragment, by the rules Markdown links use; `test_code_cited_docs_exist` still fails a missing file.
* **Schemas and Ghidra scripts are scanned too.**
  The citation checks read `.ksy` and `.java` as well as `.rs`, `.py`, `.wgsl` and `.toml`, outside dated records as before.

## Considered Options

* **Keep the ban and cite by section number.** Rejected: nothing checks the number, which is how the stale citations behind #1527 arose.
* **Cite only the path.** Rejected: a long note leaves the reader to find the part that matters, and the section number crept in to fill that gap.
* **Register an anchor token per cited section.** Rejected: tokens are for facts many files cite ([`doc_anchors.py`](../../python/stunt_reel/doc_anchors.py)); one per section would grow the registry by dozens of entries a single comment uses.

## Consequences

* **Renaming a cited heading fails the gate.**
  Whoever distils or re-cuts a note fixes the code citations to it in the same change, which `mise run check` lists; the cost ADR 0041 avoided is now paid where the heading changes, rather than as a silent stale number.
* **The sweep follows.**
  [#1540](https://github.com/neilsh/stunt-reel/issues/1540) rewrites those 41 section-number citations as heading citations as part of the re-cut.
