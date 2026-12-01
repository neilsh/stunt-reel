---
title: "Cloud and Jules sessions share no Rust build cache across checkout paths"
started: 2026-12-01
issue: 814
outcome: ""
---

# Cloud and Jules sessions share no Rust build cache across checkout paths

Does a pinned kache store, warmed by the cloud setup, serve at least 90% of this repository's Rust build in a Claude cloud session, at the warmed commit and after `main` moves?
The owner's Phase 1 decision and bar are in the [2026-11-20 issue comment](https://github.com/neilsh/stunt-reel/issues/814); Phase 2, an R2 store shared with Jules, is [#878](https://github.com/neilsh/stunt-reel/issues/878).

## Hand-off

- [#891](https://github.com/neilsh/stunt-reel/pull/891) installed kache in `.claude/cloud-setup.sh --cloud`, and [#1174](https://github.com/neilsh/stunt-reel/pull/1174) made the warm key on a `.warmed` marker and log to `/opt/kache/warm.log`.
- The third PR (2026-12-01) found a project thread had no `RUSTC_WRAPPER` because the SessionStart hook does not run there, so the setup now also writes `/etc/profile.d/stunt-reel-kache.sh`; whether a new thread's commands see it is unverified.
- It measured 97.2% (a tree one and three days behind) and 99.6% (warmed commit, second `CARGO_HOME`) and amended ADR 0017; the figures are in `docs/cloud-rust-build-cache.md`.
- That container's store came from its own setup run, not a snapshot, so the owner decides whether that measurement meets the bar and closes #814.
- Still to check in a fresh project thread: `echo $RUSTC_WRAPPER` prints `/opt/kache/bin/kache`.
