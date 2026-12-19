# Journal: distilling `quality-gate.md`

The dated observations and investigation narrative of [`quality-gate.md`](../../../docs/quality-gate.md) as of commit `a12d311`, moved here verbatim when the page was distilled; only relative link paths changed.
An entry quotes the whole paragraph or list a dated sentence sat in, so some text also stands, undated, on the page.

## 2026-11-09: PermissionError on the Windows Dev Drive

From A PermissionError on Windows, as it stood at `a12d311` ([#260](https://github.com/neilsh/stunt-reel/issues/260), [#357](https://github.com/neilsh/stunt-reel/issues/357)):

On this machine's Dev Drive (`E:`, ReFS), the gate now and then fails a Python test with `PermissionError: [Errno 13] Permission denied` or `[WinError 5] Access is denied` on a file the test does not hold, and a rerun passes.
The test does not matter: it has been a tracked file untouched for an hour (`manifests/all/*.toml`, `python/scripts/*.py`), a file or directory under the pytest basetemp, or a scratch repository's `.git/config` read just after `git config` wrote it.
A plain `git switch -c` outside pytest was once refused the checkout's `.git/config` the same way.
Session transcripts hold 43 such minutes between 2026-10-29 and 2026-11-09, across many worktrees, under both `mise run check` and `mise run regate` (`[Bounded Observation]`).

What holds the file is not yet named.
Ruled out: `regate`'s checkout racing the tests (git finishes the checkout before the gate starts, no `post-checkout` hook runs, and the plain gate fails the same way), the basetemp pruning in `tests/pytest_helpers.py` (before the age guard, it kept the three runs with the newest UTC-stamped names, so it could delete a live run only if four or more later runs started in the same checkout while it ran, and one gate starts two; and the sampled tracked files have one link each), a gate in another worktree (none was running at the 2026-11-09 failures), a sandbox ACL (the worktree carries only inherited ACEs, and the token no restricted SID), the search indexer (Windows Search returned no indexed items under `E:` when queried on 2026-11-09), and ReFS keeping a deleted file's name (on the Dev Drive, a file deleted while another handle had it open with `FILE_SHARE_DELETE` lost its name at once, as on NTFS).
It did not recur on demand: 4 full gates, 9 `regate` gates and 4 pairs of concurrent pytest runs passed while a watcher polled 282 files for a refused open, and in another worktree 6 full gates and 9 concurrent `test-py` plus `test-py-docs` runs passed too.
Defender's operational log shows nothing at either failure, but its exclusions and scan activity need admin to read, so a scanner holding a file is neither confirmed nor ruled out.
Windows Security Center lists no antivirus besides Defender, but it does not list every filter driver, such as backup or sync software.

**Lives in** [`quality-gate.md`](../../../docs/quality-gate.md#a-permissionerror-on-windows) A PermissionError on Windows.

## 2026-11-21: the basetemp pruning defect fixed

From A PermissionError on Windows, as it stood at `a12d311` ([#879](https://github.com/neilsh/stunt-reel/issues/879), closed 2026-11-21):

The pruning did have a defect of its own, now fixed.
`shutil.rmtree(ignore_errors=True)` could not delete git's read-only object files, so every run's basetemp stayed behind (102 in one worktree), and every xdist worker walked all of them again at start-up.
The prune now clears the read-only bit, and only the controller runs it.
A run given an explicit `--basetemp` no longer prunes the cache, and a basetemp whose top-level directory changed in the last 10 minutes (under xdist, a run that started then) is spared, so pruning cannot delete a live run younger than that ([#879](https://github.com/neilsh/stunt-reel/issues/879)).

**Lives in** [`quality-gate.md`](../../../docs/quality-gate.md#a-permissionerror-on-windows) A PermissionError on Windows.

## 2026-11-16: tests that failed under concurrent gates

From the section of that name, as it stood at `a12d311` ([#571](https://github.com/neilsh/stunt-reel/issues/571)):

Seven Python tests failed now and then while two or three gates ran at once on this machine, and passed when rerun alone ([#571](https://github.com/neilsh/stunt-reel/issues/571)).
One cause is reproduced and fixed: elapsed-time bounds in `tests/test_process_tree.py`.
With 32 busy-loop processes beside a `pytest -n auto` run of the seven modules, an interrupted child took 45.7 s to end against a 20 s bound, and a command that exits at once, given a 30 s timeout, was killed on that timeout.
Those tests now assert what a kill leaves instead of how long it took: a nonzero exit code, or a grandchild gone while its own sleep would still run.
With the kill disabled, a grandchild test that checked after the child's `with` block still passed on Windows: that block did not exit until the grandchild's own sleep ended, so the grandchild was gone by then (`[Bounded Observation]`, one run).
The test now checks before that block closes the pipe.
A test that bounds a wait does it as a deadline on a condition, long enough not to matter under load (`_GONE_WITHIN`), never as a claim about speed.

The other six did not fail again. 12 full `pytest -n auto` runs (three at once, beside 8 busy-loop processes) and three pairs of concurrent `mise run check -- --full` gates, run on 2026-11-15 and 2026-11-16, all passed.
What survives of the original failures (`[Bounded Observation]`, session transcripts):

- `test_gate_plan` (`test_changed_paths_counts_from_origin_main_past_a_stale_local_main`): `git add landed.md` exited 128 in the test's scratch repository, and its stderr was not shown.
  The `_git` helpers in `test_gate_plan.py` and `test_work_frozen.py` now quote git's stderr, so the next failure names its cause.
  A refused file, as in [A PermissionError on Windows](../../../docs/quality-gate.md#a-permissionerror-on-windows), would fit, but that is not confirmed.
- The formats catalog: no message survives from this run.
  An earlier failure (2026-10-31) was the Kaitai compiler's JVM crashing at start-up (`guarantee(name != nullptr) failed: jimage file name is null`).
- `test_tac_capture` (`test_capture_reports_windows_with_no_usable_page`), `test_target_seed` (`[ambiguous-build]`), `test_capture_run` (`test_a_stall_on_patch3_…[error0-…]`) and `test_work_frozen`: only their names survive.
  Each writes its files under its own `tmp_path` (the branch check in `test_work_frozen` also reads the repository at `REPO_ROOT`), none of the named tests has a timeout, and none failed under the CPU load of the runs above.
  `test_target_seed`'s fixtures do stamp file times from `time.time()`, some only 1 to 10 s apart.

**Lives in** [`quality-gate.md`](../../../docs/quality-gate.md#tests-that-failed-under-concurrent-gates) Tests that failed under concurrent gates.

## 2026-12-07: sharing a GPU device, and SIGILL after a cache restore

From GPU tests, as it stood at `a12d311` ([#1910](https://github.com/neilsh/stunt-reel/issues/1910)):

On Linux the tests of one process share one device and its scene pipelines (`GpuContext`, `common::shared_context`), since making the pipelines took most of opening a renderer on lavapipe; elsewhere each test opens its own device until a run on NVIDIA's Windows driver shows sharing keeps clear of the deadlock above.
One run each on a 4-vCPU cloud box (lavapipe, warm Mesa cache, one process, `--test-threads 4`) took the whole binary 71 s against 418 s on main ([#1910](https://github.com/neilsh/stunt-reel/issues/1910)).
CI's Mesa shader cache is keyed by the runner's CPU flags. `[Hypothesis]` lavapipe's entries are machine code for the CPU that saved them, and restoring another runner model's entries is why GPU shards crashed with SIGILL (exit -4) after a cache restore in three runs on 2026-12-07 (#1910).

**Lives in** [`quality-gate.md`](../../../docs/quality-gate.md#gpu-tests) GPU tests.

## 2026-12-15: gate durations and a background timeout on one host

From Gate duration and harness timeouts, as it stood at `a12d311` ([#2680](https://github.com/neilsh/stunt-reel/issues/2680)):

The figures below are dated examples from this host on 2026-12-15, as reported in [#2680](https://github.com/neilsh/stunt-reel/issues/2680) (no logs attached, and warm or cold cache status not established).
A #2668 gate passed in 571 s with `test-rust` at 571 s, and a #2669 gate passed in 386 s with `test-rust` at 385 s.
An earlier #2669 run was killed at 900 s with `test-rust` still running.
Treat these as examples from one host on one date, not as expected durations.
The CI-runner cold and warm figures above (10m40 against 4m19) are not local-Windows expectations either.
Background timeout behaviour depends on the mechanism, and neither behaviour described here applies to every harness.
A command started in the background with an explicit timeout is still terminated at that timeout: the 2026-12-15 attestation in #2680 is a background command SIGTERMed at an explicit 120 s.

**Lives in** [`quality-gate.md`](../../../docs/quality-gate.md#gate-duration-and-harness-timeouts) Gate duration and harness timeouts.
