---
title: "Confirm sound effect descriptions by ear"
started: 2026-12-22
issue: 2907
outcome: ""
---

# Confirm sound effect descriptions by ear

[#2907](https://github.com/neilsh/stunt-reel/issues/2907) asks for the category and waveform description of each sound effect to be checked by ear, since [#2899](https://github.com/neilsh/stunt-reel/issues/2899) wrote them from names and a script.

- [`sound-labels.toml`](../../../research/formats/audio/sound-labels.toml) and [`sound-effects.md`](../../../research/formats/audio/sound-effects.md): what changed.
- [`journal.md`](journal.md): the run, with every figure the note quotes from it.
- [`envelope.py`](envelope.py): the loudness envelope that times the later blasts of three explosions and tests eleven other notes.
- [`check_item.py`](check_item.py): compares item `0xC446` across builds, decodes it and tracks its pitch.

## Handoff

87 of the 189 rows are `heard = "confirmed"`; 102 are `unsure` and wait for someone to listen: `rg 'heard = "unsure"' research/formats/audio/sound-labels.toml` lists them.
Write their previews with `mise run sound-catalogue -- --game <game> --wav-dir build/sound-wav --only <ids>`, set each right row to `confirmed` (correct a wrong one first), then run `mise run sound-catalogue -- --pages`.
