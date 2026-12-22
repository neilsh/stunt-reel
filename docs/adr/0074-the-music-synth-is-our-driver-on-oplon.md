# The music synth is our own AdLib driver on the oplon chip emulator

## Status

Accepted 2026-12-21 ([#2894](https://github.com/neilsh/stunt-reel/issues/2894), Neil's decisions on the [revised plan](https://github.com/neilsh/stunt-reel/issues/2894#issuecomment-7928682998)).

## Context

Films cue XMIDI songs that neither player plays.
The original plays them on an AdLib card through `DRIVER3.BIN` with the game's own instruments, `VDATA.BIN`.
The web player and the native window must sound the same, from one Rust path, with nothing new to host and no game byte committed (`[I7]`).

## Decision

* **A pure crate, `crates/stunt-audio`, holds our version of the driver** and hands out PCM.
  It reads no file and opens no device, and it is not part of `stunt-core`, which takes no emulator (`[I7]`).
* **It emulates the chip with [`oplon`](https://crates.io/crates/oplon) 1.0**, an MIT, `no_std`, integer-only OPL2/OPL3 core, so a song renders the same on every target.
  `sha2` is its test dependency, to pin a rendering.
* **The native window will play the PCM through [`cpal`](https://crates.io/crates/cpal)**, a `stunt-cli` dependency to be added behind an `audio` feature (on by default) with the window's sound (#2921).

The driver is checked against the original by its OPL2 register writes, run from the game folder outside the build: the emulator that runs it (`unicorn`) is GPL-2.0, so it is never a dependency.

## Considered options

* **A SoundFont synth on the General MIDI copy.**
  Sounds like a modern instrument set, not the game's, and needs a bank to host; it is a possible later switch (#2923).
* **Run `DRIVER3.BIN` in an emulator at play time.**
  Exact, but ships an x86 emulator and needs the driver file, which the kit does not include.
* **Nuked-OPL3 or DOSBox's `dbopl`.**
  Long-established cores, but LGPL or GPL.

## Consequences

* A change to the driver's behaviour is checked by comparing register writes, not by ear.
* `oplon` is young and has one maintainer; the chip is a small register interface, so another core can replace it.

## Amendment 2026-12-22: the SoundFont switch is dropped

After hearing AdLib renders beside sampled ones, Neil chose not to ship sampled music, and #2923 is closed.
The option above names the General MIDI copy; the songs' program numbers read as MT-32 presets instead ([`xmidi.md` § 3.5](../../research/formats/audio/xmidi.md#35-program-numbers)).
