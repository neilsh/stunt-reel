---
title: "Sampled-instrument film music has never been heard against the AdLib synth"
started: 2026-12-22
issue: 2937
outcome: ""
---

# Sampled-instrument film music has never been heard against the AdLib synth

Steps 1-3 of the [tentative plan on #2923](https://github.com/neilsh/stunt-reel/issues/2923#issuecomment-7936201960): cut FluidR3_GM, add a sampled backend, match its level.
**Stopped after step 1:** the cut bank is 72.7 MB, over the plan's 15 MB, so nothing else is built until Neil decides.
The measurements are in [`journal.md`](journal.md).

- [`cut_bank.py`](cut_bank.py) writes the bank; [`sizes.py`](sizes.py) estimates the tighter cuts ([`sizes.csv`](sizes.csv)).
- [`envelopes.py`](envelopes.py) ([`envelopes.csv`](envelopes.csv)) and [`registers.py`](registers.py) ([`registers.csv`](registers.csv)) weigh the MT-32 reading of the songs' program numbers against the General MIDI one.
- [`notes.py`](notes.py) and [`render_check.rs`](render_check.rs) render every note of the songs from the cut bank and the source ([`silent_notes.csv`](silent_notes.csv)).

For the backend step:

- Five notes have no zone in their stand-in: keys 98 and 103 on programs 49, 50 and 95, and 87 and 91 on 69.
- [ADR 0074](../../../docs/adr/0074-the-music-synth-is-our-driver-on-oplon.md) calls the SoundFont option a synth "on the General MIDI copy"; the amendment that comes with the backend corrects it, since the numbers read as MT-32 presets ([`xmidi.md` § 3.5](../../../research/formats/audio/xmidi.md#35-program-numbers)).
- A hosted bank carries FluidR3_GM's MIT notice.

The bank and the source SoundFont are not in the repository.
The source is Ubuntu's `fluid-soundfont-gm` package (`apt-get download`, then `dpkg-deb -x`); the journal pins its version and hashes.
