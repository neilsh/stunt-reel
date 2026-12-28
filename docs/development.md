# Development guide

Setup, project layout and the how-to index for working on `stunt-reel`; the [task map](tasks.md), the gate, CI and toolchain references are on their pages, and each task's commands are a [how-to guide](#how-to-guides).
The project overview is in the [README](../README.md); contributor and agent rules are in [`AGENTS.md`](../AGENTS.md).

## Requirements

- **[mise](https://mise.jdx.dev/)** (recommended environment and tool manager)
- **[Rust](https://www.rust-lang.org/)** 2024 edition (MSRV 1.100; the pinned toolchain is 1.100.1), managed via `mise` or `rustup`
- **[uv](https://docs.astral.sh/uv/)** (installed by `mise`, which pins the exact version; `required-version` in [`pyproject.toml`](../pyproject.toml) refuses a standalone uv older than that pin) and **Python ≥ 3.15** (mise installs the pinned interpreter; under `mise`, `[tool.uv] python-preference` keeps uv on it instead of downloading a newer one the floor allows)
- **ALSA headers, on Linux** (`sudo apt install libasound2-dev pkg-config`): `stuntreel`'s sound builds against them; `mise run ensure` prints this line when they are missing, and `cargo build -p stunt-cli --no-default-features` builds without them
- **[ffmpeg](https://ffmpeg.org/)** on `PATH` (for `--video` export, `composite-video`, `video-derive` and `stream-encode`)
- **[dosbox-automation](https://github.com/dosbox-automation/dosbox-automation) `0.85.1`** (a DOSBox Staging fork with a REST and Lua API; Windows x64 portable zip, or a Linux tarball in a cloud session; installed by `mise`)
- **Java 21 (Temurin)** and **Kaitai Struct Compiler `0.11`** (managed via `mise`; needed for the `.ksy` checks: the gate's schema-compiling tests and the corpus checks)

---

## Setup

### 1. mise

```powershell
mise trust     # once per fresh clone, if mise asks you to trust the config
mise install   # pinned toolchains, dosbox-automation, Kaitai compiler
mise run init  # optional: seed target/, set the hooks path and uv sync now
```

Pinned versions live in [`mise.toml`](../mise.toml); `mise run init` runs `uv sync`, which installs the `kaitaistruct==0.11` runtime for the schema checks.
`mise run init` also points git's `core.hooksPath` at the committed [`.githooks/`](../.githooks/), whose pre-commit hook runs `mise run pre-commit` (see [quality gate](quality-gate.md)).
Tasks live in [`mise-tasks/`](../mise-tasks/), one file per area; add a new file to the `[task_config]` list in `mise.toml`, or mise will not read it.
Each task carries one tag, its file's name, which `mise run help` groups by, and a one-sentence description.
A Python task's usage goes in its script's docstring, or a subcommand's in that subparser's `description`, which `--help` shows; `test-rust` passes its arguments to `cargo test` instead.
A task that builds Rust takes `extends = "rust-build"`, the template in `mise.toml`.
A new or renamed task is `family:name` or one word that is clear alone, and a renamed one keeps its old name as an `alias`, or as a hidden wrapper in `mise-tasks/old-names.toml` where it became a subcommand ([ADR 0076](adr/0076-mise-task-names-tags-and-aliases.md)).

> [!NOTE]
> The quality gate (`mise run check`) runs on Linux, macOS and Windows.
> Capture and corpus workflows need dosbox-automation (Windows locally, Linux in a cloud session) and a local corpus, and parity needs a capture; elsewhere you can still build, test and render from synthetic fixtures.

### 2. dosbox-automation

`mise install` puts `dosbox` on the `mise` path; `capture-ref`, `film:archive make` and `play` find it through `mise exec` (or `DOSBOX_AUTOMATION_EXE`).
Nothing is registered with an agent: each run stages a mount and a conf under the data root (`<data>/stage/<film>-<label>/`), starts the emulator on a free web-server port with a random bearer token passed in the environment, and talks to it over REST.
A capture is a plan, a trace pass and a dump pass of Lua that Python checks against each other ([ADR 0025](adr/0025-capture-runs-are-plans-not-sessions.md)), so two runs never collide.

### 3. Worktrees and the shared data root

Several agents can work at once, each in its own `git worktree` under the primary checkout's gitignored `.claude/worktrees/` or `.agents/worktrees/`, where `mise run reap` looks for merged worktrees; one candidate with modified or untracked files stops the whole batch unless `--stash-dirty` or `--discard-untracked` allows it.
The game files and the captures are gitignored, so they live once per machine instead of once per checkout:

```text
<parent-of-checkout>\stunt-reel.data\   corpus\{stisldem,siarchive,stuntisl,patches}, captures\<film>\{frames,archives}\, captures-video\<film>\
```

Code reads them there through `stunt_reel.dataroot` (`data_root()`, `corpus_root()`, `resolve_data_path()`), so a worktree holds no link and needs no setup step; a `--film corpus/...` argument resolves against the data root too, and a clone that keeps its game files in its own `corpus/` is read there only when `STUNT_DATA_ROOT` is unset, the data root has no `corpus/` directory at all (an empty one still wins), and the primary checkout's `corpus/` holds a folder of game files ([ADR 0036](adr/0036-worktrees-reach-shared-state-by-configuration.md)).
Build outputs, the Python tool caches and `.venv` stay per worktree (see [Shared tool cache](toolchain.md#shared-tool-cache)).
`STUNT_DATA_ROOT` names a different data root, and `mise run init -- --migrate` first converts an old-layout data root (`stisldem`, `si_archive`, `oracle`, `target_bin`, `reference`) to the layout above, refusing a root that holds both old and new names, then moves an existing in-checkout `corpus/` into it.
Worktrees an older `init` linked keep their junctions until reaped: `reap` finds them as reparse points and unlinks them, and `LINK_TARGETS` in `python/stunt_reel/dataroot.py` names the old paths for `init`'s report and `--migrate`.

A film needs an `.ALL` to be captured: one beside its `.FLM`, one rebuilt from its committed manifest, or one `film:archive make` stored ([Make a film's archive](howto/make-a-films-archive.md)).
Nothing writes `corpus/`.
A film has one capture of each kind, and a successful `capture-video` replaces the old one by swap; the `capture-ref` replacement rule, `video-derive`, `stream-encode` and segmented replay are in [Manage a film's captures](howto/manage-a-films-captures.md).
Parity scores a film against its frame capture only while the content hash [`research/parity/references.toml`](../research/parity/references.toml) pins still matches, so promoting a capture is a reviewed commit, and a machine without it, or with a replaced one, fails naming the film ([ADR 0022](adr/0022-captures-are-add-only-beside-a-read-only-corpus.md), [ADR 0028](adr/0028-a-film-has-one-capture-of-each-kind.md)).
Retire a worktree the way its tool does, or an older linked one with `mise run reap -- --yes`, which unlinks the junctions before `git worktree remove` runs; `mise run clean -- --yes` only clears outputs of a checkout you are keeping.
See [ADR 0008](adr/0008-worktrees-share-one-read-only-data-root.md) and [ADR 0018](adr/0018-reaping-unlinks-the-data-root-links-first.md).

The corpus ships the unpatched 1992 executables; `mise run game-builds` makes an unpatched and a Patch #3 tree under `<data>/builds/`, which `capture-ref` and `film:archive make` pick by default (the build the film's `references.toml` row names, else `patch3`) and `play` runs with `--game`, and a capture records which `PLAYONE.EXE` it ran in `meta.json` ([Build the game builds](howto/build-the-game-builds.md), [`research/playone-exe/patch3.md`](../research/playone-exe/patch3.md)).

---

## Project Structure

| Path | Contents |
| --- | --- |
| `crates/stunt-core/` | Seam contracts, `.RES`/`.ALL`/`.SOD`/`.FLM` parsers, and the `.SOD` bytecode VM |
| `crates/stunt-audio/` | Our version of the game's AdLib music driver on the `oplon` chip emulator: a song and the `VDATA.BIN` timbres to PCM; reads no file ([ADR 0074](adr/0074-the-music-synth-is-our-driver-on-oplon.md)) |
| `crates/stunt-render/` | `wgpu` pipelines, Mode 13h palette LUT, headless renderer |
| `crates/stunt-parity/` | Parity artifact port: typed, versioned, validated render, capture, video and report documents, and their committed JSON Schemas in `schema/`, which the Python adapter is tested against ([ADR 0048](adr/0048-the-python-parity-adapter-is-checked-against-a-generated-schema.md)); the [crate docs](../crates/stunt-parity/src/lib.rs) say how to regenerate them |
| `crates/stunt-cli/` | `stuntreel` binary: interactive/headless presentation plus the `parity`, `export-gltf`, `map-contacts`, `shape-views`, `sod-trace`, `film-slots`, `film-shapes`, `film-catalogue`, `xmidi-catalogue`, `sound-catalogue`, `music-wav`, `palette-nearest`, `cad-export`, `model-sizes`, `set` and `script` subcommands |
| `crates/stunt-script/` | Films written as TOML scripts: types, loading, checks, the build into a film and the export of one; reads no file ([ADR 0084](adr/0084-films-can-be-written-as-toml-scripts.md), [the format](film-script.md)) |
| `crates/stunt-score/` | The parity engine as a library, with no GPU dependency: SSIM/IoU scoring, the render store, the render and capture documents' reader and writer; `stuntreel parity` calls it |
| `python/stunt_reel/tac/` | dosbox-automation harness: Lua generator, REST client, capture plans, staging, MAKEONE driver — [`research/playone-exe/dosbox-x-legacy.md`](../research/playone-exe/dosbox-x-legacy.md) |
| `crates/stunt-gltf/` | glTF 2.0 (`.glb`) exporter for shapes, single scene frames and animated films, driven by `stunt-cli export-gltf` |
| `python/scripts/` | Entry points for capture, parity, format and documentation checks (e.g. `capture_playone_reference.py`, `parity_run.py`, `parity_sweep.py`, `verify_schemas_corpus.py`, `verify_formats_docs.py`) plus maintenance tools |
| `tests/` | Python suite and synthetic fixtures — [`tests/fixtures/README.md`](../tests/fixtures/README.md); Rust integration tests live in `crates/*/tests/it/` (one `it` binary per crate that has one: add a test as a module in `it/main.rs`, run one with `cargo test -p <crate> --test it -- <module>::`), apart from stunt-render's GPU tests in `tests/gpu/`, which stay a second binary so the hang-rate loop can run them alone, and the separate test files of `stunt-gen` and `stunt-plane-wasm` |
| `docs/` | Living spec, architecture routing, ADRs, and guides (`howto/`, `agents/`) |
| `manifests/all/` | One committed TOML manifest per film whose `.ALL` `film:archive make` stored: the game items the archive is rebuilt from, with their hashes ([ADR 0032](adr/0032-a-films-archive-is-committed-as-a-manifest.md)) |
| `research/` | Format specifications beside their `.ksy` layouts plus `PLAYONE.EXE` analysis notes — [`research/formats/INDEX.md`](../research/formats/INDEX.md) |
| `corpus/` | Gitignored demo, full retail install (`stuntisl/`), patches and archive data, kept in the shared data root (`<data root>/corpus/`) and read through `stunt_reel.dataroot`; the checkout's `corpus/` holds only the tracked READMEs — [`corpus/README.md`](../corpus/README.md) |
| `build/` | Gitignored outputs: `build/parity/{ours,report}/` and `build/gltf_output/`; the captures live in the data root, `<data root>/captures/` (ADR 0036); `build/oracle/` holds the synthetic oracle trajectory |
| `tools/dosbox/` | `dosbox-utils.conf`, a by-hand profile for the period utilities — [`tools/dosbox/README.md`](../tools/dosbox/README.md) |

---

## How-to guides

One task per file in [`docs/howto/`](howto/):

- [Play a film in the original player](howto/play-a-film.md)
- [Build the unpatched and Patch #3 game trees](howto/build-the-game-builds.md)
- [Make a film's archive](howto/make-a-films-archive.md) with `MAKEONE.EXE`
- [Score a render change against `PLAYONE`](howto/score-a-render-change.md): capture a reference, render, score and compare
- [Judge a candidate against a baseline](howto/judge-a-candidate-against-a-baseline.md): the sweep's verdict, pictures and figures, and `mise run judge`
- [Render a film in the native engine](howto/render-a-film.md): interactive, at an interval, or at chosen ticks
- [Render quick stills of a film](howto/render-quick-stills.md): a few ticks in either look, in seconds, for iterating on a visual change
- [Audit a film's modern look](howto/audit-a-films-modern-look.md): Ember looks for broken things, Haiku and the agent check them
- [Render the modern look](howto/render-the-modern-look.md): its commands and flags; how each part draws is in [The modern look](modern-look.md)
- [Write a film script](howto/write-a-film-script.md): a film from TOML, built, rendered and changed
- [Export a film to video or glTF](howto/export-a-film.md)
- [Export a set to glTF](howto/export-a-set.md)
- [Edit a set in Blender](howto/edit-a-set-in-blender.md)
- [Inspect a shape's geometry](howto/inspect-a-shape.md): `sod-trace`, `shape-views`, `shape-diff`
- [Browse shapes in the shape atlas](howto/browse-shapes-in-the-shape-atlas.md): each shape's game original, open models, film frames and notes, with `mise run shape-atlas`
- [Review open models in 3D Builds](howto/review-open-models-in-3d-builds.md): spin, measure and comment on a model with `mise run cad-export`
- [Catalog the stock shapes](howto/catalog-the-stock-shapes.md): names, polygon kinds, colour families and screen coverage in the vault films
- [Validate the format catalog against the corpus](howto/validate-formats-against-the-corpus.md)
- [Run the GPU tests](howto/run-the-gpu-tests.md) under the per-test hang deadline
- [Run the gate under a harness deadline](howto/run-the-gate-under-a-harness-deadline.md): the scoped half for a capped call
- [Verify a site release](howto/verify-a-site-release.md): check the Pages attestation of `SHA256SUMS` or the SBOM
- [Set up the cloud environment](howto/set-up-the-cloud-environment.md): the R2 read token, the setup script and rotating the token
- [Publish cloud archives](howto/publish-cloud-archives.md): pack and upload the pinned game archives
- [Fetch a cloud archive](howto/fetch-a-cloud-archive.md): fetch an on-demand archive and check what a session holds
- [Take down a hosted film](howto/take-down-a-hosted-film.md): hold a community film script off the site
- [Build Mesa in a cloud session](howto/build-mesa-in-a-cloud-session.md)
- [Render on lavapipe beside a GPU](howto/render-on-lavapipe.md): name the mesa-dist-win ICD and pass `--software-only`
- [Run the class agreement batch](howto/run-the-agreement-batch.md): measure and pin where lavapipe and the GPU differ
- [Measure a headless render's memory](howto/measure-a-renders-memory.md): `--report-memory` prints the stage and peak resident set
- [Time a headless render](howto/time-a-headless-render.md): `--report-timing` prints the start-up phases and the loop time
- [Count a render's instructions](howto/count-a-renders-instructions.md): `mise run icount` gates a CPU-side perf change on a Valgrind count, and `mise run icount -- --suite` is the standard three-span check
- [Take a commit from another session's branch](howto/take-a-commit-from-another-session.md)
- [Manage a film's captures](howto/manage-a-films-captures.md): replace, derive from and segment a stored capture
- [Fix a branch another worktree holds](howto/fix-a-branch-another-worktree-holds.md): a stack layer or another session's open PR

---

## Development & Quality Assurance

The gate script, its step list, the pre-commit hook and its lanes are in [quality gate](quality-gate.md), and CI in [CI](ci.md).

A quick map of the common tasks (the gate and its halves, formatting, lint, typecheck, coverage, the capture and parity tools) is [`tasks.md`](tasks.md); `mise run help` lists the tasks by group (`-- --group parity` for one group, `-- --hidden` adds the hidden ones), and `mise tasks` lists them flat.

### Commit messages

The subject is a Conventional Commit, e.g. `feat(core): add a parser`.
Write a body whenever a reviewer would have to ask "why this way?": what forced the change, the cause with the offset, measurement or journal entry that proves it, and what you rejected.
One paragraph, then a bullet per file when several move together; never retell the diff.
Renames, formatting and generated files need none.
Longer reasoning belongs in the owning note or an ADR, cited from the body.
The commit-msg hook (`mise run commit-msg-check`) checks the subject and, on a commit that changes a work spec or plan (`spec.md`, `plan.md`, `spec-<topic>.md` or `plan-<topic>.md`), the `Fresh-review:` trailer that [AGENTS.md § Committing](../AGENTS.md#committing) rule 5 asks for; a pull request's required checks, not the message, prove the full gate on the branch tip ([ADR 0044](adr/0044-commit-messages-carry-no-gate-line.md)), or only its docs half for a docs-only pull request ([ADR 0047](adr/0047-ci-scopes-a-docs-only-pull-request.md)).
A commit from another session's branch keeps its author, which the pre-push hook rejects, so [re-commit it](howto/take-a-commit-from-another-session.md).

A pull request's title becomes its squash commit's subject, so it is a Conventional Commit too, ending with the issue or issues it serves: `fix(parity): repin the reference films (#305)`, or `(#305, 2/2)` for one PR of a stack.
GitHub appends the PR's own `(#N)` on merge, so leave it out of the title; a PR that serves no issue names none.
The `PR title` workflow checks the title with the commit-msg hook's own subject rule and re-runs when the title is edited; CI checks no pull request's individual commit messages, so only the local hook sees those.
The repository owner turns off rebase merging and sets squash merges' title to "Pull request title", so the checked title is the one that lands ([ADR 0026](adr/0026-commit-hooks-run-the-gates-own-tasks.md#amendment-2026-11-15-ci-checks-the-pull-request-title)).

### Docstrings and doc comments

A Python docstring or Rust `///` comment states the contract a caller needs, in the fewest words that carry it:

- The first line says what the item returns or does, in one sentence.
- Further lines carry only what the signature hides: units and coordinate frame, constraints on inputs, what is raised or returned on failure, side effects (files written, processes started, caches reused), and the anchor, ADR or research note that owns the reasoning.
- Parameters are named inline (*flm*, `data`); their types live in the annotations.
- The why, the history and the alternatives ruled out live in the owning research note or ADR.
  Code cites a document by its path, a registered anchor token (`[MEM-*]`, `[FMT-*]`, `[I*]`), or a heading as `<path>.md#<heading>`, rather than by a section number, which no check reads; the gate fails a heading the file lacks ([ADR 0064](adr/0064-code-cites-a-notes-heading-by-a-checked-link.md)).
- Rust keeps the `# Errors` and `# Panics` sections clippy's pedantic lints require, one line per case.

Most land under 60 words.
A longer one usually narrates the body; move the narration into a comment beside the code it explains, or drop it.

### Markdown line breaks

Start each sentence on its own line.
Never break inside inline math, or inside a link or code span: the link checker reads those only to a line end.
Exceptions and why: [ADR 0051](adr/0051-markdown-breaks-lines-at-sentences.md).
