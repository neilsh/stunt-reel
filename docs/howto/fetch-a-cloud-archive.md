# Fetch a cloud archive

A cloud session's SessionStart hook fetches every archive not marked `on_demand`; this page fetches the others, and checks what a session holds.
How fetch decides to skip or replace a folder is in [Cloud sessions](../cloud-sessions.md#fetching).

## An on-demand archive

Name it: a bare `fetch` leaves it out.

- **A reference film's video capture**, one archive per film: `mise run cloud-assets -- fetch captures-video-<film>` (for example `captures-video-ctry`) unpacks `capture.avi` and `meta.json` (and `stream.mkv` and `stream.json`) into `captures-video/<slug>/` of the data root (`captures-video/vault-ctry/` for `captures-video-ctry`).
- **The primary machine's patched install**: `mise run cloud-assets -- fetch corpus-patched-retail` unpacks its `builds/patched` into `builds/patched/` of the data root.
  No task reads that folder ([harness setup](../harness-setup.md)).
- **The community sets**, `BOMBING.SET` among them: `mise run cloud-assets -- fetch corpus-community-sets` unpacks them into `corpus/siarchive/Misc/Sets/`.
- **The community films**: `mise run cloud-assets -- fetch corpus-community-films` unpacks the `.FLM` files under `corpus/siarchive/Films/` into that folder; `corpus-community-films-all` holds them and the `.ALL` archives, and is an alternative, not an addition: fetching either replaces the folder whole.
  A batch survey (`mise run batch-parity`) wants `corpus-community-films-all`: its `archive` stage skips a film with a same-stem `.ALL` beside it, and with `.FLM` files alone it asks `film:archive make` for the 102 films with custom shapes, which it refuses ([`driving.md`](../../research/makeone-exe/driving.md) § 11).
- **The shape catalog**: `mise run cloud-assets -- fetch catalog-shapes` unpacks it into `catalog/shapes/` ([Catalog the stock shapes](catalog-the-stock-shapes.md#pinned-catalog)).
  It is not pinned until its first pack is committed.
- **A community film's frame capture** from that survey, one archive per film: `mise run cloud-assets -- fetch captures-<slug>` (for example `captures-twars2-p`) unpacks its `frames/`, and its `archives/` when `film:archive make` built the film's `.ALL`, into `captures/<slug>/`; `captures-video-<slug>` holds the film's video where one was recorded.

An archive name may be a pattern: `mise run cloud-assets -- fetch 'captures-*'` fetches every per-film capture and video, the reference films' videos included, and `'captures-flmonly-*'` one family's captures.

## When fetch fails

- `has no pin`: the archive has no pin in the manifest, which stops `fetch`.
- Exit 2: `R2_ACCOUNT_ID`, or one half of the key pair, is unset.
- A 403: the key pair or the network secret cannot read the bucket ([Set up the cloud environment](set-up-the-cloud-environment.md#the-token)).

## Check what a session holds

- `mise run cloud-assets -- status` shows each pin and what its folder holds, reading nothing remote.
- `mise run cloud-assets -- verify [ARCHIVE...]` downloads each pinned archive (every archive not marked `on_demand` when none is named) into a fresh temporary directory, signed as `fetch` signs it, checks its sha256 and that it unpacks, prints one line per archive (`verified`, or the failing step and its error) and deletes the directory.
  It never reads or writes the data root, and exits 1 if any archive fails, 2 if the R2 variables are unset.
  Use it to check a new or resumed cloud environment.
- `mise run cloud-assets -- verify --cache [ARCHIVE...]` instead checks the data-root folders against their pins and recorded per-file hashes without downloading, needing no credentials or network, and never modifying the data root.
  It selects archives as `fetch` does (named ones, or every archive not marked `on_demand`), prints one line per archive (`verified`, or `FAILED` naming the absent folder, the invalid pin or record, or the missing or mismatched file) and exits 1 if any selected archive is absent or fails, including a folder without a pin, a legacy pin without per-file hash records, or an unpinned archive.
  The SessionStart hook runs it after `fetch --replace-unmarked` and before `game-builds`.
