---
title: "The game's sound effects and dialogue samples have no catalogue"
started: 2026-12-21
issue: 2899
outcome: "research/formats/audio/sound-effects.md and sound-dialogue.md list every effect and dialogue item with its length and corpus cues; `mise run sound-catalogue` regenerates them; the corpus type-1 chunks are the unpatched build's own encoding of 40 effects."
---

# The game's sound effects and dialogue samples have no catalogue

[#2899](https://github.com/neilsh/stunt-reel/issues/2899) asks for a catalogue of the effect and dialogue samples: name, type, length, loudness, a category and plain description, which films cue each, and the corpus chunks no shipped item matches.
Neil added: label from the game's own text where it has any, use an opencode Ember session to analyse the raw audio where that helps, and record every sample's duration.

- [`journal.md`](journal.md): the run, with every figure the two pages quote.
- [`sounds.csv`](sounds.csv): the `mise run sound-catalogue` inventory with the corpus columns.
- [`features.csv`](features.csv), [`features.py`](features.py), [`ember-brief.md`](ember-brief.md): the waveform features, the script an Ember session wrote from the brief, and the brief; [`bursts.py`](bursts.py) counts the envelope peaks of the gun sounds.
