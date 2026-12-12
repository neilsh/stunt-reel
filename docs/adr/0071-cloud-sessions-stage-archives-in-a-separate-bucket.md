# Cloud sessions stage archives in a separate bucket

## Status

proposed 2026-12-12 for [#2133](https://github.com/neilsh/stunt-reel/issues/2133); the owner chose a staging upload key on 2026-12-12.
It amends [ADR 0039](0039-cloud-sessions-fetch-pinned-game-archives.md), under which no long-lived write key exists and only the owner uploads.

## Context

Under ADR 0039 a cloud session holds a read-only key for `stunt-reel-internal-assets`, and only the owner uploads, from the primary machine with `wrangler login`.
Work that makes game-derived files in a cloud session therefore has no way out: the files cannot go through git ([AGENTS.md](../../AGENTS.md) directive 1), the primary machine cannot read the project's shared files, and the container is reclaimed afterwards.
The community-film videos of #2133 take 24 to 33 hours recorded one after another on the primary machine, but cloud sessions record them too (`capture-video`, 105 s for `flmonly-carrier` on 2026-12-11), so several sessions could share the queue if they could hand their videos back.

## Decision

* **A separate staging bucket.**
  Cloud sessions may write one bucket, `stunt-reel-staging`, in the same account, with an R2 token of Object Read & Write on that bucket alone.
  Its key pair sits in the cloud environment as `R2_STAGING_ACCESS_KEY_ID` and `R2_STAGING_SECRET_ACCESS_KEY`, beside the read pair, which stays read-only.
* **Stage, then promote.**
  A session packs as usual, so the manifest pins the archive's content key, and `mise run cloud-assets -- stage <names>` puts each packed file at that same key in the staging bucket.
  The session commits the pins on its branch.
  The owner runs `mise run cloud-assets -- promote <names>` on the primary machine: it reads each object from staging with their `wrangler login`, checks it against the pin and puts it in `stunt-reel-internal-assets`.
  Nothing in `stunt-reel-internal-assets` is written from a cloud session, and its objects are still never overwritten or deleted.
* **Staging is a waiting room.**
  No fetch reads the staging bucket, and a pin is merged only after its object is promoted, so every merged pin keeps naming an object in the main bucket.

## Considered Options

* **A write key on `stunt-reel-internal-assets`.**
  Simplest, but anything in any session could overwrite or delete the pinned archives every branch fetches.
* **A prefix-scoped key on the main bucket.**
  R2's API tokens are scoped to buckets ([R2 docs](https://developers.cloudflare.com/r2/api/tokens/)); only its temporary credentials take a prefix, and they expire, so a long-lived key in the cloud environment would still reach the pinned archives.
* **Hand files over through the project's shared files.**
  The primary machine cannot read them.
* **Keep recording on the primary machine only.**
  No policy change, but a day per full video pass.

## Consequences

* Anything in a cloud session can read the staging pair, so it can write, overwrite or delete staging objects and read what is staged there; it reaches no other bucket.
  `promote` checks every object against its committed sha256, so a tampered object fails there and is never pinned in the main bucket.
  Rotate the staging token as ADR 0039 rotates the read token.
* Staged objects are game-derived; the staging bucket stays private, and objects there may be deleted once promoted.
* A branch whose pins name unpromoted objects fails its fetch until the owner promotes them, so the pull request that adds the pins merges after the promotion.
