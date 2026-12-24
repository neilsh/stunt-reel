# Publish cloud archives

The owner publishes, from the primary machine, the archives a cloud session fetches ([Cloud sessions](../cloud-sessions.md), [ADR 0039](../adr/0039-cloud-sessions-fetch-pinned-game-archives.md)).

1. `npx wrangler login` once; `upload` uses that login.
2. `mise run cloud-assets -- pack [ARCHIVE...]` builds into `target/cloud-assets/` and rewrites the pins in `manifests/cloud-assets.toml`.
   A PR that promotes a reference in `research/parity/references.toml` repacks `captures`; a test fails until it does.
3. Commit `manifests/cloud-assets.toml`, then `mise run cloud-assets -- upload [ARCHIVE...]`.
   A bare `pack` or `upload` leaves out an `on_demand` archive, so name it.
   A key names its content, so old commits keep fetching theirs; never delete an object.

A cloud session publishes the same way, with `put` in place of `upload`: `mise run cloud-assets -- put ARCHIVE...` signs with the cloud environment's key pair, which needs write access and the bucket lock first ([Set up the cloud environment](set-up-the-cloud-environment.md#write-access-and-the-bucket-lock), [ADR 0071](../adr/0071-cloud-sessions-upload-to-a-locked-bucket.md)).

A data or asset task's closeout names the store checked: repo pins, the R2 bucket (and how, e.g. a signed HEAD request per key), or the local data root.
