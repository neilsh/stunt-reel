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

Two small tables are committed because the renderer needs them for format fidelity, and six small data files so the stock films can play without the game's island and shapes.
The tables, the first five data files and the values the last two entries list, read from game shapes' faces into open-model rows under the provenance rule below, are game-derived and are not relicensed by this project:

- `MODE_13H_PALETTE` (768 bytes: 256 RGB triples), the Stunt Island master palette (240 scene entries + 16 UI entries).
  It was transcribed from the community `SODParse/pal.h` in the Stunt Island Central archive and re-encoded as 6-bit DAC levels shifted left by two.
  It is committed in two places, kept identical so the Rust table cannot drift from its pin: `crates/stunt-core/src/contracts/palette/mod.rs` and the test pin `tests/fixtures/mode13h_palette.json`.
  The web plane toy (`crates/stunt-plane-wasm`, #1891) compiles this table into the WebAssembly the project site serves at `toys/plane/`, so a previewed plane takes its palette colours from it.
- `SOD_SCALE_TABLE` (18 floating-point entries), the scale table from the community `SODParse/SOD.H` (Dave Palmowski), matching the historical `DECODE.C` implementation.
  It is committed once, in `crates/stunt-core/src/sod/vm.rs`.
- `data/open/features.toml`, `data/open/props/*.toml`, `data/open/prop_assets.toml` and `data/open/packs/*.toml`, the clean-room open-model island, actor boxes (#1846) and the pack model a shape draws as (#1851, ADR 0069).
  `features.toml` and the `props/` files hold positions, sizes and box extents in metres, worked out once by analysis outside this repository and simplified by hand, and the films' own shape references in `props/`, so a film's actor finds its box; a `props/` row holds a box only where it differs from the `shapes.csv` box, mostly by rounding; `prop_assets.toml` and the `packs/` tables hold shape references, paths to pack models and our own placements (part boxes, turns, tints, district sizes), no game bytes or geometry, beyond the `parts.toml` tree values listed below.
  `props/` also marks each plane shape `prop` or `jet` (#1850): `prop` where `stuntreel sod-census --rot` on the stock corpus reports the shape running `ROTZ` on word `0x14`, the propeller turn ([`sod-vm-generators.md`](research/playone-exe/sod-vm-generators.md)), and `jet` by default for the other fixed-wing planes; the plane models it picks are our own.
  Since #1894, `features.toml` also holds the island's road, motorway and bridge-deck network, its rivers, moat and harbour basins, and its paved lots at reduced resolution: polylines and strips traced once, outside this repository, through the centres of the island's flat road, water and lot placements, snapped to a grid (80 m for motorways, 12 to 48 m for the rest), simplified to within 8 m and given our own widths, so it is the island's layout in outline, not its tiles.
  Beyond those game-derived positions, sizes, each actor shape's bounding box and plane kind, and where each flat ground tile's colours meet its sides, rounded to 48ths of a side so neighbouring tiles line up (#2306), and the `parts.toml` tree values listed below, they hold no names, shape geometry or bytes of a game file, and no tool that extracts the positions or sizes is committed (`stuntreel shape-boxes`, #2101, measures the boxes from the user's own game files).
- `data/open/shapes.csv` (#1928), one row per stock shape id the PLAYONE scenery tree places or a corpus film creates: the shape's bounding box and lift in metres, measured by `stuntreel shape-boxes` (#2101) from the user's own game files, the colour family the shape catalog reports, our own category for each near scenery shape, and counts of corpus films whose actors touch the shape.
  The owner confirmed bounding-box sizes only, as game-derived functional data like the `props/` boxes; it holds no names, vertices, faces or bytes of a game file.
  Two counts join them as the inputs of a replacement model's triangle budget (#2394), which the owner also agreed (Q-E): `tris`, the shape's surface triangle count, measured by `stuntreel shape-boxes` from the user's own game files, and `near`, how many times the island's scenery tree places it near, counted by `mise run island-shapes -- --update-near`.
- `data/open/hills.toml` (#1928), one row per `OP_TAP` hill shape (14): the indices into PLAYONE's anchor table that the shape's `OP_TAP` loads and the palette index of its first face, both read with `stuntreel sod-trace`; the owner confirmed these (2026-12-07). It holds no coordinates, faces or bytes of a game file; the sheets drawn from those anchors are ours (`world::OpenHill`), and the anchors themselves come from the user's own kit `PLAYONE.EXE` at run time.
- `data/open/planes.toml` (#1884) is ours: for each plane shape reference, the real aircraft we judged it depicts and our own part parameters (wing count, sweep, engines, paint ramps and so on) as shares of that shape's `props/` box or of its open model fuselage and wings (#1905), chosen by eye from renders of the shapes; no vertex, face or colour in it was read from a game file, and no tool extracts them.
  A row replaces the shape's `prop` or `jet` preset, so a shape the census calls `jet` may still draw with a propeller.
- `data/open/palette.toml` (#1949) is ours: 18 anchor colours picked by hand in the style of the Kenney packs, which the open-model island recolours the scene palette entries toward; no colour in it was read from a game file.
- `data/films/catalogue.csv`, `sources.toml` and `loads.csv` (#2413) are facts about the community and retail film files, like the archive manifests below: each film's sha256, sizes, file and folder names, its length and event counts, and the stock shape ids it binds, read by `stuntreel film-catalogue` from the user's own corpus; `sources.toml` quotes a few words of some films' credits as the evidence for sorting them, and `loads.csv` is our own sweep's result.
  They hold no film bytes, and no creator names.
- `data/open/packs/parts.toml` (#2449), the 134 tree rows, drafted by the spike's `draft_rows.py` from sand3d tree rows measured off the game shapes' faces, which #2507 deleted.
  Its `species`, the kind the old row named (the old generator's tree kind), and `lobes`, a count of the measured pieces (balls, pine tiers or palm fronds) capped per species, are a kind and a count, which the rule below allows; the face-derived values are these: `leaf`, `bark` and `pot` are colours of measured pieces (the foliage piece at the 75th-percentile luma, light olives drafted 12% darker; the commonest bark colour; the wide brown solid on the floor); `trunk`, the bare share of the height, is the lowest foliage piece's height capped at 0.8 (for a palm, the top of its bark, held to 0.5-0.85; a clump has none), rounded to 0.01.
  The owner approved keeping these values (2026-12-12); the rows hold no coordinates or faces.
- `assets/packs/sand3d/rows/house.toml`, `tower.toml` and `boat.toml` (#2406): the house and tower rows' pieces, each a kind of piece, a box in fractions of the prop's box and a colour, were drafted from dumps of the game shapes' faces (`stuntreel export-gltf`, each face's extent and colour as box fractions) and then corrected by eye on the sheets; the boat rows' colours were read from the game shapes' faces, and the boat template's per-kind piece tables were drafted beside per-mesh dumps of the same kind.
  The owner approved listing them here (2026-12-12); each family's port to `stunt-gen` (#2514) redrafts its rows by kind and box.
  The `car` rows' styles and colours were chosen by eye from the sheets. _Source: [#2507 provenance check](work/2026-12/2507_open-model-provenance/README.md#provenance-check)._

**Provenance rule** (#2507): open-model rows (the `data/open/` tables, the `assets/packs/*/rows/` files and `[[template]]` rows) hold boxes, counts, colours chosen by eye, and the game-derived values this section lists.
Any other value read from a game shape's faces or vertices needs the owner's approval and a line here before it merges.

## Archive manifests

`manifests/all/*.toml` record, for a film, which items of which game files make up the `.ALL` archive that `MAKEONE.EXE` wrote for it: file names, item numbers and SHA-256 hashes of the game files and the archive.
They hold no game bytes.
`stuntreel link build` rebuilds the archive from the user's own copy of the game, and refuses when a file's hash differs ([ADR 0032](docs/adr/0032-a-films-archive-is-committed-as-a-manifest.md)).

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

Attach videos to a pull request or issue; GitHub hosts them.
Commit only clips of at most 5 MB each, in `work/<YYYY-MM>/<folder>/images/`, cited like an image.

The project's research site, which GitHub Pages builds from this repository, may serve a committed image that a published page cites, under the same rules.
It serves no image the repository could not hold.

A pull request that changes rendered output attaches comparison images, and may attach videos, of the kinds above to its description, under their content limits (a still's single screen, a composite clip's 10 s of captured footage, captured content only beside our render, nothing extracted from game files); GitHub hosts them, and they are not committed.
A pull request made where `gh` cannot attach files, as in a cloud session, commits them instead, as comparison sheets or clips in its issue's work folder, each cited by a journal entry there and under every limit above.
All other captures stay in the external data root.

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
- **Rand Monster contributors** — [lowpoly-tree-generator](https://github.com/pajama-studio/lowpoly-tree-generator) (MIT, © 2026); `crates/stunt-core/src/world/open_model_gen/lowpoly_tree.rs` ports its trunk, branch and canopy recipes to Rust for the broadleaf, oak, birch and willow trees, without its CSG step, and carries its MIT licence text; the `round` crown the island's trees use is our own.

## Open model packs

`assets/packs/` holds third-party 3D models and images, and meshes this repository generates from a third-party font, all made independently of the game, that the clean-room open-model island can draw in place of missing game shapes and sprite cels; the shape-pack tables `data/open/packs/*.toml` and `data/open/prop_assets.toml` name the models it draws and `stunt-scene`'s `open_model_cels.rs` the images.

- **Kenney** (<https://kenney.nl>), `assets/packs/kenney/`: Car, Nature, City (Suburban, Commercial, Industrial, Roads), Train, Blocky Characters, Space, Building, Modular Buildings, Retro Urban, Road Pack, Racing, Watercraft, Mini Forest, Factory and Survival kits, each released as CC0 1.0 on its kenney.nl page, copied unmodified from Kenney's official downloads at the versions `PACK.toml` names, each file kept at its path in the kit's download (each kit's `License.txt`, its GLB models with their `Textures/` (a `colormap.png`, or the painted textures of Blocky Characters and Retro Urban), or glTF-folder models for Nature, Space, Racing and Road Pack, and `Models/Textures/`, which holds colour-variation textures for the four City kits), with a SHA-256 per file in `HASHES.tsv`; each kit keeps its own `License.txt`, Kenney's standard CC0 text, with only its line endings, trailing spaces and any byte-order mark normalised.
  `assets/packs/kenney/smoke-particles/` holds 14 PNGs of Kenney's Smoke Particles pack (CC0 1.0, its `license.txt` kept with only its line endings normalised), downloaded from <https://kenney.nl/assets/smoke-particles> and flattened out of their per-colour folders, and each resized to at most 128 px on its longer side, aspect kept, by `python/scripts/resize_smoke.py` (the island draws them at most 64 px); the open-model island draws its explosion and smoke cels from them.
  Credit is not required by CC0 and is given here with thanks.
- **Quaternius** (<https://opengameart.org/users/quaternius>), `assets/packs/quaternius/`: Ultimate Nature Pack, Posed Background Characters, Street Pack, Ships, Farm Animals and Animated Human, each from Quaternius's OpenGameArt upload (the Modular Men and Women rigs below come from quaternius.com), whose zip carries a `License.txt` dedicating it under CC0 1.0 (kept with only its line endings, trailing spaces and byte-order mark normalised).
  Car Pack, Public Transport, Buildings (less its 630 KB `Bank`, over the repository's file-size cap) and Animals Pack come from OpenGameArt uploads whose zips carry no licence file; each page states CC0 1.0, and `PACK.toml` records that.
  Each model is converted from the pack's FBX to GLB with Blender, its geometry and materials otherwise unchanged; the Farm Animals and Animated Human GLBs keep their armature and one animation each.
  `PACK.toml` names each pack's page and zip, and `HASHES.tsv` pins every file.
  Tank Pack (June 2019) comes from a local copy of Quaternius's download, not OpenGameArt; its zip carries a `License.txt` dedicating it under CC0 1.0. Only `Tank2.glb` is kept, decimated to half its triangles (the geometry is otherwise unchanged) to fit the repository's file-size cap, and it draws the two tank ids whose boxes it fits within the 1.5x guard (#2106).
  Ultimate Modular Men (Feb 2022) and Ultimate Modular Women (April 2022) come from quaternius.com downloads whose zips carry a `License.txt` dedicating them under CC0 1.0 (the Women zip's copy names the Men pack; it is kept as shipped, normalised as above); they are the rigs posed for the island's people (#2079).
  Only `Casual_2.glb` (men) and `Casual.glb` (women) are kept, each modified from the pack's glTF to fit the repository's file-size cap: the Idle and Run animations only, animation channels that hold the rest pose dropped, texture coordinates (the models are untextured) dropped, skin weights stored as 8-bit and normals as 16-bit (`KHR_mesh_quantization`); geometry, materials and armature are otherwise unchanged.
  `posed/` holds one static GLB per person shape derived from those two rigs: posed, some given a modelled prop (camera, clapperboard, microphone, cap or a pickup bar under a hook), and recoloured to the island palette by `tools/bake-people/pose_people.py` from `data/open/person_poses.toml`, the armature applied and the animations dropped (#2124).
  A quaternius.com download is used only when its zip carries a CC0 `License.txt`: quaternius.com now offers its packs under its own licence (QAL), which bars redistributing them, so no pack is taken from it under that licence.
  Credit is not required by CC0 and is given here with thanks.
- **Elbolilloduro** (<https://psx.poly.pizza>), `assets/packs/elbolilloduro/`: the Stilt Shed model, dedicated to the public domain (CC0 1.0) on its psx.poly.pizza page, as read on 2026-12-09; its GLB's embedded JPEG textures are re-encoded as PNG at most 128 px a side (the engine reads PNG only, and the file-size cap), and its stilts are shortened by 1.8 m (the house nodes lowered and the columns scaled down) so it fits its prop's box within the 1.5x stretch guard; nothing else is edited by hand, and `PACK.toml` pins the download's SHA-256 (#2164).
  Credit is not required by CC0 and is given here with thanks.
- **Poly Pizza** (<https://poly.pizza>), `assets/packs/polypizza/`: one model, licensed under Creative Commons Attribution 3.0 (<https://creativecommons.org/licenses/by/3.0/>) as its page states, copied unmodified from its page's GLB download on 2026-12-09 (`PACK.toml` pins its SHA-256, the same as `HASHES.tsv`'s) (#2164):
  "Barn" by jeremy (<https://poly.pizza/m/7X8q7glGKGA>).
  The open-model island stretches it to its prop's box and draws it in the island palette; its folder's `licence.txt` records its page, author and licence.
- **Quantico** (<https://github.com/google/fonts/tree/main/ofl/quantico>), `assets/packs/quantico-letters/`: one extruded glyph mesh per `letter:` generator, made by `python/scripts/letter_glbs.py` from the Quantico Bold font (the four `arrow_*` meshes are drawn by the script, as Quantico has no arrows), which is licensed under the SIL Open Font License 1.1 with the Reserved Font Name "Quantico".
  The meshes are distributed under that same licence, and `OFL.txt` beside them is its text, with trailing spaces trimmed.
  The font file itself is not committed: the script downloads it and checks it against the SHA-256 that `PACK.toml` pins.
- **Open Runway Fonts** (<https://github.com/ryo-a/Open-Runway-Fonts>), dedicated to the public domain under CC0 1.0: `crates/stunt-core/src/world/open_model_gen/flat_plan/runway_glyphs.rs` holds the outlines of its Open Runway Numbers glyphs (the digits, `C`, `L` and `R`), split into convex pieces by `python/scripts/runway_glyphs.py`, which the open-model runway designators paint.
  The font file itself is not committed: the script downloads it at a pinned commit and checks its SHA-256.
- **sand3d** (<https://github.com/Sandflow-ai/sand3d>), `assets/packs/sand3d/`: box-fitted programs for the [sand3d](https://github.com/Sandflow-ai/sand3d) modelling library (Apache-2.0), baked to one GLB per prop by `mise run bake-sand3d` under the sand3d and `bpy` versions `PACK.toml` pins (#2405).
  A program written here is under the repository's code licence (MIT OR Apache-2.0) and the GLB baked from it under CC BY 4.0.
  A program adapted from one of Sandflow's sand3d datasets carries two licence layers, both kept in its credit: the dataset's program (CC-BY-4.0, Sandflow's) and the object it was derived from (its own licence, CC-BY-4.0 or CC0); its GLB is CC-BY-4.0 through the dataset.
  `mise run bake-sand3d -- --credits` writes this list from `PACK.toml`, and the same list to `assets/packs/CREDITS.md`; a test fails a row naming its dataset object (`adapted_from` in `rows.toml`) whose credit is missing from any of the three.
  <!-- sand3d-credits:start -->
  - `0x3F53` (`sand3d/glb/3f53.glb`): adapted from "Low Poly Picnic Table" by Kelly Liang (<https://sketchfab.com/3d-models/c5f659049a4548559af2b6a75e23a858>), CC-BY-4.0, through the sand3d program `objaverse-c5f659049a4548559af2b6a75e23a858` of Sandflow's sand3d-objaverse (<https://huggingface.co/datasets/Sandflow/sand3d-objaverse>), CC-BY-4.0; modified: rewritten to fill the prop's box and baked to GLB.
  <!-- sand3d-credits:end -->

As a policy, packs are added only under CC0, CC-BY (each author credited above), the SIL Open Font License 1.1 for meshes made from a font, or the repository's own licences for programs and models made here, never under a NonCommercial or NoDerivs licence (CI checks only the sand3d pack's adapted rows, allowing CC0-1.0 or CC-BY-4.0 for a source and CC-BY-4.0 for a dataset); each `PACK.toml` names its licence and source, and its `HASHES.tsv` pins the files where a download carries no version.

Dependencies retain their own licences; `cargo deny` enforces the Rust allow-list and the Python tooling dependencies are dev-only. dosbox-automation, ffmpeg and Kaitai Struct are external prerequisites, not bundled here.
