---
title: "A low-integrity cargo shim and uv build cache break Windows Rust and Python gates"
started: 2026-12-16
issue: 2677
outcome: ""
---

# A low-integrity cargo shim and uv build cache break Windows Rust and Python gates

Dated record for the #2677 milestone-1 investigation and the #2685 root-cause investigation.
Current facts and owner repair are in [Windows ACL and integrity labels](../../../docs/windows-acl.md).

## Hand-off

- Milestone 1 shipped in #2721: `mise run doctor` probed the shared cache's `cargo.exe` for a Low label, with owner repair in `docs/windows-acl.md`.
- This Part-of PR for #2677 extends the probe to `rustup.exe` and records the 2026-12-17 trace in the journal.
- Prevention stays open on #2677 per the maintainer decision of 2026-12-16.
- Live verification after the owner repair remains owner-only and waived in the PR body.
