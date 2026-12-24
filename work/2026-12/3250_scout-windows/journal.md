# Journal

## 2026-12-24: The scout's door windows laid on the pod

- **Question**: whether the scout `0x3E3E`'s door windows still stand out of the pod once they follow its sides.
- **Method**: modern stills, `--force-open-models --sun afternoon --software-only` at 1280x960, of `TACPREV` 2190, `LIBERTY` 6170 and `INCOMMIN` 7400, built on `1307c04` with and without the change.
  `mise run open-model-score -- --vault-only` with and without the change, on `210cfac`.
- **Result**: the wedge-shaped box at the rear door is gone in all three stills, and a thin rim in the body colour remains.
  The score totals are the same on both builds: recall 99.0% (49840/50353), actor_in_rock 3, missed_solid 4.
  The trial behind the 3.5 cm and the body-coloured rim is in the plan on [#3250](https://github.com/neilsh/stunt-reel/issues/3250).
  No Mode 13h parity run: only the open model changes.
- **Verdict**: waits for the owner's go on the pictures, recorded on the pull request.
- **Lives in**: `crates/stunt-gen/src/recipes/helicopter/scout.rs`.

`TACPREV` tick 2190, before on the left and after on the right:

![TACPREV tick 2190, the scout's door windows before and after](images/tacprev-2190-windows.png)
