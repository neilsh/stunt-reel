# Plan: a distributable web film player

Issue [#2129](https://github.com/neilsh/stunt-reel/issues/2129).
Written 2026-12-09 by Opus for the owner's request in the project thread, reviewed by Fable against `main` at `c74dbcb`, and approved by the owner the same day with every recommendation under [Decisions](#decisions).
The working copy with its architecture drawing is the project's Claude Doc; this file is the record.

## Goal and scope

A static web page plays Stunt Island `.FLM` films on the real island with nothing to install.
A visitor with no game files can watch the two demo films from the handbook's free kit, and any film they drop on the page that uses only stock shapes, drawn with our open models.
A visitor who has a film's own `.ALL` can drop it too and see the film's own shapes.
The build is distributable: a folder of static files that anyone can host.

Not in scope for the first versions: editing films, running `PLAYONE.EXE` (no DOS emulation), the game's sound and music, pixel parity for open models (judged by contacts and framing, [`open-models.md`](../../../research/parity/measurement/open-models.md)), and films that need custom shapes but come without their `.ALL` (82 of the 430 films with actors, lower bounds, in [#1928's census](../1928_playone-island-models/plan.md#measured-starting-point), which that plan calls provisional).

## Starting point

Checked on `main` at `c74dbcb`, 2026-12-09.

* **The scene takes bytes, not paths.**
  `stunt_core::scene::SceneInputs` takes the film, an optional `.ALL`, the anchors, the scenery tree and the open-model tables as byte and row slices; the CLI finds and reads the files.
* **Both libraries compile for `wasm32-unknown-unknown`.**
  `stunt-core` checks cleanly, island loader and lzexe unpacker included.
  `stunt-render` checks once wgpu's `fragile-send-sync-non-atomic-wasm` feature is on; without it the process-wide adapter cache in `renderer/adapter.rs` fails, because WebGPU handles are not `Send` or `Sync`.
* **What fails at run time in a browser** (compiles, then panics or blocks): the scoped threads that build pipelines (`pipeline.rs`), `pollster::block_on` for the adapter and device (`adapter.rs`), `Instant::now()` in `stunt-core`'s `scene/film.rs` and in `scene_renderer.rs`, and the blocking `device.poll` in offscreen readback and the video encoder's threads, which are export-only.
* **Shader features are within core WebGPU, except one.**
  No push constants, at most 14 vertex locations (limit 16), four bind groups, `Depth24Plus`, a `Depth32Float` array, `Rgba16Float`, `Rg32Uint`, and storage buffers in vertex and fragment stages.
  The exception: `mode13h.wgsl`, the module nearly every pipeline is built from, starts with `enable clip_distances;` for the classic outline pass (`vs_edge`), and the device requires `CLIP_DISTANCES`.
  WebGPU offers it as the optional `clip-distances` feature, shipped in Chrome 131; Safari and Firefox support is unconfirmed.
  Without it the whole module is rejected, so both looks fail, not only the outlines.
* **The island comes from the kit.**
  #1920 reads the scenery tree, ground and the 231 anchors from the kit's `PLAYONE.EXE` image in pure Rust.
  The kit zip is served from our Pages site ([ADR 0067](../../../docs/adr/0067-the-handbooks-free-player-kit-is-hosted-in-a-public-bucket.md)) when the deploy has its R2 secrets.
  Nothing in Rust reads a zip today: `public_assets.py` unpacks the kit and the CLI reads the folder.
* **Open models are mostly Rust, partly files.**
  The generators are in `stunt-core` and compile for wasm.
  The files a render needs come to about 6.3 MB raw and 2.3 MB deflated (zlib level 9): `data/open/` (351 KB, 58 KB deflated); the 69 pack paths its tables reference (61 `.glb` in 8 Kenney kits and Quaternius's Tank Pack, and 8 texture-override PNGs; 4.6 MB, 869 KB deflated); 11 textures those GLBs load by URI (160 KB); and the 14 Kenney smoke and explosion PNGs (1.2 MB, which do not compress).
  The loader shrinks those PNGs to cel size anyway, so resizing them when the site is built would cut about 1 MB.
* **The glue lives in the CLI, with file IO mixed in.**
  `scene/mod.rs` (858 lines), `island_features.rs` (1,215 lines, mostly `data/open` parsing), `prop_assets.rs` (940 lines, glTF fitting with the `gltf` crate's file-system `import` feature and `image::open`), `open_model_cels.rs` (247 lines) and `playback.rs` (532 lines, the 50 Hz clock and wrap rule).
* **There is a web precedent.**
  The plane toy ([#1891](../1891_plane-web-toy/README.md)) is a `wasm-bindgen` crate behind an Astro page on the research site, built in the Pages workflow, with a `check-wasm` step in the gate.

## Architecture

The page (`site/src/pages/player.astro`, TypeScript) calls a new `stunt-player-wasm` crate through `wasm-bindgen`.
That crate uses a file-free scene loading library moved out of `stunt-cli`, `stunt-core` and `stunt-render`; the CLI keeps only its disk discovery and calls the same library.

1. **A shared, file-free loading library.**
   The five CLI files above split into discovery, which stays in the CLI, and everything else, which moves to a library: bytes in, `FilmScene` out.
   Models, textures and tables come through an asset-source trait the CLI backs with the disk and the web with an in-memory zip; glTF is read with `gltf::Gltf::from_slice`.
   The 50 Hz clock moves too, so the web does not reimplement the wrap rule.
   About 3,800 lines to sort and move, mostly mechanical once the trait is designed.
2. **`stunt-render` on the web.**
   The wasm feature on; async adapter and device acquisition with a `pollster` wrapper natively and `wasm-bindgen-futures` on the web; a canvas surface constructor; an explicit high-performance adapter request; serial pipeline build on wasm.
3. **`stunt-player-wasm`.**
   `Player.create(canvas)`, `load({film, all?, kit?, openAssets})`, `play()`, `pause()`, `seek(tick)`, `setSpeed()`, `setLook()`, and `frame(now)` from `requestAnimationFrame`; the film clock stays 50 Hz (`[I4]`).
4. **`stunt-core` stays pure (`[I7]`).**
   Its world-build timing is compiled out on wasm (D11).
5. **The gate.**
   `check-wasm` extends to `stunt-render` and the player crate.

Rendering on the web:

* **WebGPU only** (D1).
  WebGL2 has no storage buffers, so it would need the Gouraud and shadow-mask passes redesigned.
* **A clip-distances fallback.**
  Without the feature, the device is created without it and the module is built from a variant with the `enable` line and the `@builtin(clip_distances)` outputs removed, the outline band clipped in the fragment shader (or `vs_edge` moves to its own module); `adapter.rs` gets a second required-features path.
  If phase 0 finds a browser without the feature, the fallback ships in phase 2.
* **Threads.**
  Pages cannot send the COOP and COEP headers that shared-memory wasm threads need, short of a service-worker shim.
  A plain Web Worker with an `OffscreenCanvas` needs neither, so the world build and frame loop can run off the UI thread, single-threaded.
* **Looks.**
  Classic, modern and diagnostic share the module and port together; the modern look's costliest extras (sun shadows, clouds) get a quality setting.
  A look is fixed when the renderer is built, so switching looks (owner, 2026-12-09: all three) drops the renderer and builds one in the new look over the same loaded scene at the same tick; no reload, no second world.
  Phase 0 times the switch; two live renderers for an instant switch only if the pause shows.

Asset loading, in order: page and wasm, open-model assets, the kit, the film.

* **Open-model assets**: one content-named, deflated zip built with the site (`open-assets-<sha256[:16]>.zip`, about 2.3 MB today, about 1.3 MB once the smoke PNGs are resized at build time) holding the referenced models, textures, smoke PNGs, `data/open/` and a generated credits list; the runtime fits models as the CLI does (D3).
* **The kit**: same origin, checked against the sha256 pin in `manifests/public-assets.toml`, unzipped in memory with a pure-Rust zip reader new to the workspace; never stored or re-served.
* **The visitor's files**: an `.FLM`, an `.FLM` and `.ALL`, or a zip of them, read with the File API and never uploaded; a retail game folder in phase 4 (D9).

Film format: no new one.
The player reads `.FLM` ([`flm.md`](../../../research/formats/flm.md)) and, when given, its `.ALL` ([`all.md`](../../../research/formats/all.md)), following #1928's decisions: a film with its own `.ALL` draws its own shapes, a film without draws our models, and the kit's `.ALL`s are never a shape library for other films.
The kit's two films get a toggle that defaults to their own `.ALL` (D12).
Films are shared by a URL to a film, by a film inside the link for short films only (community films average about 55 KB deflated, about 74 KB of link text), or by a gallery whose entries carry a small JSON card and need each author's permission (D5).

## Assets

| Asset | Ships with the player? | Basis |
|---|---|---|
| Player code | Yes | MIT or Apache-2.0 |
| `data/open/` tables and generators | Yes | Our work; the size tables are game-derived functional numbers, as [`NOTICE.md`](../../../NOTICE.md) treats them |
| Kenney kits and smoke particles | Yes | CC0, each kit's licence file kept |
| Quaternius packs | Yes | CC0: licence file, or the OpenGameArt page as `PACK.toml` records (D13); no pack taken under quaternius.com's QAL |
| Kit (`PLAYONE.EXE`, `PFONT.BIN`, `VDATA.BIN`, `CTRY` and `INTRO` films) | Served from the site already | Handbook grant, ADR 0067 |
| Miles `DRIVER*.BIN` | No | Miles Design copyright |
| Retail `RES`, `SIDATA`, retail films and archives | The visitor's own copy only | Disney's copyright |
| Community films | Not by default | Each author's work (D5) |
| Sound | Not yet | See [Sound later](#sound-later) |

The site build refuses a bundled pack file whose pack has no `licence` in `PACK.toml` or whose hash is not in `HASHES.tsv`, and writes the credits list from the same data.
The page carries the non-affiliation notice and does not use the game's name as its own brand (D10).

## Hosting

GitHub Pages under the research site at `/stunt-reel/player/` (D4): same origin as the kit, at most a 1 GB site and a soft 100 GB a month, no custom headers.
Cloudflare behind a custom domain is the step up if bandwidth or headers bite.
The distributable bundle is a release zip of the built `player/` folder, served from any static host or `localhost` (WebGPU needs a secure context), which fetches the kit from our site rather than carrying it (D7).

## Budgets

Targets that phase 0 replaces with measurements.

| Item | Budget |
|---|---|
| wasm and JS glue, gzipped | At most 4 MB, aim for 2.5 MB |
| Open-model assets, deflated | At most 3 MB (about 2.3 MB today, about 1.3 MB with resized smoke PNGs) |
| First frame, broadband, mid-range laptop | At most 5 s |
| World build per film | At most 1 s |
| Frame rate, integrated GPU | 60 fps classic, at least 30 fps modern at default quality |
| Memory | At most 512 MB of wasm heap plus GPU |

## Risks

| Risk | Likelihood | Mitigation |
|---|---|---|
| Safari or Firefox lacks `clip-distances`: nothing draws there | Unknown until phase 0 | Shader variant, tested in phase 0 |
| No browser GPU in CI | High | Native unit tests of the pure parts; a Playwright smoke test on software WebGPU if it runs in CI, else a manual check per release |
| No WebGPU at all | Medium | A clear message and a recorded video of a demo film |
| The loading refactor is larger than it looks | Medium | Phase 0 draws before code moves; the move suits DeepSeek with a clear spec |
| Download or world build too slow | Medium | Budgets measured in phase 0; a baked mesh bundle, a worker, lazy loading |
| Web and CLI drift apart | Medium | One loading library, `check-wasm`, a draw-list equality test on a synthetic film |
| Mobile | Medium | Desktop first |
| The kit grant gets more visible | Low | ADR 0067's takedown path; the player still runs on the clean-room island |
| A pack file without a recorded licence ships | Low | The build-time licence check |

## Phases

Design and debugging on Opus, mechanical moves to DeepSeek with a clear spec, sweeps and lookups to Haiku, every delegated result reviewed.
Each phase gets its own issue.

0. **Spike** (throwaway branch, Opus): the wasm feature, async acquisition, canvas surface and serial pipeline build; `CTRY.FLM` drawn on the kit island in a bare page, with its own `.ALL` and with open models forced.
   Measure wasm size, open-asset size, load, world build and frame times in Chrome; record whether Safari and Firefox offer `clip-distances`; record the wgpu limits requested; check the deployed site serves the kit and whether Pages gzips a `.zip`.
   Exit: the budget table measured and a go, change or stop; the owner tries the page on their own machines.
1. **Shared loading library** (Opus design, DeepSeek moves): assembly, `data/open` parsing, glTF fitting, cels and the clock leave `stunt-cli`; the `stunt-render` web changes land; `check-wasm` covers both.
   CI's render tests prove no CLI change on the lavapipe paths, and a GPU spot check on the owner's GPU machine covers the rest.
2. **First public player**: `/player/` with kit films, drop-your-own files, play, pause, seek, speed, the classic, modern and diagnostic look toggle, the film's cameras, a credits page, a no-WebGPU message, and the clip-distances variant if phase 0 needs it.
3. **Breadth**: modern-look quality presets, film-by-URL, remembered films (IndexedDB), and a gallery under D5.
4. **Distribution**: the release zip, a service worker for offline play, the retail game folder mode (D9), optionally a custom domain.

Later: a free camera, film editing or export, and sound.

## Sound later

The owner asked (2026-12-09) how hard `.FLM` sound effects would be to add; it is three jobs of rising cost.

1. **A film's own `.ALL` samples: small.**
   `FlmPlayer` already turns opcode `0x9C` into `AudioCue`s; the samples are 8-bit PCM chunks in the `.ALL`'s `0xC000`–`0xCFFF` range, which also holds music ([`all.md`](../../../research/formats/all.md) § 3.3), which Web Audio can play.
   Two reads of `PLAYONE.EXE` come first: whether a chunk carries a Creative Voice header (and so its sample rate; Q-ALL-06) and what the cue's first byte means (Q-FLM-02 in [`flm.md`](../../../research/formats/flm.md)).
   The demo's `CTRY.ALL` ships some samples cut to one byte, so the kit films would be partly silent.
2. **Stand-in sounds for films without an `.ALL`: medium**, a curation job mapping stock sample ids to CC0 effects, like the open models.
3. **Music: hard, deferred.** The music chunks are Miles XMIDI and FM data, which need a synthesiser.

## Decisions

The owner agreed with every recommendation on 2026-12-09.

| # | Question | Decision |
|---|---|---|
| D1 | Browsers | WebGPU only |
| D2 | Default island | The kit island; clean-room only without the kit |
| D3 | How the meshes ship | glTF files and runtime fitting; bake only if phase 0 shows the fit is too slow |
| D4 | Hosting | GitHub Pages under the research site; revisit if bandwidth or headers bite |
| D5 | Films without the visitor's files | Kit films plus drag-and-drop; a gallery only per film, with its author's permission |
| D6 | Default look | Decided on phase 0's frame times, leaning modern with quality presets |
| D7 | Kit in the distributable zip | No; it fetches the kit from our site, so a takedown reaches every copy |
| D8 | Sound | Silent for the first versions |
| D9 | Retail game folder | Yes, in phase 4 |
| D10 | Page name | "Stunt Reel film player", with the non-affiliation notice |
| D11 | `stunt-core` timing on wasm | Compiled out on wasm |
| D12 | Kit films | A toggle defaulting to their own `.ALL` |
| D13 | Page-stated CC0 packs | Ship them, as `NOTICE.md` records |
