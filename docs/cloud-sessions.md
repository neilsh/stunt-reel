# Cloud sessions

A Claude Code cloud session has no data root.
Its SessionStart hook fetches five archives from the private R2 bucket `stunt-reel-internal-assets`, each pinned by key and sha256 in [`manifests/cloud-assets.toml`](../manifests/cloud-assets.toml) ([ADR 0039](adr/0039-cloud-sessions-fetch-pinned-game-archives.md)).
Making the token, the setup script's bootstrap and rotating the token are in [Set up the cloud environment](howto/set-up-the-cloud-environment.md); packing and uploading archives is in [Publish cloud archives](howto/publish-cloud-archives.md).

## The cloud environment

In claude.ai, the cloud environment for this repo is `stunt-reel-cloud`:

- **Environment variables:** `R2_ACCOUNT_ID`, not a secret; `R2_ACCESS_KEY_ID` and `R2_SECRET_ACCESS_KEY`, the token's key pair; and `STUNT_DATA_ROOT`, an absolute path outside the checkout and outside `/root`, such as `/home/user/stunt-reel.data` ([Running the emulator](#running-the-emulator)).
  Anyone who uses the environment, and anything in a session, can read the key pair; it reaches only the one bucket (ADR 0071).
  Also `MISE_AUTO_INSTALL=false` and `MISE_USE_VERSIONS_HOST=false`, as CI sets them: otherwise the first `mise run` in a session installs every tool `mise.toml` declares, compiling the cargo ones from source.
