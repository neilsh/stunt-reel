# opencode headless

How a cloud session runs [opencode](https://github.com/anomalyco/opencode) without a terminal, on OpenCode Go models, the way the `/delegate-to-deepseek` skill runs dsh; which OpenCode Go model suits which work is in [`models.md`](models.md#notes).

Observed in a cloud container on 2026-12-18 with opencode 1.19.6: the install, catalogue, config merge and flags with `opencode.ai` still denied, then with it allowed and the key saved, completed turns, the 401 failure and `setup.sh --live` (`live run ok resume=yes`).
Rechecked the same day after the move to opencode 2.6.3: the install and smoke, the catalogue (Ember and Flash listed), `setup.sh --live` (`live run ok resume=yes`), an Ember turn, a default Flash turn, a `claude-haiku-5-5#high` turn, `webfetch` still denied, and exit status 1 for an unknown model; the config-merge order, the key injection and the 401 failure below are the 1.19.6 observations.
The pin moved to opencode `2.7.0` on 2026-12-30; local `opencode v2.7.0 models` and T3's `opencode.json` cache list `opencode-go/muse-ember-1.1`, `opencode-go/subq-savant-1.5` (untested) and `opencode-go/deepseek-v4.1-flash`, and do not list `opencode-go/claude-haiku-5-5` (cloud smoke recheck pending).

## Install and pin

[`tools/opencode/package.json`](../../tools/opencode/package.json) pins the `@opencode/cli-linux-x64` binary package exactly, and its `package-lock.json` records the tarball's integrity.
[`tools/opencode/setup.sh`](../../tools/opencode/setup.sh) `--install` runs `npm ci --ignore-scripts` into `/opt/opencode` under `/opt/opencode.lock` and links the binary to `/usr/local/bin/opencode`.
The cloud setup starts it in the background (log `/tmp/opencode-setup.log`), and the `cloud-session-start` hook appends its `[opencode-setup]` state to its line.
`bash tools/opencode/setup.sh --smoke` prints that state on demand: `opencode <version> ready`, `still installing`, or why it is unavailable.

It skips the `@opencode/cli` wrapper package (opencode 2.x; `opencode-ai` stays at 1.x): its postinstall picks a platform build (AVX2, baseline or musl) and copies it into place, and its optional dependencies list twelve builds, the Linux x64 one about 270 MB.
Both it and `opencode-ai` are published by GitHub Actions (npm trusted publishing) under the same maintainer, `thdxr`; the `@opencode/cli` packages also name `anomalyco/opencode` as their repository and carry its provenance.
The pinned build needs an AVX2 CPU; the smoke says so when it lacks one.
To move the pin, change the version in `package.json` and run `npm install --package-lock-only --ignore-scripts` in `tools/opencode/`.

## Network and key

opencode sends OpenCode Go requests to `opencode.ai` (`/inference/go/...`), so that host must be allowed in the cloud environment, with the OpenCode Go key saved for it as a network secret.
The proxy injects the saved key on both the DeepSeek route (`/inference/go/openai/v1/chat/completions`) and the Anthropic-style Claude route (`/inference/go/anthropic/v1/messages`, answered `claude-haiku-5-5` to a direct request), so one secret entry suffices (the inference docs name `Authorization: Bearer`; the injected header itself is not visible from the container), and an invalid key fails as HTTP 401 `Invalid credential` with an `x-proxy-error: upstream auth failed` header.
A key corrected during a session applied to the next request there (a 401 run, then a passing run in the same container), so no new session was needed.
The wrapper sets a placeholder `OPENCODE_API_KEY` in a cloud session only to make the `opencode-go` provider appear.
Outside the cloud, export the real key, or sign in once with `opencode auth login`.

The model catalogue comes from `models.dev`, which the cloud network denies; the wrapper sets `OPENCODE_DISABLE_MODELS_FETCH=1`, and the pinned binary's own catalogue already lists the `opencode-go/*` models (`opencode models`, with `OPENCODE_API_KEY` set; 2.x takes no provider argument).

## Running a turn

[`tools/opencode/headless`](../../tools/opencode/headless) runs one turn in the current directory and writes JSON events, one per line, to stdout:

```bash
tools/opencode/headless "Create ok.txt containing: ready"
tools/opencode/headless - < /tmp/task.md                      # prompt from stdin
tools/opencode/headless -m opencode-go/deepseek-v4.1-flash#high "Review the diff"
tools/opencode/headless -s ses_... "Fix only: the failing test. Then finish with the STATUS line."
```

It applies [`headless.json`](../../tools/opencode/headless.json) through `OPENCODE_CONFIG_CONTENT`, which opencode merges after a project `opencode.json` (`OPENCODE_CONFIG` merges before it, so a project config setting `webfetch: allow` would beat it under `--auto`), and it writes no file, so a local Orca setup is unaffected.
That config sets the default model `opencode-go/deepseek-v4.1-flash`, no sharing, no self-update, and denies `webfetch` and `websearch`.
A variant (reasoning effort) goes after the model id, as in `-m opencode-go/muse-ember-1.1#medium`; opencode 2.x has no `--variant` flag.
`--auto` approves every other permission prompt, which `opencode run` otherwise leaves waiting.
`--standalone` runs the turn on a private server rather than opencode 2.x's shared background service, and no opencode process remained after the 2026-12-18 turns.

Every event carries `sessionID`; pass it to `-s` to resume the session.
The exit status is 1 after an `error` event, such as a refused connection (the 401 run's status was not recorded); 0 for a completed turn is observed with `opencode-go/deepseek-v4.1-flash` and `opencode-go/claude-haiku-5-5` (on 2.6.3).

`bash tools/opencode/setup.sh --live` is the end-to-end check: in a scratch repository a first turn writes `ok.txt` and a resumed turn appends to it, printing `live run ok resume=yes|no` or the last events on failure.

## Delegating

Delegate as the `/delegate-to-deepseek` skill does, with the wrapper in place of `dsh headless` (`-m opencode-go/muse-ember-1.1#medium` for `light` work, the default Flash otherwise; routing in [`harness.md`](../harness.md#policy-any-agent)): one spec per step with an exact file list, a worktree per task, `STATUS:` as the last line, and review before anything merges.
Run it in the task's worktree with `timeout -k 10 900`, and save stdout as the task's events file.

A gate run delegates the same way, so the lead reads a report instead of the log: the brief says to run `mise run check`, fix only lint, format, link and test-code failures that keep behaviour, re-run the failed step, and report one `PASS`/`FAIL` line per step and one line per fix.
Give it `timeout -k 10 2700`: a cold-cache session, with its re-runs, took 28 minutes ([the trial](models.md#notes)).
Run one gate at a time on a 16 GB container, where two concurrent full gates ran out of memory on 2026-12-18.
opencode's `light` or `medium` model may run it ([the trial](models.md#notes): one commit, lint failures only).
