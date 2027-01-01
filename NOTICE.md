# NOTICE

**Independent fan project, not sold by us.**

This repository is an unofficial, non-commercial research and preservation project for *Stunt Island* (1992, Walt Disney Computer Software / The Assembly Line).
It is not affiliated with, authorised by, or endorsed by The Walt Disney Company or The Assembly Line.
"Stunt Island" and related marks are trademarks of The Walt Disney Company.

## What the licence covers

The MIT/Apache-2.0 and CC BY 4.0 licences cover only this project's own work in this repository.
They do not cover the game, its files, its name or logos, or the [game-derived data](#game-derived-data) below; none of those are ours to license.

## Names

"Stunt Reel" is this project's name; *Stunt Island* is the game's, and not ours.
None of our licences grants a right to use either name as a brand (Apache-2.0 section 6, CC BY 4.0 section 2(b)(2)).
We ask that a fork or a commercial build use a name of its own, not use the game's name or logos as its branding, and not suggest it is official or endorsed by us or the game's rights holders.
Saying it is built on code from stunt-reel is fine.

## No game assets

No game executables, films, archives, artwork, audio, or manual scans are part of this repository, apart from the credited exceptions below.
`corpus/` is gitignored, and you must supply your own lawfully obtained copy of any retail files.
Tests run offline against synthetic fixtures.

## Distribution terms of the player

The Stunt Island handbook, Chapter 8, "PLAYONE Program" (OCR in `corpus/siarchive/Docs/Manual/SIManual.txt`), lists the files a film is distributed with: `PLAYONE.EXE`, the film's `.FLM` and `.ALL`, `VDATA.BIN`, `SETUP.BAT`, `INSTALL.EXE`, `INSTALL.CFG`, `PFONT.BIN` and `DRIVER1.BIN` to `DRIVER3.BIN`.
It then says: "The files listed may be copied and distributed freely, as can the films you've created. However, all other files that make up the Stunt Island program are copyrighted and it is illegal to distribute them to others."
That is a 1992 statement by the publisher, not a licence text, and it covers only those files.
On the strength of it, the project site serves the demo's own player and its CTRY and INTRO films, unmodified, as one zip (that the grant covers the demo's own films is our inference) ([ADR 0067](docs/adr/0067-the-handbooks-free-player-kit-is-hosted-in-a-public-bucket.md)); our licences add no rights to it, and the project will take it down if asked.
On the same grant, which covers "the films you've created", the site also serves the `.FLM` scripts of stock-only community films (those that bind only the game's stock shapes, so they play on our open models without an `.ALL`), each byte for byte as the archive holds it, gzipped for transfer as `films/v1/<id>.flm.gz` ([ADR 0070](docs/adr/0070-the-web-player-hosts-community-film-scripts.md)).
Each film is also its author's work, and we have not asked the authors: a check of the archive's readmes on the owner's machine (2026-12-11) found none that forbids passing its film on, though most films have no readme, and any film is taken down on its author's or the curator's request ([Take down a hosted film](docs/howto/take-down-a-hosted-film.md)).
Disney's films are never served: the films `data/films/sources.toml` sorts as Disney's are matched by hash whatever their names, and a test fails if one is hosted.
The repository commits the films' hashes and facts about them (`data/films/`), never the scripts.

## Game-derived data

Two small tables are committed because the renderer needs them for format fidelity, and the small data files listed below so the stock films can play without the game's island and shapes.
The tables, the first six data files and the values the `tree.toml`, `ramp.toml`, `flat_tile.toml`, `town_block.toml`, `tower.toml` and `building.toml` entries below list, read from game shapes' faces into open-model rows under the [provenance rule](docs/open-models/provenance.md), are game-derived and are not relicensed by this project:

- `MODE_13H_PALETTE` (768 bytes: 256 RGB triples), the Stunt Island master palette (240 scene entries + 16 UI entries).
  Entries 0–239 were transcribed from the community `SODParse/pal.h` in the Stunt Island Central archive; entries 240–254 are the 48-byte palette `PLAYONE.EXE` loads from its embedded segment `0x1DE7` (image `0x1DE74`, the same bytes as chunk `0x801E`), and entry 255 is the `0x3F` override written by `0x48E0..0x48EF`; each is a 6-bit DAC level shifted left by two ([`research/playone-exe/palette-fade.md`](research/playone-exe/palette-fade.md) § 3).
  It is committed in two places, kept identical so the Rust table cannot drift from its pin: `crates/stunt-core/src/contracts/palette/mod.rs` and the test pin `tests/fixtures/mode13h_palette.json`.
- `SOD_SCALE_TABLE` (18 floating-point entries), the scale table from the community `SODParse/SOD.H` (Dave Palmowski), matching the historical `DECODE.C` implementation.
  It is committed once, in `crates/stunt-core/src/sod/vm.rs`.
- `data/open/features.toml`, `data/open/props/*.toml`, `data/open/prop_assets.toml`, `data/open/packs/*.toml` and `data/open/packs/*/*.toml`, the clean-room open-model island, actor boxes (#1846) and the pack model a shape draws as (#1851, ADR 0069).
  `features.toml` and the `props/` files hold positions, sizes and box extents in metres, worked out once by analysis outside this repository and simplified by hand, and the films' own shape references in `props/`, so a film's actor finds its box; a `props/` row holds a box only where it differs from the `shapes.csv` box, mostly by rounding; `prop_assets.toml` and the `packs/` tables hold shape references, paths to pack models and our own placements (part boxes, turns, tints, district sizes), no game bytes or geometry, beyond the `stunt-gen/tree.toml`, `stunt-gen/ramp.toml`, `stunt-gen/flat_tile.toml`, `stunt-gen/town_block.toml` and `stunt-gen/building.toml` values listed here.
  `stunt-gen/town_block.toml`'s `open` rects say which larger parts of a town tile's footprint the game leaves unbuilt, in twelfths of the box, read by eye from rendered top views of the game shapes (small gaps are left out); the owner approved this (#3602).
  Since #1894, `features.toml` also holds the island's road, motorway and bridge-deck network, its rivers, moat and harbour basins, and its paved lots at reduced resolution: polylines and strips traced once, outside this repository, through the centres of the island's flat road, water and lot placements, snapped to a grid (80 m for motorways, 12 to 48 m for the rest), simplified to within 8 m and given our own widths, so it is the island's layout in outline, not its tiles.
  Beyond those game-derived positions, sizes, each actor shape's bounding box, and where each flat ground tile's colours meet its sides, rounded to 48ths of a side so neighbouring tiles line up (#2306), and the `stunt-gen/tree.toml`, `stunt-gen/ramp.toml`, `stunt-gen/flat_tile.toml`, `stunt-gen/town_block.toml` and `stunt-gen/building.toml` values listed here, they hold no names, shape geometry or bytes of a game file, and no tool that extracts the positions or sizes is committed (`stuntreel shape-boxes`, #2101, measures the boxes from the user's own game files).
  `crates/stunt-gen/src/recipes/flat_tile/mod.rs` repeats the side spans of 0x04CB and 0x04D2 for its two road loop kinds (#2950).
  `crates/stunt-gen/src/recipes/grounds.rs` repeats the layout of the `props/` rows for 0x04C4 and 0x04D0, their side spans included, for its two terminal kinds (#3056).
- `data/open/shapes.csv` (#1928), one row per stock shape id the PLAYONE scenery tree places or a corpus film creates, or a planned `stunt-gen` vehicle family needs for its triangle budget (#2523, #2837, #2838, #3068): the shape's bounding box and lift in metres, measured by `stuntreel shape-boxes` (#2101) from the user's own game files, the colour family the shape catalog reports, our own category for each near scenery shape, and counts of corpus films whose actors touch the shape.
  `films_create` (#2280) counts, for each id, the distinct films of `data/films/catalogue.csv` that create it, those that override it with a custom asset included, written by `mise run shape:tables -- created` from that file; ids and counts only.
  The owner confirmed bounding-box sizes only, as game-derived functional data like the `props/` boxes; it holds no names, vertices, faces or bytes of a game file.
  Two counts join them as the inputs of a replacement model's triangle budget (#2394), which the owner also agreed (Q-E): `tris`, the shape's surface triangle count, measured by `stuntreel shape-boxes` from the user's own game files, and `near`, how many times the island's scenery tree places it near, counted by `mise run shape:tables -- island --update-near`.
- `data/open/far-shapes.csv` (#2918), one row per far stand-in shape id in PLAYONE's scenery tree: the ids of the finer shapes its nodes replace it with, how they relate and how many places it stands, all read by `mise run shape:tables -- far` from the freely distributed kit's `PLAYONE.EXE`; the owner agreed to commit it (2026-12-22).
  It holds ids and counts only, no coordinates, shape geometry or bytes of a game file.
  Its placement count joins `near` in a far version's triangle budget (#2932).
- `data/open/hills.toml` (#1928), one row per `OP_TAP` hill shape (14): the indices into PLAYONE's anchor table that the shape's `OP_TAP` loads and the palette index of its first face, both read with `stuntreel sod-trace`; the owner confirmed these (2026-12-07). It holds no coordinates, faces or bytes of a game file; the sheets drawn from those anchors are ours (`world::OpenHill`), and the anchors themselves come from the user's own kit `PLAYONE.EXE` at run time.
- `data/open/packs/stunt-gen/plane.toml` (#1884) is ours: for each plane shape reference, the real aircraft we judged it depicts and our own part parameters (wing count, sweep, engines, paint ramps and so on) as shares of that shape's `props/` box or of its open model fuselage and wings (#1905), chosen by eye from renders of the shapes, and for the B-2, F-117A and SR-71 also from photographs of the real aircraft (#3408); no vertex, face or colour in it was read from a game file, and no tool extracts them.
  A row is the whole description of its plane.
- `data/open/palette.toml` (#1949) is ours: 24 anchor colours picked by hand in the style of the Kenney packs, which the open-model island recolours the scene palette entries toward; the school-bus yellow for #2523 was approved by Neil in the project thread on 2026-12-21, and the warm stone grey for #2769 by Neil in the project thread on 2026-12-22; no colour in it was read from a game file.
- `data/films/catalogue.csv`, `sources.toml` and `loads.csv` (#2413) are facts about the community and retail film files, like the archive manifests below: each film's sha256, sizes, file and folder names, its length and event counts, and the stock shape ids it binds, read by `stuntreel film-catalogue` from the user's own corpus; `sources.toml` quotes a few words of some films' credits as the evidence for sorting them, and `loads.csv` is our own sweep's result.
  They hold no film bytes, and no creator names.
- `data/open/packs/stunt-gen/tree.toml` (#2449), the 134 tree rows, drafted by the spike's `draft_rows.py` from sand3d tree rows measured off the game shapes' faces, which #2507 deleted.
  Its `species`, the kind the old row named (the old generator's tree kind), and `lobes`, a count of the measured pieces (balls, pine tiers or palm fronds) capped per species, are a kind and a count, which the rule below allows; the face-derived values are these: `leaf`, `bark` and `pot` are colours of measured pieces (the foliage piece at the 75th-percentile luma, light olives drafted 12% darker; the commonest bark colour; the wide brown solid on the floor); `trunk`, the bare share of the height, is the lowest foliage piece's height capped at 0.8 (for a palm, the top of its bark, held to 0.5-0.85; a clump has none), rounded to 0.01.
  The owner approved keeping these values (2026-12-12); the rows hold no coordinates or faces.
- `data/open/packs/stunt-gen/ramp.toml` (#2336), the highway and dirt ramp rows: each `road` crossing (the box face a piece's road crosses and the span it covers there), each overpass's `under` corridor (the axis the open gap under its deck runs along and the span it covers) and the deck's `wedge` (the axis its grass slab runs along and the span it covers) were read off the game shapes' faces (`stuntreel export-gltf`, the faces touching each box face) and rounded to 48ths of a box side, so a piece's road meets the next piece's where the game's does, as the flat tiles keep theirs (#2306).
  The `under` spans of the six overpass rows were then widened by us (#2886) to clear the 4 m road beneath.
  Each `rise`, how far a piece's box reaches above its road's high end (room for its rails or posts), was read off the same faces in centimetres, and each dirt ramp's `front`, the side it rises toward, off its slope.
  Four values in `crates/stunt-gen/src/recipes/ramp.rs` come from game faces: `DECK_UNDER`, 0.78, the share of 0x0417's box height its deck's underside stands at; `DECK_DEPTH`, 0.06, the share of 0x0460's box height its deck and road take; `KICK`, 2/3, the share of 0x036C's run its slope takes before its flat top; and `EARTH`, a dark brown between the two dirt ramps' earth colours.
  The owner approved keeping these values (2026-12-20); the rows hold no vertices or faces, and their game-read values are face and axis letters, sides, spans in 48ths of a box side and heights in centimetres.
- `data/open/packs/stunt-gen/flat_tile.toml` (#2886), its `road` rows and those of #3093 (not the whole-side ones of #3450): each end of a road or stub is the straight cut across it, written as a span on a box face or as two points.
  The points on box faces were read off the game shape's faces (`stuntreel export-gltf`) and rounded to 48ths of the box, so that a piece's road can meet the next piece's where the game's does.
  The one corner of some cuts that lies inside the box was not taken from the game: it is the cut's face corner offset by the road's 4 m width at its 1-in-2 slant.
  The tests in `crates/stunt-gen/src/recipes/flat_tile/mod.rs` repeat these rows' ends.
  The owner approved reading the road ends on box faces (2026-12-21) and estimating the inner corners (2026-12-22).
  `data/open/packs/stunt-gen/flat_tile.toml` repeats the side spans of 0x055A to 0x055D (from our own earlier props rows) for their road rows (#3093).
  The level first quarter those roads draw (`flat_tile/road.rs`) also comes from the `80-108` span of the earlier row.
  It repeats the side spans of the flat road, highway, river and coast tiles of #3450 (from our own earlier props rows, #2306) in their `road`, `bands` and `link` rows, `flat_tile/patches.rs` repeats them in its layouts, `crag/banks.rs` draws the foot of its `plateau` layout as a notched variant of the outline the flat `0x04AD` row drew before, keeping three of its corners (#3510), `flat_tile/curve.rs` repeats the curve plans of the retired curve names, and the tests in `flat_tile/mod.rs` repeat some of these spans.
  The two thin lines of `0x0532` (#3510) are side spans no earlier row held: they stand at the middles of the spans 152-163 and 173-184 of our own `0x0531` row, not read from the game.
  The owner approved them (2026-12-24).
  `flat_tile/airfield.rs` repeats, in its typed layouts, the side spans of the airfield tiles of #3452 (0x04B7-0x04B9, 0x04BB-0x04BC, 0x04BF-0x04C0, 0x04C6-0x04CE, 0x04D1, 0x04D3, 0x04DA-0x04E3, 0x04F4-0x04F5, 0x0738-0x0741, 0x0746-0x074F, and the runway number 0x0742), from our own earlier props rows (#2298, #2302, #2303, #2306 and #2464; 0x04B9 from our legacy `scenery:yard:lines` generator).
  It repeats the side spans of the flat plan rows of #3453 (from our own earlier `flat:plan` names, #2306) in `flat_tile/pieces.rs`, and those of `0x06C8`'s streets in `flat_tile/plans.rs`.
  Where the footprint outlines of `flat_tile/footprints.rs` that were placed again by eye meet their sides is our own.
  Where the streets of `0x06C7` (`flat_tile/plans.rs`) and the loop of `0x04BA` (`flat_tile/pieces.rs`) meet their sides is our own, placed by eye; the owner approved it (2026-12-25).
  `ROUNDABOUT_LINES` in `flat_tile/mod.rs` takes where the five arms of 0x0543 meet the box sides from the game shape's lines (`stuntreel export-gltf`), rounded to 48ths; where the arms end inside the box is our own.
  The owner approved reading them (2026-12-24).

  `data/open/packs/stunt-gen/building.toml` (#3701), its `at` values: which corner, side or middle of its lot a building (35 houses and two barns) stands at, one of nine words chosen by eye from rendered top views of the game shapes.
  This gives a part's place, which the rule below otherwise bars family parameters from doing; the owner asked for this (2026-12-26).
  The twelve two-building rows of #3736 (`0x0676`, `0x0677`, `0x0679`, `0x067A`, `0x0681`, `0x0682`, `0x06AA`, `0x06AB`, `0x06B2`, `0x06B3`, `0x06DE`, `0x06DF`) name where each of their two buildings stands (`at` and `second.at`), chosen the same way; the counts above leave them out.
  The owner approved these placements (2026-12-28).
  The one tower of the `0x4015` battlemented castle (`building/facade.rs`) stands at the corner the game shape's tower does, placed by eye from rendered views and one film shot, so the parachutist in that shot still passes it; the owner agreed to this (2026-12-26).
  The `hedged_walk` house of `0x0691` and `0x0692` (`building/plain.rs`) stands across the end of its lot the game shape's building does, inside a hedge round the rest, as the owner directed after seeing both (2026-12-27); its proportions, windows and walkway are our own, placed by eye.
  The rows hold no coordinates or faces.

Which values an open-model row may read from a game shape, and how a new one is approved and listed here, is the [provenance rule](docs/open-models/provenance.md) (#2507).

## Archive manifests

`manifests/all/*.toml` record, for a film, which items of which game files make up the `.ALL` archive that `MAKEONE.EXE` wrote for it: file names, item numbers and SHA-256 hashes of the game files and the archive.
They hold no game bytes.
`stuntreel link build` rebuilds the archive from the user's own copy of the game, and refuses when a file's hash differs ([ADR 0032](docs/adr/0032-a-films-archive-is-committed-as-a-manifest.md)).
`manifests/catalog-shapes.toml` records a private shape catalog's film-set digest, counts, frame step, the commit at its last run and failed-film list, which is empty for a pinned catalog; it holds no film or shape names and no figures from the catalog, which stays in the private bucket.

## Scores and metrics

Scores and metrics measured against a capture (SSIM, IoU, index agreement, per film or per frame), such as the figures file a sweep writes into a work folder, are this project's own measurements, not game-derived content, and may be committed.
An image of a captured frame follows the limits below.

## Illustrative comparison images and videos

Research notes may commit a few still images that set a frame captured from the game's own replay beside this project's render of the same moment, where a finding is easier to show than describe.
The captured frames and footage are game-derived and are not relicensed by this project.
Every such image:

- is a single 320x200 screen, or a crop or enlargement of one, never a run of frames;
- holds nothing extracted from game files (no shapes, textures, artwork or sound), only what the screen showed;
- shows a captured frame only inside a comparison, beside this project's render of the same moment, never on its own;
- may be a comparison sheet: one captured screen, or crops or enlargements of it, beside one or more of our renders of the same moment, with optional difference images; the 320x200 limit above applies to the captured content, not to the sheet;
- lives under `research/` or `work/` and is cited by a note or index, so each one has a stated purpose.
  New images go in `work/<YYYY-MM>/<folder>/images/`, where `<folder>` is the work folder of the investigation that produced them ([`work/README.md`](work/README.md#images)).

One exception to that folder rule: the parity stills, at most one comparison sheet per reference film in `research/parity/references.toml`, at `research/parity/status/<film>.png`.
Each is a sheet of the kind above, the capture at one tick beside our render of the same moment, and is redrawn in place by `mise run status-stills`, so it shows the render as of its last redraw rather than freezing with a work folder.
`research/parity/status/stills.toml` is their index: it records each one's tick, the date it was drawn and the commit it was drawn from, and the site's status page shows each still with that date.

A composite video with a capture panel holds at most 10 s of captured footage per clip.
Its capture shows only inside a comparison, beside this project's render of the same moments.
It holds nothing extracted from game files, only what the screen showed.
Each clip has a stated purpose, cited by a note, journal entry or pull request, as an image does.
A video of our render alone has no length limit; only the storage rule below applies.
Every video you commit or attach is silent, since a film's sounds are the game's: export it with `stuntreel --video FILE --no-sound`.

Attach videos to a pull request or issue; GitHub hosts them.
Commit only clips of at most 5 MB each, in `work/<YYYY-MM>/<folder>/images/`, cited like an image.

The project's research site, which GitHub Pages builds from this repository, may serve a committed image that a published page cites, under the same rules.
It serves no image the repository could not hold.

A pull request that changes rendered output attaches comparison images, and may attach videos, of the kinds above to its description, under their content limits (a still's single screen, a composite clip's 10 s of captured footage, captured content only beside our render, nothing extracted from game files); GitHub hosts them, and they are not committed.
A pull request made where `gh` cannot attach files, as in a cloud session, commits them instead, as comparison sheets or clips in its issue's work folder, each cited by a journal entry there and under every limit above.
All other captures stay in the external data root.

## A rendered clip on the blog

The blog may commit a short video of this project's own render of a film, where motion shows what the player does better than a still can.
The renderer draws the game's shapes, palette and scenery from the maintainer's own copy of the demo and the community files it reads, so what the video shows is game-derived and is not relicensed by this project.
Every such video:

- is rendered by `stuntreel` from a film in the game's demo, and holds no frame captured from the original player;
- has no sound and runs at most 15 seconds;
- lives in `site/public/blog/`, is cited by a post, and has the command that rendered it in `site/blog/README.md`.

For a clip on the blog, these limits replace the folder and length rules above; the 5 MB limit still applies.

## Third-party material and credits

Quoted manual text, cited community research, and third-party tools remain under their original terms; citation does not relicense them.
Key credits:

- **Chris Phillips** — SODParse (`RIPRES.C`, `DECODE.C`, `SOD.H`), SIRes, FreeFlight.
- **Dave Palmowski** — SODParse `SOD.H` scale table, RESMaker, `SITools/`.
- **Ángel Eduardo** — Stunt Island Extractor (2004–2005).
- **Doug Armknecht** — Stunt Island Central developer archive.
- **Alberto Marnetto** — `si-tools` and the `si-8x` patch (MIT), consulted and not vendored.
- **Fabrice Bellard** — LZEXE; `python/stunt_reel/unlzexe.py` is a minimal Python unpacker written for analysis, not a copy of LZEXE, and `python/scripts/unlzexe.py` is its CLI.
- **Adrian Stephens** — original Assembly Line engine developer.
- **Neil Halelamien** — original `.SET` format notes (2004).
- **Rand Monster contributors** — [lowpoly-tree-generator](https://github.com/pajama-studio/lowpoly-tree-generator) (MIT, © 2026); `crates/stunt-core/src/world/open_model_gen/lowpoly_tree.rs` ported its swept tube (for the palm strip and the plants) and its hash and jittered icosahedron crowns (for the forest edges) to Rust, without its CSG step, and carried its MIT licence text, until #3463 redrew those models without the ported code and removed the file.

## Open model packs

`assets/packs/` holds third-party 3D models and images, and meshes made here from a third-party font, all made independently of the game, that the open-model island can draw in place of missing game shapes and sprite cels; [`assets/packs/CREDITS.md`](assets/packs/CREDITS.md) lists each pack, its source, licence and authors.

As a policy, packs are added only under CC0, CC-BY (each author credited in [`assets/packs/CREDITS.md`](assets/packs/CREDITS.md)), the SIL Open Font License 1.1 for meshes made from a font, or the repository's own licences for programs and models made here, never under a NonCommercial or NoDerivs licence (CI does not check this); each `PACK.toml` names its licence and source, and its `HASHES.tsv` pins the files where a download carries no version.

Dependencies retain their own licences; `cargo deny` enforces the Rust allow-list and the Python tooling dependencies are dev-only. dosbox-automation, ffmpeg and Kaitai Struct are external prerequisites, not bundled here.
