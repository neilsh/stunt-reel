# The handbook's free player kit is hosted in a public bucket

## Status

proposed 2026-12-06 for [#1918](https://github.com/neilsh/stunt-reel/issues/1918); the owner chose the kit's contents, its form and a separate public bucket in the project thread, recorded in the [plan's decisions](../../work/2026-12/1918_playone-dist/plan.md#decisions).
When accepted it amends `SPEC.md` § 1 principle 1 and `[I7]`, AGENTS.md directive 1, `README.md`'s statements that no game assets are distributed, and `NOTICE.md` § No game assets and § Distribution terms of the player: the project distributes these files from the bucket, and the repository still commits none of their bytes.
It amends [ADR 0039](0039-cloud-sessions-fetch-pinned-game-archives.md) (its Context's "Game data must not become public" and its rejection of a public bucket) for this kit alone, and adds an amended-by line to its Status; game data the handbook does not free stays in `stunt-reel-internal-assets`.

## Context

The handbook's Chapter 8 lists the files a film is passed on with and says "The files listed may be copied and distributed freely, as can the films you've created" ([`NOTICE.md`](../../NOTICE.md) § Distribution terms of the player).
`PLAYONE.EXE` holds the island: its unpacked image carries the scenery tree, whose ground leaves and coarse ground polygons are the ground the player draws, and the 231 authored anchor records ([`scenery.md`](../../research/formats/auxiliary/scenery.md) § 1, [`world-scene.md`](../../research/playone-exe/world-scene.md) § 2, [`anchorpt.md`](../../research/formats/auxiliary/anchorpt.md) § 1).
Our renderer takes only shapes from a film's `.ALL` ([`superset.md`](../../research/makeone-exe/superset.md) § 1), and today reads the island from FreeFlight's `SIDATA` files (`ANCHORPT.DAT`, `MAP.BIN`, `SCENERY.scn`), which are not ours to distribute.
Once a loader reads the island from the image, the kit's files (the player's image, `PFONT.BIN` for credits text, and a film's two files) are all a render needs; until then a contributor without those files renders only on the clean-room stand-in island, and a web player could not show the real one at all.

## Decision

* **What the kit holds.**
  The demo's own files, unmodified, as Disney distributed them: `PLAYONE.EXE` (the unpatched build, 102,703 bytes), `PFONT.BIN`, `VDATA.BIN`, and `CTRY` and `INTRO` `.FLM` and `.ALL` under `VAULT\`, plus a short `README.md` of ours that lists the contents, quotes the handbook's grant, names the source and carries the project's disclaimer, and makes no claim about running the player in DOS.
  Every game file is one the handbook lists.
  The grant names "the films you've created"; that it covers Disney's own demo films, which Disney itself distributed for viewing with the player, is our inference.
* **What it leaves out.**
  `DRIVER1.BIN` to `DRIVER3.BIN`, which carry a Miles Design copyright string (read from the demo's files, 2026-12-06), so the grant may not have been Disney's alone to give, and which our renderer never loads.
  `SETUP.BAT`, `INSTALL.EXE` and `INSTALL.CFG`, the setup tools the handbook says configure the sound options.
  Archives we link ourselves with `MAKEONE` (the Patch #3 references pin such rebuilds), community films, and every file the handbook does not list.
* **One unmodified `.zip`.**
  The kit is one deflate `.zip` (about 232 KB), the form films and the player were commonly traded in.
  Nothing in it is unpacked, extracted or rewritten; `stuntreel` and a web player unpack the image and read the island at load time.
  No `.exe` URL is served, so a filter that blocks executables by file name does not see one.
* **A separate public bucket.**
  The kit lives in its own public R2 bucket, `stunt-reel-public-assets`, apart from `stunt-reel-internal-assets`, at a content-named key, `v1/playone-dist-<sha256[:16]>.zip`, the suffix taken from the zip's bytes; the zip is built with a fixed file order and timestamps so a rebuild gives the same bytes.
  It is served from the bucket's `r2.dev` URL until a custom domain replaces it.
  `manifests/public-assets.toml` pins its URL, key, sha256 and size; the repository commits the pin, never the bytes.
  Fetching it needs no credentials: a plain HTTPS download, checked against the pin, unpacked into `<data root>/playone-dist/`.
  Taking the kit down is deleting its object, with no history to rewrite; this departs from ADR 0039's rule that objects are never deleted, for this bucket only.
* **The real island when the kit is present.**
  `stuntreel` reads the island from the kit's `PLAYONE.EXE` when it finds `<data root>/playone-dist/`, or the image or zip `--player` names; without the kit, or with `--stand-in-island`, it uses the clean-room island and props.
* **Tests stay synthetic.**
  No test reads the kit; tests of the image reader use a synthetic tree and anchor fixture.

## Considered Options

* **Committing the files to the repository.**
  Simplest to serve from Pages, but every fork and clone carries them, and a takedown needs a history rewrite.
* **Serving derived extracts** (the tree widened to FreeFlight's `.scn` form and an anchor file, with no `MZ` header).
  Smaller and invisible to executable scanners, but no longer the files the grant lists, and a second form to keep in step.
* **The Patch #3 player with our rebuilt archives.**
  It matches the parity references, but the rebuilds are linked from retail `RES` files the grant does not free; a demo-archive render scored within 0.002 of a render from every stock shape (CTRY and INTRO, 2026-11-06, [`superset.md`](../../research/makeone-exe/superset.md) § 1), and the scenery tree is byte-identical in both builds.
* **`.tar.zst`.**
  About 14% smaller (about 199 KB against 232 KB), but a browser needs a zstd decoder, which a `.zip` does not.
* **Including the Miles drivers.**
  The handbook lists them, but they carry a Miles Design copyright string, so the grant may not have been Disney's alone to give, and nothing of ours uses them.

## Consequences

* A contributor without the retail game can fetch the kit and render the stock demo films on the real island once the island loader lands.
* The grant is a 1992 manual's sentence, not a licence; the project relies on it for these files only and stays ready to remove the object.
* The bucket, its `r2.dev` URL, its CORS rule and the upload need the owner's Cloudflare account; uploads keep ADR 0039's owner-only `wrangler login`.
* Cloudflare rate-limits `r2.dev`, so a web player waits for a custom domain; changing the URL changes only the pin.
