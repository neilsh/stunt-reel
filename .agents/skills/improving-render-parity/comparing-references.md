# Comparing a candidate reference

Part of the [`improving-render-parity`](SKILL.md) skill.

A new capture becomes a film's reference only through a reviewed commit of `research/parity/references.toml` plus a journal entry.
To decide whether to promote one, score the current reference first and the candidate second with the same binary:

```
- [ ] 1. mise run parity -- --films <film> --no-build   (renders and scores the current reference)
- [ ] 2. Copy the stored capture to <data root>/bench/<film slug>/pinned: mise exec -- uv run python -c "import shutil; from pathlib import Path; shutil.copytree(Path(r'<data root>/captures/<film slug>/frames'), Path(r'<data root>/bench/<film slug>/pinned'))" (delete a leftover pinned first), then mise run capture-digest -- --dir <data root>/bench/<film slug>/pinned must print the row's sha256
- [ ] 3. Swap the candidate capture into the store (until #1389 adds a task): mise exec -- uv run python -c "from pathlib import Path; from stunt_reel import dataroot, parity_layout; from stunt_reel.capture_store import publish; publish(Path(r'<run>'), dataroot.data_root() / parity_layout.frames_path('<film slug>'))"
- [ ] 4. mise run capture-digest -- <film slug>   (prints the sha256 and the [film] entry to paste)
- [ ] 5. Copy research/parity/references.toml to build/scratch/references.toml, then paste the entry into the working tree's copy
- [ ] 6. mise run parity -- --films <film> --no-build   (renders and scores the candidate)
- [ ] 7. Copy build/scratch/references.toml back over research/parity/references.toml
- [ ] 8. Compare the two scored lines; promote only in a commit of its own, with the journal entry
- [ ] 9. The new sha256 makes the film's expected entries read "reference pin changed": re-measure on the promoting commit and repin `research/parity/expected/<class>.toml` (scores, its sha256 and all_sha256, and crates from git rev-parse HEAD:crates, with crates/ clean and HEAD the commit you rendered)
```

Step 2 keeps the pinned reference: step 3's `publish` removes the stored capture, so the copy is the only one left.
If step 8 rejects the candidate, publish the copy back the same way: `mise exec -- uv run python -c "from pathlib import Path; from stunt_reel import dataroot, parity_layout; from stunt_reel.capture_store import publish; publish(Path(r'<data root>/bench/<film slug>/pinned'), dataroot.data_root() / parity_layout.frames_path('<film slug>'))"`
Step 3 is a one-off until #1389 adds the capture-swap task; it runs the store's own `capture_store.publish`, the swap a `capture-ref` run uses, so step 1 scores and step 2 copies the capture it removes.
It runs before `capture-digest` because that command prints no `[film]` entry for a directory outside the store.
Restore from the copy rather than with `git checkout`, which would also discard any edit to the file that was there before step 5.
Leave out `--no-render` on the second run.
A render covers only the ticks its own capture tagged, so the `_current` tree from step 1 has no frames at the candidate's ticks.
`--no-build` is what keeps the binary the same, so the two scores differ only by the reference.

## Moving a film to another build

The capture tools refuse a build the film's row does not name, and an archive that does not hash to its `all_sha256` ([ADR 0029](../../../docs/adr/0029-references-name-each-films-builds-and-reference.md)); step 1 scores the pinned capture first, then the row changes before the archive and the capture:

```
- [ ] 1. mise run parity -- --films <film> --no-build   (scores the current reference before the row changes)
- [ ] 2. In references.toml, set the row's makeone and playone to the new build (drop reason if it no longer applies)
- [ ] 3. mise run make-all -- --film corpus/stuntisl/VAULT/<FILM>.FLM --game-root <data root>/builds/<build>
- [ ] 4. Set the row's all_sha256 to the one make-all wrote in manifests/all/<film slug>.toml
- [ ] 5. mise run capture-ref -- --film corpus/stuntisl/VAULT/<FILM>.FLM --game-root <data root>/builds/<build> --out <data root>/bench/<film slug>/recapture
- [ ] 6. Score it as a candidate: the checklist above from step 2, then re-measure the expected tables
```

Step 1 scores the pinned capture while the row still names its archive; step 5 captures beside the store because the row still pins the capture the default run would replace, and the checklist's step 2 copies that capture before step 3 swaps the new one in.
`--replace` would capture in place and lose the pinned capture instead.
If the move is rejected, also revert steps 2 and 4's row edits and rerun step 3's `make-all` on the old build before publishing the pinned copy back.
The rerun is not guaranteed to reproduce the pinned archive: `git diff --exit-code manifests/all/<film slug>.toml` must then show no change, since the manifest carries `all_sha256`; if it does, `git restore` the manifest and say so in the journal.

`CTRY` and `INTRO` are rebuilt from `corpus/stuntisl/VAULT`, whose films are byte-identical to the demo's and have no sibling `.ALL`.
From `corpus/stisldem/VAULT` the demo's own `.ALL` is played instead.
