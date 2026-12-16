---
title: "Rust crates carry avoidable clippy gaps, unchecked validator arithmetic, stringly errors, clones, and boilerplate"
started: 2026-12-15
issue: 2664
outcome: "Delivered in five follow-up PRs (#2665-#2669): vetted Clippy lints and checked parity arithmetic, typed crate-seam errors, standard FromStr/Display traits and stable JSON/glTF visibility formatting, clone/collect/IO cleanup, and duplicated-helper/API hygiene with the final gate green."
---

# Rust crates carry avoidable clippy gaps, unchecked validator arithmetic, stringly errors, clones, and boilerplate

Follow-up plan and implementation tracker for the December 2026 idiomatic-Rust workspace audit tracked in [GitHub issue #2664](https://github.com/neilsh/stunt-reel/issues/2664).
See [plan.md](plan.md) for the Clippy lint fact-check, the five-PR split across sub-issues, the parity overflow fix design, and the verification checklist.

The stack review corrected the borrowed capture writer to preserve Serde's option encoding in [PR #2674](https://github.com/neilsh/stunt-reel/pull/2674).
[PR #2675](https://github.com/neilsh/stunt-reel/pull/2675) clarified the camera and loader contracts and uses slices for the paired-column validator.
