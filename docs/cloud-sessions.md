# Cloud sessions

A Claude Code cloud session has no data root.
Its SessionStart hook fetches five archives from the private R2 bucket `stunt-reel-internal-assets`, each pinned by key and sha256 in [`manifests/cloud-assets.toml`](../manifests/cloud-assets.toml) ([ADR 0039](adr/0039-cloud-sessions-fetch-pinned-game-archives.md)).

## The read token

In the Cloudflare dashboard, R2, Manage API tokens, create an API token with **Object Read only** permission on `stunt-reel-internal-assets` alone, and keep its Access Key ID, Secret Access Key and the account id.
`fetch` signs S3 requests to `<account_id>.r2.cloudflarestorage.com` with that pair (`curl --aws-sigv4`, the pair on standard input, never on argv).

## The cloud environment

In claude.ai, the cloud environment for this repo is `stunt-reel-cloud`:

- **Environment variables:** `R2_ACCOUNT_ID`, not a secret; `R2_ACCESS_KEY_ID` and `R2_SECRET_ACCESS_KEY`, the token's key pair; and `STUNT_DATA_ROOT`, an absolute path outside the checkout and outside `/root`, such as `/home/user/stunt-reel.data` ([Running the emulator](#running-the-emulator)).
  Anyone who uses the environment, and anything in a session, can read the key pair; it reads only the one bucket.
  Also `MISE_AUTO_INSTALL=false` and `MISE_USE_VERSIONS_HOST=false`, as CI sets them: otherwise the first `mise run` in a session installs every tool `mise.toml` declares, compiling the cargo ones from source.
- **Network access:** the default trusted list, plus `<account_id>.r2.cloudflarestorage.com`, and `gitlab.freedesktop.org` for reading Mesa's source and issues when a render differs on lavapipe ([#265](https://github.com/neilsh/stunt-reel/issues/265)); a cloud session reached it on 2026-11-18 (HTTP 200 for a raw file on Mesa's `main`; the source archive's URL is in [Building Mesa](howto/build-mesa-in-a-cloud-session.md)).
  The cloud setup downloads from GitHub releases, `static.rust-lang.org`, PyPI and the Ubuntu mirror, all on the list.
- **Network secrets:** none on the R2 host.
  The proxy's AWS SigV4 secret signs for hosts under `amazonaws.com` alone, and while one is set it answers every request to the R2 host with a 502 (`injection failed (...): the hostname is not under amazonaws.com`, 2026-11-07).
- **Setup script:** the bootstrap below, which runs the repo's cloud setup.

## The cloud setup

