# Validate Kache 2.6.1 on the Windows Dev Drive

## Scope

Evaluate an opt-in Orca pilot for fresh ReFS worktrees using repo target seeding, Kache 2.6.1, `CARGO_INCREMENTAL=0`, and `KACHE_CACHE_EXECUTABLES=1`.
Keep repo seeding as the default during validation.
The [benchmark journal](../../2026-12/kache-2-6-1-dev-drive/journal.md) and [full-gate measurements](../../2026-12/kache-2-6-1-dev-drive/gate-validation.csv) are the starting evidence.

## 1. Validate the full gate on Orca

- Create fresh control and candidate worktrees at the same revision on the normal-integrity ReFS parent.
  Record the revision, toolchain, volume, and parent and checkout integrity labels.
  Stop on an inherited Low label and use the documented owner repair or the known-good Orca parent.
- Build a matching donor for each arm.
  Use the ordinary repo seed for the control and the candidate settings for both the candidate donor and its recipients.
  Add a repo-seeded arm with `CARGO_INCREMENTAL=0` and Kache disabled to isolate the effect of disabling incremental compilation.
  Explicitly seed each recipient from its named donor and verify the selected donor before running the gate.
  Use a fresh Kache store and runtime for this investigation, and give each checkout its own Cargo target directories.
- Run `mise run check -- --full` in each seeded recipient with `STUNT_GPU_PART` unset.
  Capture per-lane outcomes and confirm the GPU binary ran.
  If the GPU watchdog fires, record the named test and reproduce it with `mise run test-gpu` in each arm.
  If the Python process-tree test times out, rerun it in isolation and record both outcomes.
- Measure donor fill, seed time, first gate by lane, a warm repeat, and two identical successive Rust edits per arm.
  Repeat the fresh-recipient comparison with the order reversed and report both pairs.
  Count unique ReFS blocks across donor, store, runtime, and recipient, and report the recipient's added blocks and store growth.
  Use the same target lanes in the whole-stack comparison and record volume free space before and after the run.
  Record a Kache hit from a real compiler invocation after Cargo marks a unit dirty.
- Compare completed gates and per-lane timings.
  Start an opt-in pilot if both setups pass the full gate, the candidate reproduces first-build and disk savings, and the edit overhead is acceptable against the measured control.

## 2. Check actual DSH permissions

- In a DSH `workspace-write` session, start with a disposable worktree-local ReFS store, daemon runtime, and temp directory.
  Verify daemon readiness, a successful Rust compile, and a confirmed hit after rebuilding into a fresh target.
  Record the first denied operation if any.
  Preserve the runnable probe with the validation record.
- If the local probe passes, test two concurrent worktrees with separate Cargo targets and a shared store and runtime only if the harness can provision those as narrowly scoped writable roots.
  Run the full gate in the intended agent configuration before offering the pilot there.
  Use the repo seed for restricted sessions where the probe or full gate fails.

## 3. Validate cleanup independently

- Keep automatic target cleanup off for the pilot and let the repo's worktree lifecycle handle target removal.
- Enable `KACHE_TARGET_LIVENESS=1` in disposable targets and capture the intended Cargo commands.
  Change a dependency and compare `kache clean --units --dry-run` with known live and stale files for the default target and the gate's nested targets.
  Repeat while one target is actively building.
- Consider automatic cleanup only after the dry run identifies the intended stale units, preserves live outputs, and accounts for the target directories it would manage.
  Track store growth separately across the pilot.

## 4. Record the decision

Record raw timings, cache hits, disk counts, permission failures, and the rollout decision in the investigation's work folder.
Document how to opt in and revert before enabling the pilot.
Reverting means disabling the candidate settings and using the existing seed prepared for the normal Cargo configuration.
Keep the Orca, DSH, and automatic cleanup decisions independent.
