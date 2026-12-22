---
title: "Confirm sound effect descriptions by ear"
started: 2026-12-22
issue: 2907
outcome: "189 effect rows of sound-labels.toml carry `heard = \"confirmed\"`, every effect row with a note but the two 1 ms Silence items; 9 categories changed."
---

# Confirm sound effect descriptions by ear

[#2907](https://github.com/neilsh/stunt-reel/issues/2907) asks for the category and waveform description of each sound effect to be checked by ear, since [#2899](https://github.com/neilsh/stunt-reel/issues/2899) wrote them from names and a script.

- [`sound-labels.toml`](../../../research/formats/audio/sound-labels.toml) and [`sound-effects.md`](../../../research/formats/audio/sound-effects.md): what changed.
- [`journal.md`](journal.md): the run, with every figure the note quotes from it.
- [`envelope.py`](envelope.py): the loudness envelope that times the later blasts of three explosions.
- [`check_item.py`](check_item.py): compares item `0xC446` across builds, decodes it and tracks its pitch.
