---
name: improving-render-parity
description: Runs stunt-reel's render-vs-PLAYONE parity loop (capture, render, score, probe, candidate sweep, record findings) in few turns with small output. Use for any parity, fidelity, SSIM or IoU, capture-ref, probe or candidate-sweep work on a reference film (`research/parity/references.toml`), and for the comparison picture a rendering PR carries.
---

# Improving render parity

The loop's commands are [`docs/howto/score-a-render-change.md`](../../../docs/howto/score-a-render-change.md); the probes still live in `probes.md` until they move to `docs/howto/`; sweeps: [`judge-a-candidate-against-a-baseline.md`](../../../docs/howto/judge-a-candidate-against-a-baseline.md).
A lavapipe (software) render sets `VK_DRIVER_FILES` to the lavapipe ICD alone and passes `--software-only` ([`render-on-lavapipe.md`](../../../docs/howto/render-on-lavapipe.md)); confirm the `adapter` in the report or `render.json` is llvmpipe, not WARP or a GPU.
This skill says which to read and how to run the loop cheaply.
Read only the section you need:

- **Where the loss is** (capture, render, score, compare): [`research/parity/measurement/method.md`](../../../research/parity/measurement/method.md) section 1.
- **What is wrong** (crop, shift, actor IoU, where one palette index lies, candidate sweeps, timing retime, two captures, environment pitfalls): [`research/parity/measurement/probes.md`](../../../research/parity/measurement/probes.md).
- **What was already tried**, dead ends included: read the **Ruled out** section of the note for the residual ([`attribution.md`](../../../research/parity/surveys/attribution.md), [`framing-and-actors.md`](../../../research/parity/drawing/framing-and-actors.md) or [`film-segments.md`](../../../research/parity/film-scenes/film-segments.md)), then search the journal entries with `rg <term> work/`.
  Do this before starting a hypothesis.

## Workflow

Read [`loop-rules.md`](loop-rules.md) first: one goal, at most four rounds, and the adoption rule step 6 applies.
Copy this checklist into your task list and tick items off:

```
- [ ] 1. Baseline: mise run parity (per film, its score line and its expected line)
- [ ] 2. Read the residual note's Ruled out, then rg <term> work/, for prior attempts at this hypothesis
- [ ] 3. If no renderer-only lever fits, read the PLAYONE rule this round tests and write it into its playone-exe note
- [ ] 4. If the defect shows on a run of frames, quote the sweep's --track and --target <film>:<lo>-<hi> flags in the journal entry before it runs
- [ ] 5. One hypothesis class: all variants in one sweep (--track, --record <work folder>, --topic, step 4's --target flags, --images), or retime for timing
- [ ] 6. Apply the adoption rule: the sweep's winner line gives the verdict
- [ ] 7. Commit the sweep's figures file (sweeps/<topic>.toml) and pictures with the journal entry that links them; without pictures, crop the winner and worst mover
- [ ] 8. Record outcomes, run mise run check, commit (body says why: [AGENTS.md § Committing](../../../AGENTS.md#committing)), write the handoff
```

If step 6 rejects the change, record the negative and end the round; do not chain a second hypothesis class onto a failed sweep.

## Files beside this skill

Read each at its step:

- [`cost-rules.md`](cost-rules.md): before the first render or sweep of a session.
- [`comparing-references.md`](comparing-references.md): deciding whether to promote a new capture to reference.
- [`error-readout.md`](error-readout.md): after a batch of render PRs, on every film, against the committed baseline; in an unattended run, it runs at a Shutdown where `mise run queue` prints `agreement batch due` and the run merged render PRs or the standing `Error readout due` issue is open, and a Shutdown that merged render PRs while no batch is due records them there instead ([`loop-and-bounds.md`](../running-unattended/loop-and-bounds.md#shutdown)).
- [`pr-evidence.md`](pr-evidence.md): opening a PR that changes rendered output.

## Finishing an item

Write a [journal entry](../../../work/README.md#journal-entries) for every attempt, adopted or not, in the item's work folder (`mise run work -- new <slug> --issue N`, or its existing folder), and put the finding in the note that owns the residual.
Adopting a change repins `research/parity/expected/lavapipe.toml` on the canonical lavapipe; never `gpu.toml` ([`loop-rules.md`](loop-rules.md#after-adopting)).
End the session after the handoff; start the next hypothesis in a fresh session.
