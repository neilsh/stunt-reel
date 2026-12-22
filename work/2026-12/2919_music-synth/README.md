---
title: "Nothing turns a film's XMIDI songs into sound"
started: 2026-12-21
issue: 2919
outcome: "stunt-audio and `stuntreel music-wav` write the same OPL2 registers as DRIVER3.BIN for every .XMA, .XMP and .XMM song (PR 2927)."
---

# Nothing turns a film's XMIDI songs into sound

PR A of the [revised plan for #2894](https://github.com/neilsh/stunt-reel/issues/2894#issuecomment-7928682998): the timbre bank parser, the AdLib driver in `crates/stunt-audio`, and `stuntreel music-wav`.
The evidence is in [`journal.md`](journal.md); [`compare_writes.py`](compare_writes.py) compares our register writes with those of `DRIVER3.BIN`.
