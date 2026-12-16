# Cloud sessions fetch pinned game archives

## Status

accepted 2026-11-06 ([spec](../../work/2026-11/cloud-assets/spec.md) decisions 3, 4, 6 and 7,
[plan](../../work/2026-11/cloud-assets/plan.md)). Amends
[ADR 0022](0022-captures-are-add-only-beside-a-read-only-corpus.md) for provisioning only.
Amended 2026-11-27: `on_demand` archives (below).
Amended 2026-11-08 by [ADR 0042](0042-fetch-replaces-a-folder-it-wrote-when-the-pin-changes.md): fetch replaces a folder it wrote when the pin changes.
Amended 2026-12-07 by [ADR 0067](0067-the-handbooks-free-player-kit-is-hosted-in-a-public-bucket.md): the handbook's free PLAYONE kit, kept in this bucket, is copied into the public project site, and its object alone may be deleted to take the kit down.
Amended 2026-12-12 by [ADR 0071](0071-cloud-sessions-upload-to-a-locked-bucket.md): the cloud key reads and writes, behind a bucket lock.
Amended 2026-12-16 by [#2608](https://github.com/neilsh/stunt-reel/issues/2608): fetch re-verifies recorded per-file hashes before skipping, and `verify --cache` checks the data root with no credentials or network.

## Context

A Claude Code cloud session starts from a clone of the repo, which holds no game files (`[I7]`),
and has no data root ([ADR 0036](0036-worktrees-reach-shared-state-by-configuration.md)). To
render films and run parity it needs part of the primary machine's data root: the full game
without its music (bar the two `.XMA` files film archives link), the demo with the archives
`references.toml` pins, FreeFlight's scenery, and the reference captures. Game data must not become public (the handbook's free PLAYONE kit
excepted, [ADR 0067](0067-the-handbooks-free-player-kit-is-hosted-in-a-public-bucket.md)), so the store is a private Cloudflare
R2 bucket, `stunt-reel-internal-assets`, and a session can hold only a credential that anything
in it, the agent included, can read.

## Decision

- **Keys name their content.** Each archive is stored at `v<N>/<archive>-<sha256[:16]>.tar.zst`,
  the suffix taken from the compressed bytes. `v<N>` changes only when what an archive is meant
  to hold changes. Objects are never overwritten or deleted, so every commit keeps fetching the
  archives it pins.
- **The repo pins the archives.** `manifests/cloud-assets.toml` holds each archive's folder,
  include and exclude globs, key, sha256 and size, and, for `captures`, the capture digest of
  every `references.toml` row it holds. An offline test fails when those digests disagree with
  `references.toml`, so promoting a reference repacks `captures` in the same PR.
- **A bucket-scoped read token, fetched with curl.** The cloud environment's variables hold
  the key pair of an R2 Object Read only token for `stunt-reel-internal-assets` alone.
  `mise run cloud-assets -- fetch` signs S3 requests to the R2 host with curl's
  `--aws-sigv4`, the pair on standard input, and checks size and sha256 before unpacking.
  Without the pair it reads R2's REST API on `api.cloudflare.com` instead, for a Bearer
  network secret the proxy attaches outside the session. The owner uploads from the primary
  machine with a pinned `wrangler` and their `wrangler login`; no long-lived write key exists
  ([ADR 0071](0071-cloud-sessions-upload-to-a-locked-bucket.md) makes the pair read and write
  behind a bucket lock).
- **Fetch writes only an absent folder.** Each archive fills one folder of the data root. Fetch
  extracts into `<folder>.new/` and renames it into place when the folder is absent, and skips
  the archive when it exists. This is the one write into `corpus/` this project makes, and it is
  provisioning, not a run: it never updates or merges, so the primary machine's data root is
  never touched.

## Considered Options

- **`wrangler r2 object get` for fetch.** The REST API it calls is the one fetch uses, at the
  cost of Node.js in every session.
- **An AWS SigV4 network secret on R2's S3 host.** It would keep the bucket-scoped pair out of
  the session, but the proxy signs SigV4 for hosts under `amazonaws.com` alone and answered
  every request to the R2 host with a 502: `injection failed (...): the hostname is not under
  amazonaws.com` (2026-11-07).