- **Network access:** the default trusted list, plus `<account_id>.r2.cloudflarestorage.com`, and `gitlab.freedesktop.org` for reading Mesa's source and issues when a render differs on lavapipe ([#265](https://github.com/neilsh/stunt-reel/issues/265); the source archive's URL is in [Building Mesa](howto/build-mesa-in-a-cloud-session.md)) _Source: [Mesa's source reached](../work/2026-12/distill-cloud-sessions/journal.md#2026-11-18-mesas-source-reached)._
  The cloud setup downloads from GitHub releases, `static.rust-lang.org`, PyPI and the Ubuntu mirror, all on the list.
- **Network secrets:** none on the R2 host.
  The proxy's AWS SigV4 secret signs for hosts under `amazonaws.com` alone, and while one is set it answers every request to the R2 host with a 502 (`injection failed (...): the hostname is not under amazonaws.com`) _Source: [the SigV4 secret breaks the R2 host](../work/2026-12/distill-cloud-sessions/journal.md#2026-11-07-the-sigv4-secret-breaks-the-r2-host)._
- **Setup script:** a bootstrap that finds the checkout and runs the repo's cloud setup ([Set up the cloud environment](howto/set-up-the-cloud-environment.md#the-setup-script)); on a branch older than the cloud setup it fails rather than start a session without mise, which would fail every hook.

## The cloud setup

The setup script is the claude.ai field; the *cloud setup* is [`.claude/cloud-setup.sh`](../.claude/cloud-setup.sh), the checkout's script that does the work.
The field holds only a bootstrap, so a change to the setup is reviewed and versioned with the repo, and no copy here can drift from it.
The cloud setup installs mise at a pinned, checksum-checked release, then from the checkout's `mise.lock` the tools the gate needs, dosbox-automation's Linux build and the Python environment, then lavapipe as CI does ([ADR 0006](adr/0006-ci-renders-on-lavapipe.md)), at the versions both pin (`LAVAPIPE_VERSION` and `LAVAPIPE_LLVM_VERSION`); a cloud session and local-windows under WSL drew the same pixels on that package ([`lavapipe-builds.md`](../research/parity/lavapipe/lavapipe-builds.md#one-build-on-two-machines)), and CI's runners have not been compared.
It also installs dsh, the headless DeepSeek runner the `/delegate-to-deepseek` skill calls, from the locked tree in [`tools/dsh/`](../tools/dsh/package.json): that manifest pins `@deepseek-ai/dsh` exactly, records every tarball's integrity in its `package-lock.json`, and overrides `undici` to the patched `8.12.2` because three dsh packages pin the advisory-carrying `8.11.2` exactly (a lockfile regeneration must keep the override), so the setup runs `npm ci --ignore-scripts` into `/opt/dsh` and links `/opt/dsh/node_modules/.bin/dsh` to `/usr/local/bin/dsh`, skipping the install when the prefix already holds that pin; there is no environment override for its version.
Its failures warn and never stop the session, but they are visible: the setup prints `[dsh-setup] dsh <version> ready` after a minimal-PATH smoke test (`dsh --version` at the pin, `command -v dsh`, `dsh headless --help`) passes, and `[dsh-setup] dsh unavailable: <reason>` when a check fails, and the `cloud-session-start` hook appends the same state to its printed line.
The setup script starts that install in the background, logging to `/tmp/dsh-setup.log` with a `[dsh-setup] installing dsh in the background` pending line, because inline it left a project thread's setup without dsh; whether the snapshot keeps a background install is unverified, so a project thread gets dsh for sure from `CLAUDE_CODE_REMOTE=true mise run cloud-session-start`, whose hook run installs it inline (`DSH_FOREGROUND=1`).
A project thread can start before that background install ends (its `npm ci` takes about half a minute), so `command -v dsh` fails at first and `--dsh-smoke` says dsh is still installing.
Both installs take the lock `/opt/dsh.lock`, so a foreground run started meanwhile waits for the background one and then skips, rather than racing it: two `npm ci` runs in `/opt/dsh` delete each other's tree and leave neither with dsh (#2597).
It also installs kache for the Rust build, warms its store and exports the wrapper through `/etc/profile.d`, meant to reach a project thread where the hook does not run (unverified): [Cloud Rust build cache](cloud-rust-build-cache.md).
It fetches no game archives: the setup script runs before the environment variables are set, so the hook fetches them.
Each step skips work already done, and under `--cloud` it needs root on every run: to replace `/usr/local/bin/mise` or install system apt packages, and to install kache and write `/etc/kache` (cloud sessions run as root).
It refuses to run without `--cloud` or `--antigravity`, or on anything but Linux x86_64 with `dpkg`; it does not detect a container, so `--cloud` on a developer machine would replace that machine's mise.
CI's `install_args` is a separate list: CI also installs Java.

The lockfile is what makes the install work: it holds each tool's download URL and checksum, so mise reads no GitHub API.
Without it mise asks the API three or four times per tool, and cloud sessions share an address whose 60 anonymous requests an hour are gone.
Java is the image's OpenJDK 21: mise's Java reads `mise-java.jdx.dev`, which the default list lacks.

A session built lavapipe from Mesa's source, allowed per issue: [Build Mesa in a cloud session](howto/build-mesa-in-a-cloud-session.md).

## The SessionStart hook

The repo's SessionStart hook (`.claude/settings.json`) runs `mise run cloud-session-start` on every session start and resume.
Outside a cloud session (`CLAUDE_CODE_REMOTE` unset) it does nothing; in one it runs the cloud setup again, then `mise run cloud-assets -- fetch --replace-unmarked`, `mise run cloud-assets -- verify --cache`, `mise run game-builds` and `mise run superset-all`, with the environment variables set.
`game-builds` makes `builds/unpatched` and `builds/patch3` from `corpus/stuntisl` and `corpus/patches`, the builds the reference rows name.
The unpatched tree lacks the music files the corpus archive leaves out, and the Patch 3 tree lacks its six `.XMI`/`.XMM`/`.XMP` files; otherwise each has a full-corpus build's file list, and Patch 3's five replaced files are byte-identical to it _Source: [the builds' file lists](../work/2026-12/distill-cloud-sessions/journal.md#2026-11-08-the-cloud-builds-file-lists)._
The setup script's install stamp outlives a pin change, so the rerun is what brings a new pin; work already done costs nothing, while a new kache pin clears the old store and its `.warmed` marker, so the warm runs on that rerun and counts against the hook's 600 s budget ([The Rust build cache](cloud-rust-build-cache.md)).
A new session can find an earlier session's archive folders already in its data root (mechanism unknown), so fetch replaces each one that holds another pin, a missing or mismatched recorded file, or a legacy pin without per-file hash records ([ADR 0042](adr/0042-fetch-replaces-a-folder-it-wrote-when-the-pin-changes.md)).
The hook prints one line to the session, `ready` or `FAILED`, and appends the rest to `/tmp/cloud-session-start.log` under a `== <UTC time> <commit> ==` line per run, so a rerun keeps the startup run's output.

A second hook, `mise run session-environment`, prints the session's environment at start, resume, clear and compaction, and in a cloud session the file to read ([`working-in-an-environment`](../.agents/skills/working-in-an-environment/SKILL.md)).

The hook does not run where Claude Code loads no repo settings: a cloud session with several repositories, or a cloud thread of a project _Source: [a project thread without the hook](../work/2026-12/distill-cloud-sessions/journal.md#2026-11-27-a-project-thread-without-the-hook)._
Nothing is fetched there and no line is printed; run `CLAUDE_CODE_REMOTE=true mise run cloud-session-start` from the checkout instead.

## uv and the proxy CA

The harness's `/etc/profile.d/ccr-agent-proxy-ca.sh` exports `UV_NATIVE_TLS=true` when it is unset or empty, so uv trusts the proxy CA (`/root/.ccr/ca-bundle.crt`). uv 0.11 deprecates that variable and warns on every call: use `UV_SYSTEM_CERTS`.
The hook's `cloud-session-start` task (cloud only; never `mise.toml` `[env]`, which applies on every machine) therefore unsets `UV_NATIVE_TLS`, exports `UV_SYSTEM_CERTS=true` for its own run, and appends the same two lines to `$CLAUDE_ENV_FILE`, which Claude Code sources before each later command.
On uv 0.11.32 only an unset `UV_NATIVE_TLS` silences the warning (`false` still warns, an empty value is a parse error), and a shell you start by hand gets it back from the profile script, so `unset UV_NATIVE_TLS` there _Source: [uv 0.11.32 through the proxy](../work/2026-12/distill-cloud-sessions/journal.md#2026-11-09-uv-01132-through-the-proxy)._
The real fix is upstream: the harness exporting `UV_SYSTEM_CERTS` instead (issue #320); drop this once it does.

## Fetching

Fetch writes `.cloud-assets-pin`, the archive's key, and `.cloud-assets-hashes`, the sha256 of every extracted file, into each folder it unpacks.
For a folder whose pin file names the pinned key, fetch skips it when every file of its hash record exists and matches that hash.
A missing file, a hash mismatch, a legacy pin without a hash record, or a pin naming another key makes fetch replace the folder from a fresh download and write fresh records, so a session takes a newer pin at its next start or resume.
The hash record and pin file stay out of packed archives, as the pin file already did.
It never touches a folder without a pin file, such as the primary machine's corpus, unless given `--replace-unmarked`, which the SessionStart hook alone passes ([ADR 0042](adr/0042-fetch-replaces-a-folder-it-wrote-when-the-pin-changes.md)).
An archive marked `on_demand = true` in the manifest is left out of a bare `fetch` and `verify`, so the hook skips it ([ADR 0039](adr/0039-cloud-sessions-fetch-pinned-game-archives.md#amendment-2026-11-27-on-demand-archives)).
The video captures are such archives, one per film: fetch one with `mise run cloud-assets -- fetch captures-video-<film>` (for example `captures-video-ctry`), which unpacks `capture.avi` and `meta.json` (and `stream.mkv` and `stream.json`) into `captures-video/<slug>/` of the data root (`captures-video/vault-ctry/` for `captures-video-ctry`).
The primary machine's patched install is another: `mise run cloud-assets -- fetch corpus-patched-retail` unpacks its `builds/patched` into `builds/patched/` of the data root.
No task reads that folder ([harness setup](harness-setup.md)).
The community sets, `BOMBING.SET` among them, are a third: `mise run cloud-assets -- fetch corpus-community-sets` unpacks them into `corpus/siarchive/Misc/Sets/`.
The community films are a fourth: `mise run cloud-assets -- fetch corpus-community-films` unpacks the `.FLM` files under `corpus/siarchive/Films/` into that folder; `corpus-community-films-all` holds them and the `.ALL` archives, and is an alternative, not an addition: fetching either replaces the folder whole.
A batch survey (`mise run batch-parity`) wants `corpus-community-films-all`: its `archive` stage skips a film with a same-stem `.ALL` beside it, and with `.FLM` files alone it asks `make-all` for the 102 films with custom shapes, which it refuses ([`driving.md`](../research/makeone-exe/driving.md) § 11).
A community film's frame capture from that survey is one archive per film too: `mise run cloud-assets -- fetch captures-<slug>` (for example `captures-twars2-p`) unpacks its `frames/`, and its `archives/` when `make-all` built the film's `.ALL`, into `captures/<slug>/`; `captures-video-<slug>` holds a video for the few films recorded.
The `captures/<slug>/` folders sit inside `captures/`, which the `captures` archive owns; a fetch that replaces `captures/` for a new pin keeps every folder below it that holds its own pin file ([ADR 0042](adr/0042-fetch-replaces-a-folder-it-wrote-when-the-pin-changes.md)).
An archive name may be a pattern: `mise run cloud-assets -- fetch 'captures-*'` fetches every per-film capture and video, the reference films' videos included, and `'captures-flmonly-*'` one family's captures.
An archive with no pin stops `fetch` with `has no pin`.
`mise run cloud-assets -- status` shows each pin and what its folder holds, reading nothing remote.
From `fetch`, exit 2 means `R2_ACCOUNT_ID`, or one half of the key pair, is unset, and a 403 means the key pair or the network secret cannot read the bucket.

Fetch re-hashes the files it recorded before skipping a folder, so a resumed container catches a tampered or incomplete cache.
Re-hashing and `verify --cache` never contact R2; a folder that fails the check is downloaded again, which needs the R2 credentials and the network.
`mise run cloud-assets -- verify [ARCHIVE...]` downloads each pinned archive (all when none is named) into a fresh temporary directory, signed as `fetch` signs it, checks its sha256 and that it unpacks, prints one line per archive (`verified`, or the failing step and its error) and deletes the directory.
It never reads or writes the data root, and exits 1 if any archive fails, 2 if the R2 variables are unset.
Use it to check a new or resumed cloud environment.
`mise run cloud-assets -- verify --cache [ARCHIVE...]` instead checks the data-root folders against their pins and recorded per-file hashes without downloading, needing no credentials or network, and never modifying the data root.
It selects archives as `fetch` does (named ones, or every archive not marked `on_demand`), prints one line per archive (`verified`, or `FAILED` naming the absent folder, the invalid pin or record, or the missing or mismatched file) and exits 1 if any selected archive is absent or fails, including a folder without a pin, a legacy pin without per-file hash records, or an unpinned archive.
The SessionStart hook runs it after `fetch --replace-unmarked` and before `game-builds`.

## Running the emulator

A cloud session runs dosbox-automation, so `capture-ref` and `make-all` work there (#293), and on CTRY `make-all` wrote the pinned `CTRY.ALL` byte for byte and `capture-ref`'s first 40 frames matched the pinned capture's tick and palette files _Source: [CTRY through dosbox-automation](../work/2026-12/distill-cloud-sessions/journal.md#2026-11-18-ctry-through-dosbox-automation)._
Its output is working output only: a cloud capture or archive is never promoted to a parity reference.
`capture-video` also runs there: CTRY recorded in about 47 s and INTRO in about 97 s, and CTRY captures made three at a time (beside an INTRO run) wrote the same file as one made alone _Source: [capture-video in a cloud thread](../work/2026-12/distill-cloud-sessions/journal.md#2026-12-10-capture-video-in-a-cloud-thread)._
Against the pinned CTRY capture `reference-check` read median 99.97% pixel-equal rows; no Legion capture was compared byte for byte.
`probe-light` launches the emulator through the same code but is untested in a cloud session.

- **Pin.**
  `mise.toml` pins the release's `linux-x86_64` tarball through mise's `http` backend, by URL and checksum, beside the Windows zip's `github` pin, because the proxy passes GitHub release downloads but answers the releases API, which the `github` backend calls, with 403 _Source: [the emulator checks](../work/2026-12/distill-cloud-sessions/journal.md#2026-11-18-the-mount-policy-refuses-root)._
  The tarball's `ldd` lists no missing library on the cloud image.
- **Headless.**
  On Linux with neither `DISPLAY` nor `WAYLAND_DISPLAY` set, the launcher sets `SDL_VIDEODRIVER=offscreen` and `SDL_AUDIODRIVER=dummy` unless they are already set (`headless_env` in `python/stunt_reel/tac/automation.py`), which booted PLAYONE and MAKEONE to Mode 13h with no Xvfb _Source: [the mount policy refuses /root](../work/2026-12/distill-cloud-sessions/journal.md#2026-11-18-the-mount-policy-refuses-root)._
- **The data root must lie outside `/root`.**
  dosbox-automation's mount policy refuses a mount under `/root` as a system path, and `mount_allowed_bases`, tried in the `-conf` file's `[webserver]` and `[dosbox]` sections, did not lift it _Source: [the mount policy refuses /root](../work/2026-12/distill-cloud-sessions/journal.md#2026-11-18-the-mount-policy-refuses-root)._
  Staging refuses a stage under `/root` before it copies anything (`mount_refusal` in `python/stunt_reel/tac/staging.py`), so `capture-ref` and `make-all` fail at once with an error that names the mount policy and `STUNT_DATA_ROOT`; `/root` is the only refused base observed.
  So the environment's `STUNT_DATA_ROOT` names a path such as `/home/user/stunt-reel.data`.
- **Music files.**
  The corpus archive leaves out `RES/MUSIC?.ESS`, `.XMI`, `.XMM` and `.XMP` and holds `MUSIC1.XMA` and `MUSIC2.XMA` (`manifests/cloud-assets.toml`); the Patch 3 tree also holds `MUSIC1.ESS` and `MUSIC2.ESS`.
  PLAYONE and MAKEONE ran CTRY on the Patch 3 tree, the build its `references.toml` row names; whether the unpatched tree, which lacks the `.ESS` files, boots is untested _Source: [the mount policy refuses /root](../work/2026-12/distill-cloud-sessions/journal.md#2026-11-18-the-mount-policy-refuses-root)._

## Running DOSBox-X's debugger

`mise run debug-x` runs here once `mise run dosbox-x-build` has built DOSBox-X from its pinned tag into the tool cache, about 6 minutes; the cloud setup does not run it ([#1543](https://github.com/neilsh/stunt-reel/issues/1543)).
How it is built and runs headless, and the runs that checked it against the laptop, are in [`debugger-plans.md` § 1](../research/playone-exe/debugger-plans.md#1-link-and-boot).

## What a cloud session cannot do

Each limit below was observed in a session _Source: [what a cloud session could not do](../work/2026-12/distill-cloud-sessions/journal.md#2026-11-08-what-a-cloud-session-could-not-do-through-2026-11-18)._

- **Attach a picture to a pull request.**
  The image's `gh` is older than the 2.103 that `--attach` needs, and its `gh` reaches GitHub only through REST: `gh api` lists, opens and reads pull requests, but GraphQL is refused (below); the session's own GitHub tools upload no files.
  So a cloud PR commits its pictures instead, as comparison sheets under its issue's work folder, each cited by a journal entry there ([`NOTICE.md`](../NOTICE.md), [`pr-evidence.md`](../.agents/skills/improving-render-parity/pr-evidence.md) step 6), and its body links each at its commit (`https://github.com/<owner>/<repo>/blob/<commit>/<path>?raw=true`), as #264 did.
- **Measure the GPU.**
  The renderer runs on lavapipe, which scored within 0.002 of the GPU on all seven reference films on the `crates` tree it measured ([`lavapipe.md` § 4](../research/parity/lavapipe/lavapipe.md#4-lavapipe-beside-the-gpu-on-one-crates-tree)), so an adoption decision stands on lavapipe's scores, except for a change where its residues lie ([`cloud.md` § Rendering](../.agents/skills/working-in-an-environment/cloud.md#rendering)); GPU timing still needs the GPU.
  Lavapipe is also slower: `mise run parity` on the seven reference films took 177 s, its release build included.
- **Use GitHub's GraphQL API.**
  The proxy answers every GraphQL request with 403, whatever the client (`gh api graphql`, `gh pr`, `gh issue` and `gh repo view` included), and names the REST routes it offers in its place, among them `/repos/{owner}/{repo}/pulls/{n}/ccr/review_threads` and `.../ccr/auto_merge`.
  `mise run pr-threads` lists, answers and resolves threads through those routes when GraphQL is refused.
- **Page with `gh api --paginate`.**
  GitHub's next-page links name the repository by id (`repositories/<id>/...`), and the proxy refuses those with 403 ("Numeric-ID repository paths ... are not supported"), so a list longer than one page fails on its second page.
  Ask for each page by number instead (`...?per_page=100&page=2`), as `work_items.issue_list` does.
- **Force-push or delete a remote ref.**
  The auto mode's permission classifier refused `git push --force-with-lease` to a rebased branch, so a pushed branch takes a merge of `origin/main` instead; the proxy refused deleting a probe branch.
- **Arm auto-merge on every PR.**
  The MCP `enable_pr_auto_merge` armed PRs whose checks were pending, but refused one whose merge state was `clean` ("merge directly") and one that was `unstable` from a stale cancelled check run.
- **Merge a stacked pull request.**
  GitHub's REST merge endpoint answers a stacked PR with 403 (`Merging stacked PRs via this endpoint is not supported`), it refuses auto-merge on one, and `gh stack` needs GraphQL, so the owner runs `gh stack merge`.
- **Install a newer `gh`.**
  The image's `gh` is 2.89.0; Ubuntu's apt package is 2.45.0, older, and the proxy refuses `cli.github.com` and GitHub's release downloads.
  A newer `gh` would still meet the GraphQL refusal above.

## Container limits

The cloud session measured had 4 CPUs and 15 GB RAM and about 28 GB of free disk at its start, and its free disk fell to 11 GB within 71 minutes _Source: [disk and load in one container](../work/2026-12/distill-cloud-sessions/journal.md#2026-11-18-disk-and-load-in-one-container)._
Each worktree builds its own `target/`, and about six Rust-building subagents plus a Mesa build in that container reached load 18, so run at most about two Rust builds at once there and give anything heavier a child session of its own ([`running-unattended`](../.agents/skills/running-unattended/SKILL.md)).

## Antigravity cloud

An Antigravity VM runs `.claude/cloud-setup.sh --antigravity` via [`.agents/environment.json`](../.agents/environment.json), which installs the same lavapipe package as `--cloud` and CI (#806); the rest is in [`cloud-antigravity.md`](../.agents/skills/working-in-an-environment/cloud-antigravity.md) and [`harness/antigravity.md`](harness/antigravity.md).
