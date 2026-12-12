# Cloud sessions upload to a locked bucket

## Status

proposed 2026-12-12 for [#2133](https://github.com/neilsh/stunt-reel/issues/2133); the owner chose a read-write cloud key on the existing bucket, behind a bucket lock, on 2026-12-12.
It amends [ADR 0039](0039-cloud-sessions-fetch-pinned-game-archives.md), under which the cloud key reads only and only the owner uploads.

## Context

Under ADR 0039 a cloud session holds a read-only key for `stunt-reel-internal-assets`, and only the owner uploads, from the primary machine with `wrangler login`.
Work that makes game-derived files in a cloud session therefore has no way to the bucket: the files cannot go through git ([AGENTS.md](../../AGENTS.md) directive 1), and the container is reclaimed afterwards.
The community-film videos of #2133 take a day or more recorded one after another on the primary machine (its run of 2026-12-12 took 9 to 62 minutes a film), but cloud sessions record them too (`capture-video`, 105 s for `flmonly-carrier` on 2026-12-11; [work folder](../../work/2026-12/2133_community-captures/README.md)), so several sessions could share the queue if they could hand their videos back.

## Decision

* **The cloud key reads and writes.**
  The cloud environment's key pair becomes an R2 token of Object Read & Write on `stunt-reel-internal-assets` alone.
  `mise run cloud-assets -- put <names>` PUTs each packed archive at its pinned key, signed with that pair as `fetch` signs its reads; `upload` stays the owner's path with `wrangler login`.
* **A bucket lock keeps what is pinned.**
  Keys already name their content, so no upload ever needs to replace an object.
  The bucket gets lock rules of indefinite retention on the prefix `v2/` and on the full key of each `v1/` archive the manifest pins, so no token, the owner's included, can overwrite or delete them while the rule stands.
  The handbook kit under `v1/` stays outside the lock, since [ADR 0067](0067-the-handbooks-free-player-kit-is-hosted-in-a-public-bucket.md) lets its object be deleted to take the kit down; a later `v<N>/` prefix gets its rule when the manifest first uses it.
* **Pins land by pull request.**
  A session packs, puts, and commits the pins on its branch, as the owner does today; the object is in the bucket before review, but only a merged pin makes sessions fetch it.

## Considered Options

* **A separate staging bucket.**
  The main bucket would stay read-only from the cloud, but the owner would have to copy every object across, which is the step this decision removes.
* **A prefix-scoped key on the existing bucket.**
  R2's API tokens are scoped to buckets ([R2 docs](https://developers.cloudflare.com/r2/api/tokens/)); only its temporary credentials take a prefix, and they expire.
* **Read & write without a lock.**
  Anything in any session, a confused or prompt-injected agent included, could delete the archives every session fetches at start.
* **Keep recording on the primary machine only.**
  No policy change, but a day or more per full video pass.

## Consequences

* Anything in a cloud session can read the pair, so it can add objects and read every object; it cannot change or remove a locked one.
  A stray object under an unlocked key costs only storage, since nothing fetches a key the manifest does not pin; under `v2/` it cannot be deleted until the rule is lifted, so a wrong or unwanted upload there stays until the owner lifts it.
* An object put under a new `v<N>/` prefix, or a new `v1/` key, is unprotected until its rule is added.
* A pin committed before its object is put fails that branch's fetch; the pull request carries both.
* Rotate the token as ADR 0039 says, on any sighting of the secret.
