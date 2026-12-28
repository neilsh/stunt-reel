# Audit a film's modern look

`mise run film-audit` has Ember look for broken things in a reference film's modern look, then crops each finding for a second look ([`film_audit.py`](../../python/scripts/film_audit.py)).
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
5. `classic-diff/` marks where Mode 13h differs from the capture; Ember is not asked about the classic look.

Everything goes to `build/scratch/film-audit/<film>/`, with `claims.md` listing the claims.
**The crops and marked frames hold the original game's pictures: never put them on GitHub** ([`NOTICE.md`](../../NOTICE.md)).

File a fault as the [issue tracker rules](../agents/issue-tracker.md) say.

## What it misses

Ember does not see the original while it looks, so a fault that shows only beside the original can be missed.
Two runs over the same frames can report different claims.
In trials on `bomb` at `27e5cf6`, which had three known modern-look faults, it found the floating explosion, found the road seams in one of two runs, and missed the bloom on the police car (`[Bounded Observation]`, 2026-12-27, one film).

## A crash on lavapipe

On a cloud machine whose CPU reports AVX-512 without FP16, a `--look modern` render on lavapipe has stopped with an illegal instruction (`vcvtph2psx`).
Set `GALLIUM_OVERRIDE_CPU_CAPS=avx` and run again.
