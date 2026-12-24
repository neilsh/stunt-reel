---
title: "Distill docs/quality-gate.md, second pass"
started: 2026-12-24
outcome: "CI's jobs, caches, docs-only scoping and required checks moved to their own page, docs/ci.md; the gate page keeps the gate, its scope, the hook, gate duration, Pages deploy and the test notes"
---
# Distill `quality-gate.md`, second pass

[`docs/quality-gate.md`](../../../docs/quality-gate.md) was 21,638 bytes, over its 20,480-byte budget (`mise run doc-health`, 2026-12-24).
The [first pass](../distill-quality-gate/README.md) had already moved its dated observations and said a further cut meant splitting the page, so this one moved no narrative and wrote no journal.

- The CI paragraphs, one subject apart from running the gate, moved to [`docs/ci.md`](../../../docs/ci.md), split by job group under headings (Windows, other jobs, coverage, caches and tools, docs-only pull requests, required checks); the gate page keeps a one-paragraph `CI` section linking it.
- The gate page's opening paragraphs gained `Scope` and `Pre-commit hook` headings, with sentences tightened but no fact dropped.
- Every heading other pages and journals link (`#pages-deploy`, `#gpu-tests`, `#gate-duration-and-harness-timeouts`, `#a-permissionerror-on-windows`, `#tests-that-failed-under-concurrent-gates`, `#stunt-core-test-kinds`) keeps its name, and the code comments that cite the page for the GPU lock and `PermissionError` still point at the text that explains them.
- The gate page is now 15,334 bytes, about three quarters of its budget, and `ci.md` 6,299.
- ADR 0047 still cites `quality-gate.md` for the Windows jobs and `quality-result`; an ADR is a dated record, and the page it cites links `ci.md`, so the citations stay.
- `README.md`, `docs/tasks.md` and `docs/development.md` now send CI readers to `ci.md`.