The setup script is the claude.ai field; the *cloud setup* is [`.claude/cloud-setup.sh`](../.claude/cloud-setup.sh), the checkout's script that does the work.
The field holds only a bootstrap, so a change to the setup is reviewed and versioned with the repo, and no copy here can drift from it.
The cloud setup installs mise at a pinned, checksum-checked release, then from the checkout's `mise.lock` the tools the gate needs, dosbox-automation's Linux build and the Python environment, then lavapipe as CI does ([ADR 0006](adr/0006-ci-renders-on-lavapipe.md)), at the versions both pin (`LAVAPIPE_VERSION` and `LAVAPIPE_LLVM_VERSION`); a cloud session and local-windows under WSL drew the same pixels on that package ([`lavapipe-builds.md`](../research/parity/lavapipe-builds.md#one-build-on-two-machines)), and CI's runners have not been compared.
It also installs kache for the Rust build ([The Rust build cache](cloud-rust-build-cache.md)).
It fetches no game archives: the setup script runs before the environment variables are set, so the hook fetches them.
Each step skips work already done, and under `--cloud` it needs root on every run: to replace `/usr/local/bin/mise` or install system apt packages, and to install kache and write `/etc/kache` (cloud sessions run as root).
It refuses to run without `--cloud` or `--antigravity`, or on anything but Linux x86_64 with `dpkg`; it does not detect a container, so `--cloud` on a developer machine would replace that machine's mise.
CI's `install_args` is a separate list: CI also installs Java.

The lockfile is what makes the install work: it holds each tool's download URL and checksum, so mise reads no GitHub API.
Without it mise asks the API three or four times per tool, and cloud sessions share an address whose 60 anonymous requests an hour are gone.
Java is the image's OpenJDK 21: mise's Java reads `mise-java.jdx.dev`, which the default list lacks.

The setup script does not start in the checkout, so it looks for it:

```bash
set -euo pipefail
lock=$(find / -maxdepth 4 -path /proc -prune -o -path '*/stunt-reel/mise.lock' -print -quit)
[ -n "$lock" ] || { echo "setup: no stunt-reel checkout found" >&2; exit 1; }
setup=${lock%/mise.lock}/.claude/cloud-setup.sh
[ -f "$setup" ] || { echo "setup: this branch predates .claude/cloud-setup.sh; rebase on main" >&2; exit 1; }
bash "$setup" --cloud
```

A branch older than the cloud setup fails the setup script rather than starting without mise: the hook below runs through `mise`, so a session without it would fail every hook and tell Claude nothing.
A failed setup script should also keep that environment out of the cache (unverified).

## The Rust build cache

The cloud setup installs kache, warms its store and exports the wrapper through `/etc/profile.d`, meant to reach a project thread where the hook does not run (unverified): [Cloud Rust build cache](cloud-rust-build-cache.md).

## Building Mesa in a cloud session

A session built lavapipe from Mesa's source on 2026-11-18, allowed per issue: [Build Mesa in a cloud session](howto/build-mesa-in-a-cloud-session.md).

## The SessionStart hook

The repo's SessionStart hook (`.claude/settings.json`) runs `mise run cloud-session-start` on every session start and resume.
Outside a cloud session (`CLAUDE_CODE_REMOTE` unset) it does nothing; in one it runs the cloud setup again, then `mise run cloud-assets -- fetch --replace-unmarked`, `mise run game-builds` and `mise run superset-all`, with the environment variables set.
`game-builds` makes `builds/unpatched` and `builds/patch3` from `corpus/stuntisl` and `corpus/patches`, the builds the reference rows name.
The unpatched tree lacks the music files the corpus archive leaves out, and the Patch 3 tree lacks its six `.XMI`/`.XMM`/`.XMP` files (checked 2026-11-08: otherwise the same file list as a full-corpus build, and the five replaced files byte-identical).
The setup script's cache outlives a pin change, so the rerun is what brings a new pin; work already done costs nothing, and its kache warm step runs on this rerun only when the store has no `.warmed` marker, which counts against the hook's 600 s budget ([The Rust build cache](cloud-rust-build-cache.md)).
A new session can find an earlier session's archive folders already in its data root (seen 2026-11-08, mechanism unknown), so fetch replaces each one that holds another pin ([ADR 0042](adr/0042-fetch-replaces-a-folder-it-wrote-when-the-pin-changes.md)).
The hook prints one line to the session, `ready` or `FAILED`, and appends the rest to `/tmp/cloud-session-start.log` under a `== <UTC time> <commit> ==` line per run, so a rerun keeps the startup run's output.

A second hook, `mise run session-environment`, prints the session's environment at start, resume, clear and compaction, and in a cloud session the file to read ([`working-in-an-environment`](../.agents/skills/working-in-an-environment/SKILL.md)).

The hook does not run where Claude Code loads no repo settings: a cloud session with several repositories, or a cloud thread of a project (a thread session of 2026-11-27, started in `/home/user`, had no log, no `environment:` line and no kache exports; the setup's `/etc/profile.d` file is meant to supply the kache exports there, unverified).
Nothing is fetched there and no line is printed; run `CLAUDE_CODE_REMOTE=true mise run cloud-session-start` from the checkout instead.

## uv and the proxy CA

The harness's `/etc/profile.d/ccr-agent-proxy-ca.sh` exports `UV_NATIVE_TLS=true` when it is unset or empty, so uv trusts the proxy CA (`/root/.ccr/ca-bundle.crt`). uv 0.11 deprecates that variable and warns on every call: use `UV_SYSTEM_CERTS`.
The hook's `cloud-session-start` task (cloud only; never `mise.toml` `[env]`, which applies on every machine) therefore unsets `UV_NATIVE_TLS`, exports `UV_SYSTEM_CERTS=true` for its own run, and appends the same two lines to `$CLAUDE_ENV_FILE`, which Claude Code sources before each later command.

Checked 2026-11-09 on uv 0.11.32: `UV_SYSTEM_CERTS=true` is read (`--system-certs`) and `uv` installs a package from PyPI with an empty cache through the proxy; only an unset `UV_NATIVE_TLS` silences the warning (`false` still warns, an empty value is a parse error).
Because the profile script sets it again whenever it is empty, a login shell started after the hook has it back; the env file's `unset` runs after that, so it holds for the commands Claude runs, not for a shell you start by hand (`unset UV_NATIVE_TLS` there).
The real fix is upstream: the harness exporting `UV_SYSTEM_CERTS` instead (issue #320); drop this once it does.

## Without the key pair: a Bearer network secret (unverified)

To keep the token out of the session, leave `R2_ACCESS_KEY_ID` and `R2_SECRET_ACCESS_KEY` unset and add a network secret instead: type **Bearer**, allowed website `api.cloudflare.com`, header `Authorization`, prefix `Bearer`, the token value as value.
`fetch` then reads R2's REST API on that host, and the proxy adds the token as each request leaves the session; anything in a session can still use it through the proxy.
R2's REST API refuses bucket-scoped tokens, so this token needs **Admin Read only**, which reads every bucket in the account; recheck that the account holds only `stunt-reel-internal-assets` before adding a bucket.
A REST read with such a token returned the pinned bytes from the primary machine, but no cloud session has fetched this way yet.

## Fetching

Fetch writes `.cloud-assets-pin`, the archive's key, into each folder it unpacks.
It skips a folder whose pin file names the pinned key and replaces one naming another, so a session takes a newer pin at its next start or resume.
It never touches a folder without a pin file, such as the primary machine's corpus, unless given `--replace-unmarked`, which the SessionStart hook alone passes ([ADR 0042](adr/0042-fetch-replaces-a-folder-it-wrote-when-the-pin-changes.md)).
An archive marked `on_demand = true` in the manifest is left out of a bare `fetch` and `verify`, so the hook skips it ([ADR 0039](adr/0039-cloud-sessions-fetch-pinned-game-archives.md#amendment-2026-11-27-on-demand-archives)).
The video captures are such archives, one per film: fetch one with `mise run cloud-assets -- fetch captures-video-<film>` (for example `captures-video-ctry`), which unpacks `capture.avi` and `meta.json` (and `stream.mkv` and `stream.json`) into `captures-video/<slug>/` of the data root (`captures-video/vault-ctry/` for `captures-video-ctry`).
An archive with no pin stops `fetch` with `has no pin`.
`mise run cloud-assets -- status` shows each pin and what its folder holds, reading nothing remote.
From `fetch`, exit 2 means `R2_ACCOUNT_ID`, or one half of the key pair, is unset, and a 403 means the key pair or the network secret cannot read the bucket.

## Verifying a cloud environment

Fetch skips a folder that already holds its pin, so a resumed container proves nothing about R2.
`mise run cloud-assets -- verify [ARCHIVE...]` downloads each pinned archive (all when none is named) into a fresh temporary directory, signed as `fetch` signs it, checks its sha256 and that it unpacks, prints one line per archive (`verified`, or the failing step and its error) and deletes the directory.
It never reads or writes the data root, and exits 1 if any archive fails, 2 if the R2 variables are unset.
Use it to check a new or resumed cloud environment.

## Publishing new archives (owner, primary machine)

1. `npx wrangler login` once; uploads use that login, so no write key exists.
2. `mise run cloud-assets -- pack [ARCHIVE...]` builds into `target/cloud-assets/` and rewrites the pins in `manifests/cloud-assets.toml`.
   A PR that promotes a reference in `research/parity/references.toml` repacks `captures`; a test fails until it does.
3. Commit `manifests/cloud-assets.toml`, then `mise run cloud-assets -- upload [ARCHIVE...]`.
   A bare `pack` or `upload` leaves out an `on_demand` archive, so name it.
   A key names its content, so old commits keep fetching theirs; never delete an object.

## Running the emulator

A cloud session runs dosbox-automation, so `capture-ref` and `make-all` work there (#293).
Its output is working output only: a cloud capture or archive is never promoted to a parity reference.
`capture-video` and `probe-light` launch the emulator through the same code but are untested in a cloud session.

- **Pin.**
  `mise.toml` pins the release's `linux-x86_64` tarball through mise's `http` backend, by URL and checksum, beside the Windows zip's `github` pin.
  The proxy passes GitHub release downloads but answers the releases API, which the `github` backend calls, with 403 (2026-11-18).
  The tarball's `ldd` lists no missing library on the cloud image.
- **Headless.**
  On Linux with neither `DISPLAY` nor `WAYLAND_DISPLAY` set, the launcher sets `SDL_VIDEODRIVER=offscreen` and `SDL_AUDIODRIVER=dummy` unless they are already set (`headless_env` in `python/stunt_reel/tac/automation.py`).
  That boots PLAYONE and MAKEONE to Mode 13h with no Xvfb (2026-11-18).
- **The data root must lie outside `/root`.**
  dosbox-automation's mount policy refuses a mount under `/root` as a system path: on 2026-11-18 a guest `echo hi > c:\out.txt` wrote nothing when C: was a directory under `/root/stunt-reel.data`, and wrote `OUT.TXT` when it was under `/tmp` or `/home/user`.
  The refusal suggests `mount_allowed_bases` in the primary config; `mount_allowed_bases = /root/stunt-reel.data` in the `-conf` file's `[webserver]` section still wrote nothing, and in `[dosbox]` was reported as no such setting.
  Whether another config file lifts it is untested.
  With `STUNT_DATA_ROOT=/root/stunt-reel.data` the emulator logged `MOUNT: ... refused by the mount policy: system path` and sat at the DOS prompt, and `capture-ref` waited over 10 minutes (2026-11-18).
  Staging refuses a stage under `/root` before it copies anything (`mount_refusal` in `python/stunt_reel/tac/staging.py`), so `capture-ref` and `make-all` fail at once with an error that names the mount policy and `STUNT_DATA_ROOT`; `/root` is the only refused base observed.
  So the environment's `STUNT_DATA_ROOT` names a path such as `/home/user/stunt-reel.data`.
- **Music files.**
  The corpus archive leaves out `RES/MUSIC?.ESS`, `.XMI`, `.XMM` and `.XMP` and holds `MUSIC1.XMA` and `MUSIC2.XMA` (`manifests/cloud-assets.toml`); the Patch 3 tree also holds `MUSIC1.ESS` and `MUSIC2.ESS` (2026-11-18).
  PLAYONE and MAKEONE ran CTRY on the Patch 3 tree, the build its `references.toml` row names; whether the unpatched tree, which lacks the `.ESS` files, boots is untested.
- **Checked on CTRY (2026-11-18).**
  `mise run make-all -- --film corpus/stisldem/VAULT/CTRY.FLM --out <dir>` wrote a `CTRY.ALL` byte-identical to the pinned one (sha256 `cb58d95b…`, the `all_sha256` in `references.toml`) in 24 s.
  `mise run capture-ref -- --film corpus/stisldem/VAULT/CTRY.FLM --out <dir> --max-frames 40` captured 40 frames in 57 s; its 40 `tick_*.idx` and 40 `palettes_*.json` files are byte-identical (`cmp`) to the same-named files of the pinned capture in `captures/vault-ctry/frames/frames/`.
  Only those first 40 kept frames were compared.

## Running DOSBox-X's debugger

`mise run debug-x` runs breakpoint plans in a cloud session ([#1543](https://github.com/neilsh/stunt-reel/issues/1543), [ADR 0034](adr/0034-breakpoints-run-on-dosbox-x.md#amendment-2026-12-01-linux-builds-from-source)).

- **Build.**
  Upstream publishes no Linux binary of DOSBox-X, and the proxy refuses GitHub's source-archive download for a repository the session has not attached, but serves `git clone` of a public one (2026-12-01).
  `mise run dosbox-x-build` clones tag `dosbox-x-v2026.10.01`, refuses it unless it is the pinned commit (`COMMIT` in `python/scripts/dosbox_x_build.py`), runs upstream's `build-debug` (SDL1 and SDL_net built from the tree, `--enable-debug=heavy`) and installs `<repo>/.cache/dosbox-x/2026.10.01/dosbox-x`, the binary `debug-x` looks for on Linux; `DOSBOX_X_EXE` overrides it.
  Each of two builds took about 6 minutes on the 4-CPU container, which had every build dependency installed (2026-12-01); it skips a binary whose stamp names the pinned commit.
  The cloud setup does not run it, so a session that needs `debug-x` runs it once.
- **Headless.**
  On Linux with no display the launcher sets `SDL_VIDEODRIVER=dummy` and `SDL_AUDIODRIVER=dummy` (SDL1 has no `offscreen` driver; `emulator_env` in `python/stunt_reel/dbx/boot.py`).
  The Linux debugger starts only when stdin, stdout and stderr are terminals (`debug.cpp`: `Debugger is not available unless you start DOSBox-X from a terminal`), so the launcher gives DOSBox-X a pseudo-terminal and discards what it draws there.
- **Checked on BOMB (2026-12-01).**
  The smoke plan on CTRY hit `0x9100` from `0x21FE` and `0x2350`, the callers the plan names.
  `bomb-actor-shades.toml` on Patch #3 `BOMB.FLM`, armed at 1540, took 2 min 17 s and gave the light `(98, 32764, -22)`, the 33 shade words and face 13's corner levels that [#1518](https://github.com/neilsh/stunt-reel/issues/1518)'s laptop run recorded (`raw/trace-1585.txt` in its work folder), value for value; it logged 6 hero frames to the laptop's 7, each 1 to 5 ticks from the nearest laptop frame, as frame ticks vary from run to run on a debugger that does not stop guest time.

## What a cloud session cannot do

- **Attach a picture to a pull request.**
  The image's `gh` is older than the 2.103 that `--attach` needs, and its `gh` reaches GitHub only through REST: `gh api` lists, opens and reads pull requests (the 2026-11-08 gardening run opened #319 that way), but the proxy refuses the GraphQL that `gh pr` and `gh issue` use.
  The session's own GitHub tools upload no files.
  So a cloud PR commits its pictures instead, as comparison sheets under its issue's work folder, each cited by a journal entry there ([`NOTICE.md`](../NOTICE.md), [`pr-evidence.md`](../.agents/skills/improving-render-parity/pr-evidence.md) step 6), and its body links each at its commit (`https://github.com/<owner>/<repo>/blob/<commit>/<path>?raw=true`), as #264 did.
- **Measure the GPU.**
  The renderer runs on lavapipe, which scored within 0.002 of the GPU on all seven reference films on the `crates` tree it measured ([`lavapipe.md` § 4](../research/parity/lavapipe.md#4-lavapipe-beside-the-gpu-on-one-crates-tree)), so an adoption decision stands on lavapipe's scores, except for a change where its residues lie ([`cloud.md` § Rendering](../.agents/skills/working-in-an-environment/cloud.md#rendering)); GPU timing still needs the GPU.
  Lavapipe is also slower: `mise run parity` on the seven reference films took 177 s on 2026-11-08, its release build included.
- **Use GitHub's GraphQL API.**
  The proxy answers every GraphQL request with 403, whatever the client (`gh api graphql` included), and names the REST routes it offers in its place, among them `/repos/{owner}/{repo}/pulls/{n}/ccr/review_threads` and `.../ccr/auto_merge` (2026-11-08).
  `mise run pr-threads` lists, answers and resolves threads through those routes when GraphQL is refused; `gh repo view` is GraphQL too, so it fails.
- **Page with `gh api --paginate`.**
  GitHub's next-page links name the repository by id (`repositories/<id>/...`), and the proxy refuses those with 403 ("Numeric-ID repository paths ... are not supported"), so a list longer than one page fails on its second page (2026-11-09: the issue list doc-health reads, past 100 issues).
  Ask for each page by number instead (`...?per_page=100&page=2`), as `work_items.issue_list` does.
- **Force-push or delete a remote ref.**
  The auto mode's permission classifier refused `git push --force-with-lease` to #739's branch after a rebase, so a pushed branch takes a merge of `origin/main` instead (2026-11-18).
  The proxy refuses ref deletes: the probe branch `ccr-785727a5-kue4ei-probe` could not be deleted (2026-11-18).
- **Arm auto-merge on every PR.**
  The MCP `enable_pr_auto_merge` armed PRs whose checks were pending, but refused one whose merge state was `clean` ("merge directly") and one that was `unstable` from a stale cancelled `PR title` check run (#744, 2026-11-18).
- **Merge a stacked pull request.**
  GitHub's REST merge endpoint answers a stacked PR with 403 (`Merging stacked PRs via this endpoint is not supported`), it refuses auto-merge on one, and `gh stack` needs GraphQL.
  The owner runs `gh stack merge` (2026-11-08, #302 and #303).
- **Install a newer `gh`.**
  The image's `gh` is 2.89.0; Ubuntu's apt package is 2.45.0, older, and the proxy refuses `cli.github.com` and GitHub's release downloads (2026-11-08).
  A newer `gh` would still meet the GraphQL refusal above.

## Container limits

A cloud session's container has 4 CPUs and 15 GB RAM; it had about 28 GB of free disk at session start (11:02 UTC, 2026-11-18), 22 GB at 11:13 and 11 GB at 12:13 (`df /`: 29 GB used).
Each worktree builds its own `target/`: about six Rust-building subagents plus a Mesa build in one container reached load 18, so run at most about two Rust builds at once there and give anything heavier a child session of its own ([`running-unattended`](../.agents/skills/running-unattended/SKILL.md)).

## Antigravity cloud

An Antigravity VM runs `.claude/cloud-setup.sh --antigravity` via [`.agents/environment.json`](../.agents/environment.json), putting `mise`, `RUSTUP_HOME` and lavapipe in `~/.local` and env in `~/.bashrc`.
Its lavapipe is Debian bookworm-backports' LLVM 15 build, not the canonical Ubuntu package: that package's driver and LLVM library need glibc 2.38, past the VM's 2.36 ([`lavapipe-builds.md` § Ruled out](../research/parity/lavapipe-builds.md#ruled-out)), so a check that needs `expected.lavapipe` stays on the Claude cloud or local-windows (WSL) until #806 changes the image or ships a bookworm build.
`/home/antigravity/env-setup.sh` fetches archives via `gdrive` and runs `game-builds` and `superset-all` ([`cloud-antigravity.md`](../.agents/skills/working-in-an-environment/cloud-antigravity.md), [`harness/antigravity.md`](harness/antigravity.md)).

## Rotating the token

Rotate on any sighting of the secret in a log, transcript or commit: create a new token as above, replace the two key variables (or the network secret: delete it and add it again) in the cloud environment, then delete the old token in the dashboard.
