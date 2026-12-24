# The web player hosts community film scripts

## Status

accepted 2026-12-11 (proposed the same day) for [#2414](https://github.com/neilsh/stunt-reel/issues/2414), step 3 of the [film picker plan](../../work/2026-12/2129_web-player/plan-film-picker.md); the owner chose hosting by collection, scripts first, staging from the pinned archive and initials only in the plan's [decisions](../../work/2026-12/2129_web-player/plan-film-picker.md#decisions) (2026-12-10 and 2026-12-11).
It replaces D5 of the [web player plan](../../work/2026-12/2129_web-player/plan.md#decisions) (a community film only with its author's permission).
Once the deploy first serves a script it amends `NOTICE.md` § Distribution terms of the player, `corpus/README.md`'s statement that the project neither links, hosts nor redistributes community files, and [ADR 0067](0067-the-handbooks-free-player-kit-is-hosted-in-a-public-bucket.md)'s exclusion of community films from what the site serves; the pull request that adds the staging edits those three files.

## Context

The web player plays the handbook's two demo films and any film a visitor drops on it.
The community archive the project studies holds 394 distinct non-Disney films, 296 of which need no `.ALL` and play on our open models.
The handbook's Chapter 8 says the files a film is passed on with "may be copied and distributed freely, as can the films you've created" ([`NOTICE.md`](../../NOTICE.md) § Distribution terms of the player).
That is one sentence in a 1992 manual, not a licence; it speaks for the publisher, and each film is also its author's work.
D5 asked each author's permission, but most authors cannot be reached three decades on, so D5 would host almost nothing.
A readme pass over the archive on 2026-12-11 (the owner's machine, every readme in the archive's `Films/READMES/` and beside the films, plus the curator's inventories) found:

* no readme that forbids passing its film on or sets a condition on it;
* 120 readmes silent on it, two that invite sharing, and 299 films with no readme;
* the curator's archive readme asking that the archive be shared "as widely as possible" and offering to remove any file on its author's request.

## Decision

* **What is hosted.**
  The `.FLM` scripts of non-Disney community films that need no `.ALL`, byte for byte as the archive holds them.
  Disney's films are never hosted, matched by hash, not name (five Disney films sit under other names).
  `.ALL` archives are a later step, under their own decision.
* **Where from.**
  The Pages deploy reads the pinned `corpus-community-films` archive from the private bucket with the read-only token it already uses for the kit, and writes each hosted script into the site as `films/v1/<id>.flm.gz`.
  The bucket is never written; only the site copy is public.
* **Which films.**
  The committed catalogue (`data/films/catalogue.csv`, #2413) marks each film hosted or held, and is the allow-list the deploy stages from.
  A committed held list names films kept off the site: any whose readme forbids passing it on, any an author or the curator asks to remove, and any whose provenance is unclear.
  A test fails the build if a hosted film matches a Disney hash or a held id.
* **Unmodified.**
  Each file is gzipped for transfer only; the page inflates it and checks its sha256 against the catalogue before playing it.
* **Credit and privacy.**
  The library shows a film's title, year and its creators' initials, never a full name or email; initials come from the curator's inventory and the readmes, and are removed on request.
* **Takedown.**
  The player names a contact.
  A request adds the film to the held list; the next deploy drops the file, and the page deletes a cached copy the catalogue no longer lists.
  No git history is rewritten, since the repository never holds the bytes.

## Considered Options

* **Keeping D5** (each author's permission).
  The safest reading, but most authors are unreachable, so the library would stay empty.
* **Hosting nothing; visitors bring their own files.**
  Leaves the archive's films to the few who have it, and the owner ruled out manual download and unzip.
* **A new bucket object per film, uploaded from the owner's machine.**
  Needs write access CI lacks and a second copy of the scripts; staging from the pinned archive needs only read access.
* **Collection zips.**
  The same bytes in fewer requests, but a visitor fetches a whole collection to watch one film, and a takedown rebuilds the zip.

## Consequences

* About 296 films, 17 MB gzipped, play in the browser with no files of the visitor's own and no game bytes.
* The project relies on the handbook's grant and the archive's sharing for these files, and stays ready to remove any of them; a complaint to GitHub could take down the whole Pages site, a risk the kit already carries.
* The held list and the Disney-hash test are the guards; a film added to the archive is not hosted until the catalogue marks it.
* A few films use third-party music or song audio (Arbor Day, Flag Day, YODA); scripts carry no sound, so this matters only for the later `.ALL` decision.
