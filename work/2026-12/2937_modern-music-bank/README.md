---
title: "Sampled-instrument film music has never been heard against the AdLib synth"
started: 2026-12-22
issue: 2937
outcome: ""
---

# Sampled-instrument film music has never been heard against the AdLib synth

Steps 1-3 of the [tentative plan on #2923](https://github.com/neilsh/stunt-reel/issues/2923#issuecomment-7936201960): cut FluidR3_GM, add a sampled backend, match its level.
**Stopped after step 1:** the cut bank is 78.7 MB, over the plan's 15 MB, so nothing else is built until Neil decides.
The measurements are in [`journal.md`](journal.md).

- [`cut_bank.py`](cut_bank.py) writes the bank; [`sizes.py`](sizes.py) estimates the tighter cuts ([`sizes.csv`](sizes.csv)).
- [`envelopes.py`](envelopes.py) reads the AdLib timbres that show the songs' program numbers are in MT-32 order ([`envelopes.csv`](envelopes.csv)).

The bank and the source SoundFont are not in the repository.
The source is Ubuntu's `fluid-soundfont-gm` package (`apt-get download`, then `dpkg-deb -x`); the journal pins its version and hashes.
