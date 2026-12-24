# The web player can fly a film's plane

## Status

Accepted 2026-12-24 ([#2499](https://github.com/neilsh/stunt-reel/issues/2499)), by the owner's choice that day to build the full first phase.
Amends [`docs/SPEC.md`](../SPEC.md) § 1.1 and § 2.1, which excluded all interactive flight.

## Context

The scope left out `STUNT.EXE`, the game's flight simulator, and with it anything a viewer could steer.
A viewer can already move the camera round a film's plane; the next step asked for is to take the plane over.
That needs a flight model and an input loop, but not the game's: a small arcade model is enough to be fun, and the game's own model is neither documented by this project nor ours to copy.

## Decision

* The web player may pause a film's own choreography for one aircraft and let the viewer fly it, in the film's world, while the other actors go on playing the film.
* The flight model is our own.
  Its equations and numbers are chosen by flying it, and may be checked against the poses in films.
  Nothing comes from `STUNT.EXE`: no code, no constant or table (the flight blocks of `PLANES.RES` among them), no cockpit art.
* The model is pure: it does no input or output, reads no clock, and steps once per 50 Hz film tick (`[I4]`), so the same inputs give the same flight.
* A flight changes only the frame that is drawn.
  The film's timeline stays the one source of the film's records, and nothing flown is written to it or to a file.
* Playback, export, scoring and the command-line player are unchanged, and the parity loop never draws a flown frame.
* The controls are plain HTML on the player page.
* This admits one phase: take over, fly, crash, start again, go back to the film.
  Each of these needs its own decision: recording a flight as a `.FLM`, handling per aircraft, a cockpit view or instruments, collision with props, and stunts with rules or a score.
  Reimplementing `STUNT.EXE` stays out of scope.

## Consequences

* § 2.1 now excludes the game's simulator, not all interaction.
* The scene gains a way to draw one actor somewhere other than where the film puts it, which only the web player uses.
* All planes fly alike apart from their speed, which is taken from the film; how they flew in the game is not claimed.

## Considered options

* **Playback only.** It keeps the scope small; the owner chose it on 2026-12-16 and replaced it with this decision.
* **One ADR for every phase.** The later phases have open questions that flying the first will answer, so approving them now would settle nothing.
* **An existing flight library.** Of the Rust ones surveyed in December 2026, most have no licence or are under the GPL or LGPL.
  `aerso` is MIT, but dormant, and it integrates forces a caller must supply, so the handling would still be ours to invent.
* **Reimplement the game's flight model.** It is a research project of its own, and its data cannot be distributed.
