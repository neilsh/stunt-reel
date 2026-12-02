# Publish cloud archives

The owner publishes, from the primary machine, the archives a cloud session fetches ([Cloud sessions](../cloud-sessions.md), [ADR 0039](../adr/0039-cloud-sessions-fetch-pinned-game-archives.md)).

1. `npx wrangler login` once; uploads use that login, so no write key exists.
2. `mise run cloud-assets -- pack [ARCHIVE...]` builds into `target/cloud-assets/` and rewrites the pins in `manifests/cloud-assets.toml`.
   A PR that promotes a reference in `research/parity/references.toml` repacks `captures`; a test fails until it does.
3. Commit `manifests/cloud-assets.toml`, then `mise run cloud-assets -- upload [ARCHIVE...]`.
   A bare `pack` or `upload` leaves out an `on_demand` archive, so name it.
   A key names its content, so old commits keep fetching theirs; never delete an object.
