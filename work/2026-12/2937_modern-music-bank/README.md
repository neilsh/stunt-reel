---
title: "Sampled-instrument film music has never been heard against the AdLib synth"
started: 2026-12-22
issue: 2937
outcome: "Dropped: after hearing AdLib and sampled clips, Neil chose not to ship sampled music (2026-12-22). The OPL2 synth stays the only one for XMIDI songs."
---

# Sampled-instrument film music has never been heard against the AdLib synth

Steps 1-3 of the [tentative plan on #2923](https://github.com/neilsh/stunt-reel/issues/2923#issuecomment-7936201960): cut FluidR3_GM, add a sampled backend, match its level.
The cut bank is 72.7 MB, over the plan's 15 MB.
Sampled music was dropped after listening, and no backend is on `main`.
The measurements are in [`journal.md`](journal.md).

- [`cut_bank.py`](cut_bank.py) writes the bank; [`sizes.py`](sizes.py) estimates the tighter cuts ([`sizes.csv`](sizes.csv)).
- [`envelopes.py`](envelopes.py) ([`envelopes.csv`](envelopes.csv)) and [`registers.py`](registers.py) ([`registers.csv`](registers.csv)) weigh the MT-32 reading of the songs' program numbers against the General MIDI one.
- [`notes.py`](notes.py) and [`render_check.rs`](render_check.rs) render every note of the songs from the cut bank and the source ([`silent_notes.csv`](silent_notes.csv)).

The bank and the source SoundFont are not in the repository.
The source is Ubuntu's `fluid-soundfont-gm` package (`apt-get download`, then `dpkg-deb -x`); the journal pins its version and hashes.
