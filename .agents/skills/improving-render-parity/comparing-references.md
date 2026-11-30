# Comparing a candidate reference

Part of the [`improving-render-parity`](SKILL.md) skill.

A new capture becomes a film's reference only through a reviewed commit of `research/parity/references.toml` plus a journal entry.
To decide whether to promote one, score the current reference first and the candidate second with the same binary:

```
- [ ] 1. mise run parity -- --films <film> --no-build   (renders and scores the current reference)
- [ ] 2. Swap the candidate capture into the store: mise exec -- uv run python -c "from pathlib import Path; from stunt_reel.capture_store import publish; publish(Path('<run>'), Path('<data root>/captures/<film slug>/frames'))"
- [ ] 3. mise run capture-digest -- <slug>   (prints the sha256 and the [film] entry to paste)
- [ ] 4. Copy research/parity/references.toml to build/scratch/references.toml, then paste the entry into the working tree's copy
- [ ] 5. mise run parity -- --films <film> --no-build   (renders and scores the candidate)
- [ ] 6. Copy build/scratch/references.toml back over research/parity/references.toml
- [ ] 7. Compare the two scored lines; promote only in a commit of its own, with the journal entry
- [ ] 8. The new sha256 makes the film's expected entries read "reference pin changed": re-measure on the promoting commit and repin `research/parity/expected/<class>.toml` (scores, its sha256 and all_sha256, and crates from git rev-parse HEAD:crates, with crates/ clean and HEAD the commit you rendered)
```

Step 2 runs the store's own `capture_store.publish`, the swap a `capture-ref` run uses: it replaces the stored capture and removes the capture step 1 scored, so that score comes first.
It runs before `capture-digest` because that command prints no `[film]` entry for a directory outside the store.
`--replace` captures in place and loses the old reference, so the current-reference score has to come before it too.
Restore from the copy rather than with `git checkout`, which would also discard any edit to the file that was there before step 4.
Leave out `--no-render` on the second run.
A render covers only the ticks its own capture tagged, so the `_current` tree from step 1 has no frames at the candidate's ticks.
`--no-build` is what keeps the binary the same, so the two scores differ only by the reference.

## Moving a film to another build

The capture tools refuse a build the film's row does not name, and an archive that does not hash to its `all_sha256` ([ADR 0029](../../../docs/adr/0029-references-name-each-films-builds-and-reference.md)), so the row changes first:

```
- [ ] 1. In references.toml, set the row's makeone and playone to the new build (drop reason if it no longer applies)
- [ ] 2. mise run make-all -- --film corpus/stuntisl/VAULT/<FILM>.FLM --game-root <data root>/builds/<build>
- [ ] 3. Set the row's all_sha256 to the one make-all wrote in manifests/all/<slug>.toml
- [ ] 4. mise run capture-ref -- --film corpus/stuntisl/VAULT/<FILM>.FLM --game-root <data root>/builds/<build> --out <data root>/bench/<film slug>/recapture
- [ ] 5. Score it as a candidate: the checklist above from step 1, then re-measure the expected tables
```

Step 4 captures beside the store, because the row still pins the capture the default run would replace; the checklist's step 2 swaps it in after step 1 has scored it, and `--replace` would capture in place and lose that capture instead.

`CTRY` and `INTRO` are rebuilt from `corpus/stuntisl/VAULT`, whose films are byte-identical to the demo's and have no sibling `.ALL`.
From `corpus/stisldem/VAULT` the demo's own `.ALL` is played instead.
