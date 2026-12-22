---
title: "The music driver, its DRIVER files and a song's lifecycle are undocumented"
started: 2026-12-21
issue: 2897
outcome: "Recorded how PLAYONE picks and loads its music driver, the gates' writers, a song's start, end, loop and stop, the DRIVER*.BIN layout and the 120 Hz interval, in sound.md and the new music-driver.md (PR for #2897)."
---

# The music driver, its DRIVER files and a song's lifecycle are undocumented

A static read of both `PLAYONE.EXE` builds, `MAKEONE.EXE`'s device table and the three `DRIVER*.BIN` files: [`journal.md`](journal.md).
Recorded in [`sound.md`](../../../research/playone-exe/sound.md) (devices, gates, a song's life, timing), the new [`music-driver.md`](../../../research/formats/audio/music-driver.md) (the driver files), [`xmidi.md`](../../../research/formats/audio/xmidi.md) and [`sound-files.md`](../../../research/formats/audio/sound-files.md) (which device reads which music copy), and the memory maps.

For #2894: a song plays once and stops at its end; a cue with bit `0x80` restarts it each time it ends; any music cue, or any cue on its slot, stops it; a film-speed change stops it; its volume is `((arg1 & 0x0F) + 1) * 100 >> 4` percent (6, 31, 56 or 81 in the corpus films); intervals are 1/120 s; the AdLib card gets only `VDATA.BIN`'s bank 0 and rhythm patches 35-75.

Left open: the PC-speaker path (#2898), who writes `GAME.VAR`'s sound byte, the driver functions the player never calls (`music-driver.md` § 4).
