# Audit a film's modern look

`mise run film-audit` has Ember look for broken things in a film's modern look, then crops each finding for a second look ([`film_audit.py`](../../python/scripts/film_audit.py)).
It needs a data root with the corpus and captures, and `opencode` with its key ([`tools/opencode/`](../../tools/opencode/headless)).
It sends frames, including crops of the original game's picture, to the opencode service.

```bash
mise run film-audit -- --film bomb --software-only
mise run film-audit -- --film bomb --ticks 3466,3477 --software-only --no-build
```

1. Ember sees our modern stills only, `--passes` times (default 2), and names each fault with a box.
2. Ember sees each box in the original capture, Mode 13h and modern, and says where the same thing shows.
3. **Haiku checks first.**
   A Haiku agent at `xhigh` effort reads every `crops/NNN.png` and answers for each claim: a modern-look fault, also in the original, or not visible.
4. The agent running the audit checks what Haiku kept, and any claim where Haiku and Ember's second look disagree, before filing.
5. `classic-diff/` marks where Mode 13h differs from the capture by more than 12 in a channel, after forgiving a one-pixel shift; Ember is not asked to find faults in the classic look.

Everything goes to `build/scratch/film-audit/<film>/`, with `claims.md` listing the claims and the open `area:render` issues (or saying it could not list them from GitHub); the next run of the film deletes it.
Without `--ticks`, `--count` ticks (default 22) are spread evenly over the capture, so a fault at one moment can fall between them.
**The crops and marked frames hold the original game's pictures: never put them on GitHub** ([`NOTICE.md`](../../NOTICE.md)).

Before filing, compare each kept claim with the open `area:render` issues in `claims.md`, and search open issues as the [issue tracker rules](../agents/issue-tracker.md) direct if `claims.md` could not list them or the fault may sit under another area.
Group claims with one likely cause into one issue, and add a comment to an open issue that matches instead of filing a second one.
File each new issue as the [issue tracker rules](../agents/issue-tracker.md) say, and set a [`priority:`](../agents/triage-labels.md#priority-roles) label on every new issue (for film-audit findings, this overrides that guide's default to leave `priority:` unset).

## A community film

`--film` also takes a community film's slug, such as `boz-city`, when the data root holds its capture ([fetch a cloud archive](fetch-a-cloud-archive.md): `corpus-community-films-all` and `captures-<slug>`).

```bash
mise run film-audit -- --film boz-city --software-only
```

## What it misses

Ember does not see the original while it looks, so a fault that shows only beside the original can be missed.
Two runs over the same frames can report different claims.
Two runs of this prompt on `bomb` at `27e5cf6`, over 22 hand-picked ticks that included those of three known faults, both found the floating explosion ([#3704](https://github.com/neilsh/stunt-reel/issues/3704)) and both missed the road seams ([#3705](https://github.com/neilsh/stunt-reel/issues/3705)) and the police-car bloom ([#3703](https://github.com/neilsh/stunt-reel/issues/3703)) (`[Bounded Observation]`, 2026-12-28, one film).
An earlier run that showed Ember the original beside ours while it looked did report the road seams.

## A crash on lavapipe

On a cloud machine whose CPU reports AVX-512 without FP16, a `--look modern` render on lavapipe has stopped with an illegal instruction (`SIGILL`), seen 2026-12-27.
Set `GALLIUM_OVERRIDE_CPU_CAPS=avx` and run again.
