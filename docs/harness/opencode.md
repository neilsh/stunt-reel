# opencode headless

How a cloud session runs [opencode](https://github.com/anomalyco/opencode) without a terminal, on OpenCode Go models, the way the `/delegate-to-deepseek` skill runs dsh; which OpenCode Go model suits which work is in [`models.md`](models.md#notes).

Observed in a cloud container on 2026-12-18 with opencode 1.19.6.

## Install and pin

[`tools/opencode/package.json`](../../tools/opencode/package.json) pins the `opencode-linux-x64` binary package exactly, and its `package-lock.json` records the tarball's integrity.
[`tools/opencode/setup.sh`](../../tools/opencode/setup.sh) `--install` runs `npm ci --ignore-scripts` into `/opt/opencode` under `/opt/opencode.lock` and links the binary to `/usr/local/bin/opencode`.
The cloud setup starts it in the background (log `/tmp/opencode-setup.log`), and the `cloud-session-start` hook appends its `[opencode-setup]` state to its line.
`bash tools/opencode/setup.sh --smoke` prints that state on demand: `opencode <version> ready`, `still installing`, or why it is unavailable.

It skips the `opencode-ai` wrapper package: its postinstall only copies a platform build into place, and its optional dependencies fetch four builds of about 200 MB each.
The pinned build needs an AVX2 CPU; the smoke says so when it lacks one.
To move the pin, change the version in `package.json` and run `npm install --package-lock-only --ignore-scripts` in `tools/opencode/`.

## Network and key

opencode sends OpenCode Go requests to `opencode.ai` (`/inference/go/...`), so that host must be allowed in the cloud environment, with the OpenCode Go key saved for it as a network secret.
The proxy then injects the key, and the wrapper sets a placeholder `OPENCODE_API_KEY` in a cloud session only to make the `opencode-go` provider appear.
Outside the cloud, export the real key, or sign in once with `opencode auth login`.

The model catalogue comes from `models.dev`, which the cloud network denies; the wrapper sets `OPENCODE_DISABLE_MODELS_FETCH=1`, and the pinned binary's own catalogue already lists the `opencode-go/*` models (`opencode models opencode-go`).

## Running a turn

[`tools/opencode/headless`](../../tools/opencode/headless) runs one turn in the current directory and writes JSON events, one per line, to stdout:

```bash
tools/opencode/headless "Create ok.txt containing: ready"
tools/opencode/headless - < /tmp/task.md                      # prompt from stdin
tools/opencode/headless -m opencode-go/claude-haiku-5-5 --variant high "Review the diff"
tools/opencode/headless -s ses_... "Fix only: the failing test. Then finish with the STATUS line."
```

It loads [`headless.json`](../../tools/opencode/headless.json) through `OPENCODE_CONFIG`, on top of any project config, so a local Orca setup is unaffected.
That config sets the default model `opencode-go/deepseek-v4.1-flash`, no sharing, no self-update, and denies `webfetch` and `websearch`.
`--auto` approves every other permission prompt, which `opencode run` otherwise leaves waiting.

Every event carries `sessionID`; pass it to `-s` to resume, which keeps the provider's prompt cache.
The exit status is 0 when the turn completed and 1 after an `error` event, such as a refused connection.

`bash tools/opencode/setup.sh --live` is the end-to-end check: in a scratch repository a first turn writes `ok.txt` and a resumed turn appends to it, printing `live run ok resume=yes|no` or the last events on failure.

## Delegating

Delegate as the `/delegate-to-deepseek` skill does, with the wrapper in place of `dsh headless`: one spec per step with an exact file list, a worktree per task, `STATUS:` as the last line, and review before anything merges.
Run it in the task's worktree with `timeout -k 10 900`, and save stdout as the task's events file.
