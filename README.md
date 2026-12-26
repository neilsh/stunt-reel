# stunt-reel

> [!NOTE]
> **Independent fan project.** Not affiliated with or endorsed by the publisher or rights holders of *Stunt Island*, and not sold by us.
> The game's files are not part of this repository, apart from a few small, credited exceptions, and our licences cover only our own work in it: see [`NOTICE.md`](NOTICE.md).

[![CI](https://github.com/neilsh/stunt-reel/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/neilsh/stunt-reel/actions/workflows/ci.yml)

Format analysis, documentation, and modern reconstruction for *Stunt Island* (1992, Walt Disney Computer Software / The Assembly Line): offline-tested Rust and Python parsers for its file formats, a native `wgpu` renderer (`stuntreel`) that plays the standalone film reels, and a dosbox-automation harness that captures frames from the original `PLAYONE.EXE` to check the renderer against.

> [!WARNING]
> **Work in progress (pre-alpha).**
> This is an active reverse-engineering project, not a finished product or a game you can install and play.
> Formats, APIs, command lines and documentation change without notice, and parts of the rendering are known to differ from the original.
> It is developed in collaboration with AI coding agents; [`AGENTS.md`](AGENTS.md) is the contributor guide.

You need your own lawfully obtained copy of the files you want to analyse or play — see [Legal & assets](#legal--assets).

https://github.com/user-attachments/assets/247e58bd-f4c1-44cb-9f64-92ccfcba8f1f

*Five clips from `INTRO.FLM`, `LOCATION.FLM`, `TRAINTNL.FLM` and `BOMB.FLM`, 28 s: capture from the original player, Classic (Mode 13h), Modern and Diagnostic renders ([play the clip](work/2026-12/1842_readme-showcase-script-run/images/intro-2650-readme-showcase-script.mp4)).*

[![The plane toy: a blue and white biplane open model with sliders for every plane recipe field](work/2026-12/1891_plane-web-toy/images/plane-toy-7F37.png)](https://neilsh.github.io/stunt-reel/toys/plane/)

*[Try the plane toy](https://neilsh.github.io/stunt-reel/toys/plane/): edit an open-model plane in your browser (the generator compiled to WebAssembly) and copy the row back into `data/open/packs/stunt-gen/plane.toml`.*

[![The film player: INTRO.FLM's red triplane on the airfield in the modern look, with film, look, play, speed and seek controls](work/2026-12/2129_web-player/images/film-player-intro-modern.png)](https://neilsh.github.io/stunt-reel/player/)

*[Play a film in your browser](https://neilsh.github.io/stunt-reel/player/): the demo's `CTRY.FLM` and `INTRO.FLM`, or your own `.FLM` and `.ALL`, in the Classic, Modern or Diagnostic look (the renderer compiled to WebAssembly, drawing with WebGPU). It needs WebGPU: tested in desktop Chrome, and in headless Firefox on Linux with a software GPU; Safari is untested.*

---

## Status

| Area | State |
| --- | --- |
| File formats (`.RES`, `.ALL`, `.SOD`, `.FLM`, `.SET` and auxiliaries) | Documented in [`research/formats/`](research/formats/INDEX.md) with Kaitai Struct layouts; parsed in `stunt-core`. Some fields are still hypotheses — each claim carries an evidentiary tier. |
| `.SOD` display-list VM and film timeline | Implemented; a few opcodes and timing details are still open. |
| Native renderer (`stuntreel`) | Plays the demo films `CTRY.FLM` and `INTRO.FLM` at 50 Hz with a free camera, and with their music on `M`. Terrain colours, some actor placement and level of detail do not yet match the original. |
| glTF export | Shapes, single film frames and whole films as animations. |
| Parity loop | Scores rendered frames against frames captured from the original player, by the method in [`research/parity/measurement/method.md`](research/parity/measurement/method.md). |
| Platforms | The build and test gate runs on Linux, macOS and Windows. Capture needs dosbox-automation (Windows locally, Linux in a cloud session) and your own copy of the demo; parity also needs a capture. |
| Web player | Plays films in the browser, where a film's plane can be taken over and flown with our own flight model ([#2499](https://github.com/neilsh/stunt-reel/issues/2499)). |
| Not planned | The game's own flight simulator and authoring tools (`STUNT.EXE`). See [`docs/SPEC.md`](docs/SPEC.md#21-explicit-scope-boundaries--non-goals). |

---

## Quick start

You can build and test everything without any game files:

```powershell
mise trust && mise install   # pinned toolchains (Rust, Python, uv, Java, dosbox-automation, Kaitai)
mise run init                # optional: seed target/ and sync .venv now; exits 1 until the game files are in place
mise run check               # format, lint, module layers, typecheck and tests, Rust and Python
```

To render a film you need the *Stunt Island* demo (`stisldem`) in the shared data root, `<data root>/corpus/stisldem/` (`<data root>` is `STUNT_DATA_ROOT`, or `stunt-reel.data` beside the primary checkout), described in [`corpus/README.md`](corpus/README.md):

```powershell
cargo run -p stunt-cli -- "<data root>/corpus/stisldem/VAULT/CTRY.FLM" --all "<data root>/corpus/stisldem/VAULT/CTRY.ALL"
```

Space pauses, M turns sound on and off (off at start), C toggles authored/free camera, WASD/QE fly the free camera, Esc exits.
On Linux, building `stuntreel`'s sound needs the ALSA headers (`sudo apt install libasound2-dev pkg-config`); see the [development guide](docs/development.md#requirements).
Headless rendering, video and glTF export, reference capture and the parity loop are in the [development guide](docs/development.md).

---

## Where to look

| Document | Covers |
| --- | --- |
| [`docs/development.md`](docs/development.md) | Requirements, setup, project layout, the how-to index; the `mise` task map is in `docs/tasks.md` |
| [`docs/quality-gate.md`](docs/quality-gate.md), [`ci.md`](docs/ci.md) | The gate's steps and scope, its pre-commit hook, the test kinds, and the GPU and Windows `PermissionError` notes; CI's jobs and required checks |
| [`docs/modern-look.md`](docs/modern-look.md), [`modern-look-finishes.md`](docs/modern-look-finishes.md), [`modern-look-particles.md`](docs/modern-look-particles.md), [`modern-look-sky.md`](docs/modern-look-sky.md) | How `--look modern` draws a film: geometry, light and fog; shadows, finishes and surface detail; explosions and smoke; sky, time of day and lamps |
| [`docs/toolchain.md`](docs/toolchain.md) | Running pinned tools, shared caches and target seeding, Python dependency policy and Renovate |
| [`docs/windows-acl.md`](docs/windows-acl.md) | Windows mandatory integrity labels and ACL failures on checkouts and shared caches, diagnosis and owner repair |
| [`docs/SPEC.md`](docs/SPEC.md) | Goals, invariants `[I1]`–`[I8]`, evidentiary tiers, verification matrix |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md), [`architecture-python.md`](docs/architecture-python.md) | Module routing to specification anchors and research notes (Rust, then Python) |
| [`research/formats/INDEX.md`](research/formats/INDEX.md) | Format catalog and Kaitai layouts |
| [`research/playone-exe/`](research/playone-exe/) | `PLAYONE.EXE` disassembly notes: startup, memory map, display-list VM, capture harness |
| [`research/parity/`](research/parity/) | How rendered frames are compared with the original, and the dated results |
| [`research/render-perf/`](research/render-perf/) | How fast a headless render runs, and how we time it |
| [`GLOSSARY.md`](GLOSSARY.md) | Project vocabulary: film, slice, tick, shape, slot |
| [`docs/adr/`](docs/adr/) | Accepted design decisions, one record each |
| [`tests/fixtures/README.md`](tests/fixtures/README.md) | Synthetic fixtures the offline tests use |
| [`NOTICE.md`](NOTICE.md) | Provenance, game-derived data and third-party credits; open-model packs in [`assets/packs/CREDITS.md`](assets/packs/CREDITS.md) |
| [`AGENTS.md`](AGENTS.md) | Contributor directives and standard operating procedures |

---

## Legal & assets

*Stunt Island* and related marks are trademarks of The Walt Disney Company.
This is an unofficial, non-commercial research and preservation project: it is not affiliated with, authorised by, or endorsed by The Walt Disney Company or The Assembly Line.

The game's executables and data files are not part of this repository.
`corpus/` is gitignored and every test runs offline against synthetic fixtures; you must supply your own lawfully obtained copy of any retail files.
Two small game-derived tables are committed as documented exceptions because the renderer needs them for format fidelity — the 256-entry master palette (768 bytes) and an 18-entry SOD scale table.
The small data files for a clean-room open-model island (`data/open/`) and a short clip of our own render, which a blog post cites, are exceptions too; all are credited and described in [`NOTICE.md`](NOTICE.md).
Quoted manual text and cited community research remain under their original terms.

See [`NOTICE.md`](NOTICE.md) for provenance and third-party credits, and [License](#license) for the licence split.

---

## Contributing

Issues are welcome.
For anything larger than a small fix, please open an issue before a pull request so we can agree on the approach.
This is a small project with no promised response times.
Before opening a pull request, run `mise run check` and read [`AGENTS.md`](AGENTS.md).
Report vulnerabilities privately as described in [`SECURITY.md`](SECURITY.md).

## License

Original code and schemas are dual-licensed under [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE), at your option.

Original documentation and research notes are licensed [CC BY 4.0](LICENSE-CC-BY-4.0).

These licences cover only what is in this repository.
Game-derived material (the raw palette and scale tables, and rendered clips), the game's name, quoted manual text, and cited community work are not relicensed by this project and remain under their own terms — see [`NOTICE.md`](NOTICE.md#what-the-licence-covers).
