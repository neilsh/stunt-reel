# Journal: distilling `cloud-sessions.md`

The dated observations of [`cloud-sessions.md`](../../../docs/cloud-sessions.md) as of commit `7910b71`, moved here verbatim when the page was distilled; only relative link paths changed.
An entry quotes the whole paragraph or list a dated sentence sat in, so some text also stands, undated, on the page.

## 2026-11-07: the SigV4 secret breaks the R2 host

From the cloud environment section, as it stood at `7910b71`:

- **Network secrets:** none on the R2 host.
  The proxy's AWS SigV4 secret signs for hosts under `amazonaws.com` alone, and while one is set it answers every request to the R2 host with a 502 (`injection failed (...): the hostname is not under amazonaws.com`, 2026-11-07).

**Lives in** [`cloud-sessions.md`](../../../docs/cloud-sessions.md#the-cloud-environment) The cloud environment.

## 2026-11-08: the cloud builds' file lists

From the SessionStart hook section, as it stood at `7910b71`:

`game-builds` makes `builds/unpatched` and `builds/patch3` from `corpus/stuntisl` and `corpus/patches`, the builds the reference rows name.
The unpatched tree lacks the music files the corpus archive leaves out, and the Patch 3 tree lacks its six `.XMI`/`.XMM`/`.XMP` files (checked 2026-11-08: otherwise the same file list as a full-corpus build, and the five replaced files byte-identical).

A new session can find an earlier session's archive folders already in its data root (seen 2026-11-08, mechanism unknown), so fetch replaces each one that holds another pin ([ADR 0042](../../../docs/adr/0042-fetch-replaces-a-folder-it-wrote-when-the-pin-changes.md)).

**Lives in** [`cloud-sessions.md`](../../../docs/cloud-sessions.md#the-sessionstart-hook) The SessionStart hook.

## 2026-11-08: what a cloud session could not do, through 2026-11-18

From the section of that name, as it stood at `7910b71`:

- **Attach a picture to a pull request.**
  The image's `gh` is older than the 2.103 that `--attach` needs, and its `gh` reaches GitHub only through REST: `gh api` lists, opens and reads pull requests (the 2026-11-08 gardening run opened #319 that way), but the proxy refuses the GraphQL that `gh pr` and `gh issue` use.
  The session's own GitHub tools upload no files.
  So a cloud PR commits its pictures instead, as comparison sheets under its issue's work folder, each cited by a journal entry there ([`NOTICE.md`](../../../NOTICE.md), [`pr-evidence.md`](../../../.agents/skills/improving-render-parity/pr-evidence.md) step 6), and its body links each at its commit (`https://github.com/<owner>/<repo>/blob/<commit>/<path>?raw=true`), as #264 did.
- **Measure the GPU.**
  The renderer runs on lavapipe, which scored within 0.002 of the GPU on all seven reference films on the `crates` tree it measured ([`lavapipe.md` § 4](../../../research/parity/lavapipe/lavapipe.md#4-lavapipe-beside-the-gpu-on-one-crates-tree)), so an adoption decision stands on lavapipe's scores, except for a change where its residues lie ([`cloud.md` § Rendering](../../../.agents/skills/working-in-an-environment/cloud.md#rendering)); GPU timing still needs the GPU.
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

**Lives in** [`cloud-sessions.md`](../../../docs/cloud-sessions.md#what-a-cloud-session-cannot-do) What a cloud session cannot do.

## 2026-11-09: uv 0.11.32 through the proxy

From the uv section, as it stood at `7910b71`:

Checked 2026-11-09 on uv 0.11.32: `UV_SYSTEM_CERTS=true` is read (`--system-certs`) and `uv` installs a package from PyPI with an empty cache through the proxy; only an unset `UV_NATIVE_TLS` silences the warning (`false` still warns, an empty value is a parse error).
Because the profile script sets it again whenever it is empty, a login shell started after the hook has it back; the env file's `unset` runs after that, so it holds for the commands Claude runs, not for a shell you start by hand (`unset UV_NATIVE_TLS` there).

**Lives in** [`cloud-sessions.md`](../../../docs/cloud-sessions.md#uv-and-the-proxy-ca) uv and the proxy CA.

## 2026-11-18: Mesa's source reached

From the cloud environment section, as it stood at `7910b71`:

- **Network access:** the default trusted list, plus `<account_id>.r2.cloudflarestorage.com`, and `gitlab.freedesktop.org` for reading Mesa's source and issues when a render differs on lavapipe ([#265](https://github.com/neilsh/stunt-reel/issues/265)); a cloud session reached it on 2026-11-18 (HTTP 200 for a raw file on Mesa's `main`; the source archive's URL is in [Building Mesa](../../../docs/howto/build-mesa-in-a-cloud-session.md)).
  The cloud setup downloads from GitHub releases, `static.rust-lang.org`, PyPI and the Ubuntu mirror, all on the list.

**Lives in** [`cloud-sessions.md`](../../../docs/cloud-sessions.md#the-cloud-environment) The cloud environment.

## 2026-11-18: the mount policy refuses /root

From the emulator section, as it stood at `7910b71`:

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

**Lives in** [`cloud-sessions.md`](../../../docs/cloud-sessions.md#running-the-emulator) Running the emulator.

## 2026-11-18: CTRY through dosbox-automation

From the emulator section, as it stood at `7910b71`:

- **Checked on CTRY (2026-11-18).**
  `mise run make-all -- --film corpus/stisldem/VAULT/CTRY.FLM --out <dir>` wrote a `CTRY.ALL` byte-identical to the pinned one (sha256 `cb58d95b…`, the `all_sha256` in `references.toml`) in 24 s.
  `mise run capture-ref -- --film corpus/stisldem/VAULT/CTRY.FLM --out <dir> --max-frames 40` captured 40 frames in 57 s; its 40 `tick_*.idx` and 40 `palettes_*.json` files are byte-identical (`cmp`) to the same-named files of the pinned capture in `captures/vault-ctry/frames/frames/`.
  Only those first 40 kept frames were compared.

**Lives in** [`cloud-sessions.md`](../../../docs/cloud-sessions.md#running-the-emulator) Running the emulator.

## 2026-11-18: disk and load in one container

From the container limits section, as it stood at `7910b71`:

A cloud session's container has 4 CPUs and 15 GB RAM; it had about 28 GB of free disk at session start (11:02 UTC, 2026-11-18), 22 GB at 11:13 and 11 GB at 12:13 (`df /`: 29 GB used).
Each worktree builds its own `target/`: about six Rust-building subagents plus a Mesa build in one container reached load 18, so run at most about two Rust builds at once there and give anything heavier a child session of its own ([`running-unattended`](../../../.agents/skills/running-unattended/SKILL.md)).

**Lives in** [`cloud-sessions.md`](../../../docs/cloud-sessions.md#container-limits) Container limits.

## 2026-11-27: a project thread without the hook

From the SessionStart hook section, as it stood at `7910b71`:

The hook does not run where Claude Code loads no repo settings: a cloud session with several repositories, or a cloud thread of a project (a thread session of 2026-11-27, started in `/home/user`, had no log, no `environment:` line and no kache exports; the setup's `/etc/profile.d` file is meant to supply the kache exports there, unverified).
Nothing is fetched there and no line is printed; run `CLAUDE_CODE_REMOTE=true mise run cloud-session-start` from the checkout instead.

**Lives in** [`cloud-sessions.md`](../../../docs/cloud-sessions.md#the-sessionstart-hook) The SessionStart hook.

## 2026-12-10: capture-video in a cloud thread

On a 4-CPU project-thread container (data root `/home/user/stunt-reel.data`), `mise run capture-video -- --film corpus/stisldem/VAULT/CTRY.FLM` recorded 1,907 frames, 65 palette changes, in 47 s.
Run alone and as three CTRY runs started together with an INTRO run (the four shared the 4 CPUs), each CTRY run took 46 s and every CTRY `capture.avi` had sha256 `e1e8cd33…`; INTRO recorded 5,383 frames in 97 s.
`mise run video-derive -- reference-check ctry` on the stored capture read, against the pinned capture, pixel-equal rows 0..184 of min 95.9848%, median 99.9747%, with 31 of 121 pages exact (62 in the band class, 28 split).
No Legion-made `capture.avi` was compared byte for byte; a community film (`FLMOnly` etc. have no `.ALL`) was not captured.

**Lives in** [`cloud-sessions.md`](../../../docs/cloud-sessions.md#running-the-emulator) Running the emulator.