- **A Bearer network secret on `api.cloudflare.com` as the default.** The session never holds
  the token, but R2's REST API refuses bucket-scoped tokens, so it must be Admin Read only,
  which reads every bucket in the account; and no cloud session has fetched through it yet.
  `fetch` keeps it as the path taken when no key pair is set.
- **A public bucket, an `r2.dev` URL or presigned URLs.** The first two distribute game data;
  presigned URLs last at most seven days.
- **A Worker behind Cloudflare Access.** More infrastructure for the same exposure.
- **Fetching in the setup script.** It runs before the cloud environment's variables are set,
  so it cannot read the token; the SessionStart hook runs after Claude Code starts and can.
- **A mutable `latest` object.** A branch would fetch whatever is newest, not what it pins.
- **Updating an existing folder in place.** It would let a fetch rewrite the read-only corpus
  and needs markers to know what a folder holds.

## Consequences

- The key pair sits in the session's environment, so anyone who uses the cloud environment,
  and anything in a session, can read it and every archive version ever uploaded, since none
  is deleted; it reads no other bucket. Rotate the token on any sighting in a log, transcript
  or commit.
- A failed fetch still lets the session start: the hook exits 0 and tells Claude, in one
  `FAILED` line, that archives may be missing, and `SUPERSET.ALL` is not built. The next start
  or resume fetches the archives still absent.
- A live session that wants a newer pin deletes the folder and fetches again. A stale `captures/`
  is caught anyway: parity refuses a capture whose digest differs from its row.
- A cloud session renders on lavapipe ([ADR 0006](0006-ci-renders-on-lavapipe.md)), which
  scored CTRY and INTRO far below the primary machine's GPU at the same commit; its scores are
  not comparable with GPU rows until the cause is found, so an adoption decision needs a GPU
  run (measurements in
  [`research/parity/measurement/evidence-limits.md`](../../research/parity/measurement/evidence-limits.md) section 3).
- Verified in a cloud session (2026-11-07): with the key pair in environment variables, `fetch`
  downloaded and unpacked `corpus-stisldem` in 0.76 s, byte-identical file by file to the
  primary machine's. Unverified: the Bearer network secret path in a cloud session (a REST
  read with a Bearer token returned the pinned bytes from the primary machine), and how long
  the setup script takes.

## Amendment 2026-11-27: on-demand archives

A manifest archive may set `on_demand = true` ([#1199](https://github.com/neilsh/stunt-reel/issues/1199)).
A command given no names (`fetch`, `verify`, `pack`, `upload`) leaves it out, so the SessionStart hook's bare `fetch` does not download it and an unpacked one does not fail the hook.
Naming it works as for any archive, and an unpinned one still stops with `has no pin`.
`status` still lists it, as `on demand, not packed` until its first pack, and never fails on it.
The seven `captures-video-<film>` archives are on demand, each `into` the film's `captures-video/<slug>` folder (`vault-ctry`, say): a session that wants a film's video capture runs `mise run cloud-assets -- fetch captures-video-<film>`.
Bare `pack` and bare `upload` skip it too: name it to pack or upload it.

## Amendment 2026-12-16: re-verified caches

Fetch records the sha256 of every extracted file in `.cloud-assets-hashes` beside the pin ([#2608](https://github.com/neilsh/stunt-reel/issues/2608)).
The record file and the pin file stay out of packed archives, as the pin file already did.
On a skip whose pin names the current key, fetch re-hashes every recorded file and skips only when every file exists and matches.
A missing file, a hash mismatch, or a pin without per-file hashes (a legacy pin) is not trusted and is replaced by a fresh download, whose archive sha256 check still applies, writing fresh records; `--replace-unmarked` behavior for folders without a pin is unchanged.
`verify --cache [ARCHIVE...]` checks the data-root folders against their pins and recorded hashes without downloading, network or credentials, reading the data root without modifying it.
It selects archives as `fetch` does, prints one line per archive (`verified`, absent, or the failing invalid pin or record and missing or mismatched file), and exits 1 if any selected archive is missing or fails, including a folder without a pin, a legacy pin without per-file hash records, or an unpinned archive.
`verify` without `--cache` still downloads each archive into a temporary directory and leaves the data root alone.
The SessionStart hook runs `fetch --replace-unmarked`, then `verify --cache`, then the game builds and `SUPERSET.ALL`.
