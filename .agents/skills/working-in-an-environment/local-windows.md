# Environment: local-windows

Part of the [`working-in-an-environment`](SKILL.md) skill.

The owner's Windows machine, the primary checkout and its worktrees.
Work labelled `env:local-only` ([`triage-labels.md`](../../../docs/agents/triage-labels.md#environment-roles)) is done here.

- **Has:** an RTX 4070 GPU, lavapipe beside it ([`render-on-lavapipe.md`](../../../docs/howto/render-on-lavapipe.md)), DOSBox and DOSBox-X, the full data root ([`managing-worktrees`](../managing-worktrees/SKILL.md)), Orca with dsh and Antigravity workers ([`harness.md`](../../../docs/harness.md)), the owner's `wrangler login`, and a `gh` that speaks GraphQL and `--attach` (under Codex, a `connectex … forbidden by its access permissions` error has been its sandbox: [`harness.md` § Codex](../../../docs/harness.md#codex)).
- **Lavapipe pins:** the local llvmpipe (Mesa 25.2.8, `llvmpipe (LLVM 21.1.7, 256 bits)`) is not the adapter `expected/lavapipe.toml` pins (`LLVM 20.1.2`, measured in the cloud), so `mise run parity` reports `not comparable: other adapter`.
  Repin `lavapipe` from the canonical lavapipe under WSL ([`render-on-lavapipe.md` § 5](../../../docs/howto/render-on-lavapipe.md#5-render-the-canonical-lavapipe-under-wsl)), which draws the pinned adapter's pixels on this machine; no PR repins `gpu`, which only the class agreement batch writes ([ADR 0055](../../../docs/adr/0055-fidelity-pins-on-lavapipe-and-agreement-is-measured-apart.md)).
- **Shell:** Windows PowerShell 5.1 under every harness: its quoting, encoding and chaining rules are in [`harness/powershell.md`](../../../docs/harness/powershell.md).
- **Remote fetch:** `git fetch` in harness shells can fail with `schannel: AcquireCredentialsHandle failed: SEC_E_NO_CREDENTIALS`, and concurrent fetches in the shared primary checkout can also fail with `error: cannot open '.git/FETCH_HEAD': Permission denied`.
  Compare local `origin/main` with the live SHA from `gh api repos/{owner}/{repo}/commits/main --jq .sha` instead, or repair the host's HTTPS credentials.
- **Python one-offs:** an editable-build failure with no usable temporary directory was traced to a Low integrity label on the primary checkout or the shared cache.
  See [`docs/windows-acl.md`](../../../docs/windows-acl.md#a-low-integrity-checkout-or-shared-cache) for the diagnosis and the owner repair.
  Until the owner has repaired it, run scratch analysis with plain `python` on a script written to `build/scratch/<name>.py`.
- **Disk:** checkouts, worktrees and the data root share one drive; check its free space with `(Get-PSDrive <letter>).Free / 1GB` and tidy with `mise run reap` ([`managing-worktrees`](../managing-worktrees/SKILL.md)).
  A session starting a batch of `env:local-only` work checks free space first and applies the thresholds and the `mise run reap` / `mise run clean` steps in [`running-unattended` § Clock and disk space](../running-unattended/loop-and-bounds.md#clock-and-disk-space).
  If under 5 GB is still free after tidying, it does not start the batch and tells the owner; the unattended run's **Shutdown** does not apply.
  A device thread that finishes its work runs `mise run reap -- --yes` from the primary checkout once its terminals are closed, so its worktrees do not pile up.
  Leftovers from runs that did not finish are caught by no scheduled reap: #2199 asked for a weekly one, and it closed without one.
