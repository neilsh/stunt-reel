# Plan: picking community and retail films in the web player

Issue [#2129](https://github.com/neilsh/stunt-reel/issues/2129).
Written 2026-12-10 by Opus for the owner's request in the project thread, reviewed twice by Fable, and decided by the owner on 2026-12-11: every question under [Decisions](#decisions) as recommended, with creators shown by initials only.
The working copy is the project's Claude Doc; this file is the record.

Visitors pick films from a library in the player, which downloads each film on demand and caches it in the browser.
Nobody downloads or unzips an archive by hand (Neil, 2026-12-10).
The first release hosts only the `.FLM` scripts of stock-only films and draws them with our open models (Neil, 2026-12-10).
That is 296 films in about 17 MB gzipped, with no game bytes.
Its two open risks are the look of the open models and their memory use in a browser; both are measured before the library ships.
Films' own `.ALL` archives follow as a second tier, for the original look and the 98 custom-shape films.

## Where it stands

The player at `/stunt-reel/player/` plays the two kit films, or one dropped `.FLM` with its `.ALL` (checked on `main` at `3eb4035`).

- **Film choice** is a two-option `<select>` (CTRY, INTRO) plus a drop that takes the first `.FLM` and first `.ALL` it sees (`site/src/player/main.ts`, `drop`).
- **The kit** is fetched from our site, checked against its sha256 pin and unzipped in memory ([ADR 0067](../../../docs/adr/0067-the-handbooks-free-player-kit-is-hosted-in-a-public-bucket.md)).
  It stays as it is, with CTRY and INTRO on their own `.ALL` by default (D12).
- **Open models**: the wasm module exports the fit and its postcard handoff ([ADR 0068](../../../docs/adr/0068-the-web-player-fits-open-models-in-a-worker.md), PR 2374).
  The page has no worker, no open-asset zip and no way to load a film without an `.ALL`: `load_film` and `Kit::scene` both require one.
  So a film without an `.ALL` does not play yet; that part of #2136 has not started.
- **A film on open models needs nothing from an `.ALL`.** The open models bring their own explosion and smoke cels and palette; the kit brings the island and the credits font.
- **Shapes from game files**: `stunt_scene::assemble` builds a scene from a game's `RES` bytes (`ShapeFiles::Res`), but the wasm crate does not export it.
- **Browsers**: Chrome draws on every machine measured, Firefox was measured in #2176 (the web player journal has its result), and Safari (#2177) is untested.
- **Issues that touch this**: #2136 (first public player), #2137 (film links, remembered films, gallery), #2138 (self-hosting, offline, game folder), #2133 (captures), #2247 (sound, closed).
  #2220 (open-model memory) and #2272 (open-model audit) are closed; their results are used below.
- **Earlier decisions**: D7, D9 and D12 of the player plan stand.
  D5 (host a community film only with its author's permission) is replaced, in a new ADR.
  #1928's D3 (a film with an `.ALL` plays on it) holds again once the archives tier is live.

## Films and collections

Leaving out Disney's films, the archive holds 394 distinct films with actors: 248 with their own `.ALL` and 146 without.

| Collection | Distinct films | With own `.ALL` | Stock-only | Stock-only scripts, raw | Gzipped | Archives, raw |
| --- | --- | --- | --- | --- | --- | --- |
| `FLMOnly` | 139 | 0 | 139 | 27 MB | 6.5 MB | None |
| `FLMUsnd` (5 packages) | 7 | 0 | 7 | 4 MB | 1.0 MB | None |
| `NewPLAY` | 101 | 101 | 74 | 20 MB | 4.0 MB | 83 MB |
| `OldPLAY` | 56 | 56 | 52 | 14 MB | 2.8 MB | 43 MB |
| `MultiFLM` (17 packages) | 97 | 97 | 27 | 16 MB | 3.0 MB | 156 MB |
| All, each film once | 394 | 248 | 296 | 79 MB | 17 MB | 270 MB |

- **Counts** come from today's `corpus-community-films-all` cloud archive; six films sit in two folders and count once in the last row.
  The archive's `NEW/Films/` (20 files) and `READMES/` (53 files) are not in it.
- **Disney's films** are 10 distinct films in 15 files, in the `NewPLAY` and `OldPLAY` vaults.
  Five of those files carry other names (`DINTRO`, `SINTRO`, `DPLANES`, `SPLANES`, `HIGHWAYS`), so Disney's films are matched by hash, never by name.
- **Unknown source**: other vault films, such as `BRETT` and `SIDEM1D`, may be Disney's too.
  Step 1 sorts them by hand, and unsorted films stay unhosted.
- **Damaged files**: `SR71FLM.FLM` and `MultiFLM/UFOAct2/BRIEFING.ALL` are cut short; `POST` and `YTINTRO` have no actors.
- **Name clashes**: `X.FLM`, `BOMBING.FLM` and `CARRIER.FLM` each name two different films; objects are named by hash, so names never collide.
- **Same script, two archives**: `SIDEM1D` and `SIDEM1S` share one `.FLM` with different `.ALL`s, so the catalogue lists each name and `.ALL` under one hash.
- **Sizes**: a stock-only script has a median of 143 kB raw and 31 kB gzipped (356 kB at most).
  An `.ALL` has a median of 809 kB and 4.3 MB at most.

## Hosting and licensing

The kit and the community collections are hosted; Disney's films and game files never are.

| Source | Basis | Hosted by us |
| --- | --- | --- |
| Demo kit | Handbook grant, ADR 0067 | Yes, as today |
| Community scripts (`.FLM`) | The same grant: the listed files "may be copied and distributed freely, as can the films you've created" (`NOTICE.md`) | Yes, by the new ADR |
| Community archives (`.ALL`) | The grant lists a film's `.ALL`, which holds copies of game shapes | Later, whole and unmodified (Q5) |
| Disney's retail films and `RES`, wherever found | Disney's copyright | Never; only from the visitor's own files |
| Catalogue: hashes, names, lengths, shape ids | Facts about files, like `manifests/all/` | Yes |
| Catalogue: titles, years, creator initials | The archive's readmes and the curator's inventories | Yes, initials only (Q3) |

- **What the grant is**: one sentence in a 1992 manual, not a licence, as `NOTICE.md` says.
  It speaks for the publisher; each film is also its author's work, and we have not asked the authors.
- **Safeguards**: files unmodified (gzip is undone before the hash check), and credit as each readme gives it.
  A readme that forbids passing a film on keeps it unhosted.
- **The readme check needs files a cloud thread lacks.** Neil packs `READMES/` and the two inventories as a private cloud archive, one command on Legion; step 3 reads them.
- **Takedown**: the page names a contact.
  A request adds the film's id to a committed held list; the next deploy drops the file, and the page deletes any cached copy.
  That takes one deploy plus Pages' ten-minute cache, with no git history to rewrite.
- **The new ADR also amends** `NOTICE.md`, `corpus/README.md` ("neither link, host nor redistribute") and ADR 0067's line leaving community films out.
- **A complaint to GitHub can take down the whole Pages site**, not one film; the kit already carries that risk.
- **Creators are private people**: so the catalogue shows only initials (Q3), never a full name or email, and removes them on request.

## Storage, download and cache

Every hosted film is an immutable object named by its hash, so a cached copy is never stale and is checked on arrival.

- **No new upload for the scripts** (Q4): the private bucket already holds every script as the pinned archive `corpus-community-films` (18.6 MB).
  The Pages deploy fetches it as it fetches the kit, and writes only the films the catalogue marks hosted, each checked by hash.
  A test fails the build if a hosted id matches a Disney hash or a held id.
- **Objects**: `films/v1/<id>.flm.gz` on our own site, so no domain or CORS rule is needed.
  Pages serves unknown file types uncompressed and sets no headers, so we gzip the files ourselves.
- **Per-film files, not collection zips**: one gzipped file per film lets a visitor fetch 31 kB to watch one film, lets a takedown drop one film without rebuilding anything, and caches per film.
  A collection zip would be the same bytes in one request, but the page would fetch the whole collection (6.5 MB for `FLMOnly`) to play one film, or need a new reader that pulls one entry out of a remote zip.
  "Download all" loops over the per-film files instead, a few hundred small requests over one HTTP/2 connection.
- **Download**: choosing a film fetches about 31 kB, inflates it with the browser's `DecompressionStream`, and checks the sha256 against the catalogue.
- **Why gzip, not zstd**: zstd saves 4 MB on all scripts (19 MB against 23 MB).
  Chrome and Safari have no zstd in `DecompressionStream` (MDN data, read today), so it would need a decoder in the wasm.

  | Files (distinct) | Raw | Deflate 9 | zstd 19 | zstd 19, trained dictionary |
  | --- | --- | --- | --- | --- |
  | All scripts | 125 MB | 23 MB | 19 MB | 19 MB |
  | The 296 stock-only scripts | 79 MB | 17 MB | not tried | not tried |
  | 253 `.ALL`s, whole (5 are Disney films under other names) | 273 MB | 194 MB | 187 MB | 164 MB |
  | Their distinct chunks | 109 MB | 96 MB | 96 MB | not tried |
- **Cache**: the page keeps each fetched file in Cache Storage, keyed by id, and asks for persistent storage.
  A film played once plays offline later; a "Cached" badge marks it, and "Clear cached films" shows the space used.
  There is no size cap: everything hosted is 17 MB now and about 210 MB with whole archives.
- **Cache and change**: a film's bytes never change, so new open models or a new catalogue never invalidate a cached film.
  The catalogue JSON is content-named and referenced from the page, which Pages caches for ten minutes.
  On load the page deletes cached films that the catalogue no longer hosts.
- **Download all**: one button fetches all 296 scripts (17 MB) for offline play; #2138's service worker can later serve the same cache.
- **Costs**: visitors download from Pages, not R2.
  Pages allows a 1 GB site and about 100 GB of traffic a month (from GitHub's documented limits, not rechecked for this plan).
  R2's free tier covers 10 GB and 10 million reads a month (both from memory, not rechecked).

## The catalogue

One committed table, `data/films/catalogue.csv`, written by a new `stuntreel film-catalogue` command, holds one row per distinct `.FLM` hash.
It is also the hosting manifest: there are no separate collection manifests.
The site build turns it into a content-named JSON file with a schema version.

| Column | From | Used for |
| --- | --- | --- |
| `id` (first 16 hex of the sha256), `sha256`, `flm_bytes`, `gz_bytes` | The file | Object name; `?film=<id>` links; the hash check; download size |
| `names` (file name, folder, paired `.ALL` hash and size each) | Paths in the corpus | Listing; pairing; the archives tier |
| `collection`, `source` (kit, community, disney, unknown) | Folder; kit pin and `manifests/all/` hashes, then by hand | Grouping; what may be hosted |
| `ticks`, `cuts`, `explosions`, `titles` | `stunt_player::events` | Length and a sense of the film |
| `shapes` (stock ids), `custom` (count) | `film-shapes` | Which shape sources can draw it |
| `title`, `author`, `year` | The film's own credits, then readmes and inventories; author as initials only (Q3) | Listing; empty where unknown |

- **Hosted is derived**: a film is hosted when it is a community film, stock-only, loads, and is not on the held list.
- **Load status lives in its own file**, with the commit it ran on, because open models change weekly and facts about files do not.
  One task loads every stock-only film on open models, draws one frame, and records ok or fails with the error.
- **The sweep fits a cloud thread.** Three films took 7 to 9 s each here, one software-drawn frame included, at a 1.2 GiB peak.
  So 296 films take about 12 minutes on four cores.
  That was on the clean-room island; the kit island is untimed.
- **It walks the corpus itself**, not `films.csv`, which mangles `FIND&HIT.FLM` and counts duplicates twice.
- **CI needs no corpus**: the command is tested on synthetic fixtures.
  CI checks that the table parses, ids are unique and match their hashes, and no hosted row is Disney's or held.

## Which shapes draw each film

Each film draws from the best source present; a "Shapes" control appears once a film has more than one.

1. **The film's own `.ALL`**, from the archives tier or the visitor: the pixel-parity path (#1928's D3, D12).
2. **The visitor's game `RES` files**, for a stock-only film, once the game folder lands (step 5).
3. **Open models**, for a stock-only film: needs no download beyond the script.
   This is the only source in the first release.
4. **Boxes**, for a custom shape with no `.ALL`, with a note; no hosted film needs this.

The island always comes from the kit's `PLAYONE.EXE`.

## Open-model quality

The first release shows every film on stand-in models, and the audit says most films will show some wrong ones.

- **Coverage is nearly complete**: 777 of the 787 stock ids these films use have a model row.
  The other ten touch 198 films; eight are weapon, explosion and smoke shapes, and step 1 confirms how each draws.
- **Quality is not**: #2272 graded 2,071 rows as 1,011 ok, 818 wrong-look, 129 wrong-kind and 113 unsure.
  Of the 296 films, 160 use at least one wrong-kind shape and 12 use only shapes graded ok.
  The median film has 31% of its shapes graded ok; 66 fix issues (#2298 to #2363) are open.
- **So the page says so**: a standing note reads "drawn with stand-in models, not the original shapes".
  A short "Start here" list holds films checked by eye from step 1's contact sheets (Q2).
- **The 150 stock-only films with an `.ALL`** give game-beside-open sheets with `open-compare`, which rank the worst films and shapes.

## Loading, memory and the 1 s rule

A film switch must cost at most 1 s on the page's thread once the file is cached.
The fit stays a once-per-visit job in the worker (ADR 0068).

- **Memory is the main risk, and it is unmeasured in a browser.** The plan's budget is 512 MB of wasm heap plus GPU.
  Natively, after #2220's fixes, a film on the kit island with open models peaks at 0.9 to 1.7 GiB (CTRY, INTRO, SZ3).
  The cost is the island and the models, not the film, so it applies to every film in the first release.
- **Step 2 measures it in Chrome first**, on CTRY, INTRO and one busy community film.
  If it is over budget, Neil chooses between a higher budget and more sharing (#2263) before the library ships.
- **Time per film**: natively the scene build took 0.24 to 0.29 s and the world build 0.12 s on the clean-room island.
  Step 2 times the same loads in Chrome; if any exceeds 1 s, the film load moves to the worker.

## The library

A "Films" button opens a plain HTML `<dialog>` with a searchable table of every film; the `<select>` stays for films already loaded.

- **Rows**: name, collection, length, download size (or "Cached") and status, plus title, creator initials and year.
  A film's other names show as "also in `NewPLAY`".
- **Filter and sort**: a search box; collection buttons (Start here, All, Demo, and the five folders); sort by name, length or size.
- **Playing**: clicking a row downloads, checks, caches and plays it.
  The 98 custom-shape films are listed as "Needs its archive, coming later"; films that fail to load are greyed out with the reason.
- **Links**: choosing a film sets `?film=<id>`, and a link plays the film straight away.
- **A missing file** (a deploy without R2 secrets, or a takedown) shows "not available", not an error.
- **Disney's films** appear as "Add your own copy" rows only when your own files land (step 5); CTRY and INTRO stay under Demo.
- **Desktop only at first**: memory makes phones unlikely.
- **Not planned**: thumbnails, ratings, comments, and a native-window picker (UI direction of 2026-12-10).

## Later: community models

A later option (Neil, 2026-12-10) is to extract only the authors' own custom shapes from the community `.ALL`s and use them without the game's stock shapes.

- **What it unlocks**: the 98 custom-shape films could play with their own custom models and open models for every stock shape, with no Disney bytes hosted.
- **Two forms**:
  1. *New `.ALL`s*: a rebuilt archive holding only the film's custom chunks, read by the existing `.ALL` path, with stock ids falling through to open models.
  2. *Like open models*: custom shapes become a community-model table and files beside `data/open/`, keyed by film or package, which the player loads like any open model.
- **Questions to settle then**: which chunks are custom (ids outside the stock catalogue), their size (unmeasured), whether a custom shape depends on a stock one (shared palettes, sprites, sounds), and the basis.
  These are derived extracts, which ADR 0067 set aside for the kit, so they need their own ADR; the authors' own shapes are their work, and the grant names the `.ALL` whole, not its parts.
- **Not in this plan's steps**: it follows the archives tier (step 6), or replaces it if Neil prefers hosting no stock shapes at all.

Custom-shape ids are not unique across films (measured 2026-12-10 on every distinct `.ALL` in the community archive, 260 of them, a wider set than the 253 above): of 779 custom ids, all in `0x4202` to `0x7EC8`, 375 occur in one archive, 242 recur with identical bytes, and 162 mean different shapes in different archives (`0x7E06` holds 16 different shapes across 19 archives).
So community models are keyed by the chunk's content hash, with each film's manifest mapping its ids to hashes; per-film `.ALL`s avoid the clash by carrying their own ids.

## Steps and issues

Step 2 is the critical path and the largest unknown, so it starts first.

| Step | Issue | Depends on | Tier and model |
| --- | --- | --- | --- |
| 1 | Catalogue and sweep: `stuntreel film-catalogue`, the committed table, the source pass by hand, the load sweep, one still per film as contact sheets, a bug per kind of failure | Nothing | Medium, Opus at medium, cloud thread |
| 2 | Open models in the player (#2136's part): the open-asset zip built with the site, the worker, a load path with no `.ALL`, the swap-in, the D12 toggle, the licences and credits page, memory and timings in Chrome | Nothing; runs beside step 1 | Heavy, Opus at high |
| 3 | Hosting the scripts: the ADR replacing D5, the readme check, the held list, deploy staging from the pinned archive, a post-deploy check of every object, the takedown note | Step 1; the readmes archive from Neil | Medium, Opus at medium; fresh review |
| 4 | Library: dialog, fetch, gunzip, hash check, Cache Storage, `?film=` links, the stand-in note, Start here | Steps 2 and 3 | Medium, Opus at medium |
| 5 | Your own files and the game folder (moved from #2138), with Disney's rows | Step 4 | Medium, Opus at medium |
| 6 | Archives tier: hosted `.ALL`s and the Shapes control | Step 4; Q5 and Q6 | Medium, Opus at medium |
| 7 | Titles, years and creator initials | Step 1; Q3; the readmes archive | Light, Haiku |

- **What step 4 ships**: 296 stock-only films on open models, 139 of them from `FLMOnly`, less any that are held or fail to load.
- **What waits for step 6**: the 98 custom-shape films and the original look for the 150 stock-only films that have an `.ALL`.
- **Why scripts first**: 17 MB instead of about 210 MB, no game bytes on our site, and open-model work the player needs anyway.
  The cost is the look, as above.
- **Tests**: the page's catalogue, fetch, check and cache code are plain modules tested without WebGPU.
  A native test loads a synthetic film with no archive on open models; `check-wasm` covers the new export.
- **Existing issues change**: #2136 keeps its scope, and step 2 is its open-model part.
  #2137 loses film links, remembered films and the gallery to step 4; #2138 loses the game folder to step 5.
- **Each step's PR posts screenshots** of the library and of a film playing.
- **Not planned here**: sound (#2247), thumbnails, and community parity (#2133).

## Decisions

Decided (Neil, 2026-12-10): hosted collections by folder, in two tiers; download on demand with a browser cache; scripts first.
The kit films stay as they are.

Defaults (Neil agreed, 2026-12-11):

- Scripts are served from Pages like the kit, gzipped, one file per film.
- The page caches every film it fetches, with a Clear button and no cap.
- Disney's films are never hosted, and are listed only once your own files can play them.
- Game shapes come before open models when a game folder is present; a custom shape with no `.ALL` draws as a box.
- The game folder comes after the library (step 5), not in #2138.

| # | Question | Options | Recommended |
| --- | --- | --- | --- |
| Q1 | Which scripts go live first? | (a) `FLMOnly` only (139 films that never had an `.ALL`); (b) all 296 stock-only scripts; (c) only films with no wrong-kind shape (136) | **(b)**: decided (Neil, 2026-12-11): 17 MB in all, and films with an `.ALL` give game-beside-open sheets. Unsorted vault films and readme refusals stay held either way |
| Q2 | How does the first release present the open-model look? | (a) one standing note; (b) the note plus a hand-checked "Start here" list shown first; (c) hide films with wrong-kind shapes | **(b)**: decided (Neil, 2026-12-11): honest about stand-ins, and a first visit lands on films that look right. (c) hides 160 films for faults the fix issues will remove |
| Q3 | Does the catalogue carry titles, years and author names? Most films title themselves: 340 of 407 distinct films (Disney's included) show on-screen credits, and the first card is often the title ("The Chase", "Back Stab") | (a) file names only; (b) a title taken from each film's own credits, checked by hand, and years and creator initials from the readmes after a note to the curator; (c) everything, without asking | **(b)**: decided (Neil, 2026-12-11), with creators shown by initials only: titles from the films' own credits, checked by hand, and each creator's initials from those credits or the readmes, never a full name or email. It does not block the release |
| Q4 | How do the scripts reach the site? | (a) the deploy stages them from the pinned `corpus-community-films` archive, filtered by the catalogue; (b) a new upload tool writes one bucket object per film, and you upload on Legion | **(a)**: decided (Neil, 2026-12-11): it needs only read access, which CI already has for the kit: the deploy reads the archive from the bucket and writes the scripts into the Pages site, never into the bucket. A takedown is a one-line commit, and the hosted list is an allow-list with a failing test, since the archive also holds Disney's scripts |
| Q5 | Before step 6: are archives hosted whole or as shared chunks? | (a) whole `.ALL` files, gzipped (192 MB for the 248); (b) shared chunks (96 MB), rebuilt and hash-checked in the page | **(a)**: decided (Neil, 2026-12-11): ADR 0067 rejected derived extracts because they are "no longer the files the grant lists", and bare stock-shape chunks are that. (b) also means a median of 339 fetches per film |
| Q6 | Before step 6: where are archives served from? | (a) Pages (about 210 MB of the 1 GB limit, and each deploy pulls 160 MB from R2); (b) the bucket through a custom domain with CORS | **(b)**, decided (Neil, 2026-12-11): Neil sets up a Cloudflare subdomain on the bucket before step 6; archives are uploaded with his wrangler login |
