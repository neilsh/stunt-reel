"""Run the quality gate as concurrent lanes of steps and print a verdict.

``mise run check`` used to be a ``depends`` chain: each task printed its own output, nothing
gave a verdict, and the quiet halves ran a shorter step list than the full gate. This script
runs the leaf steps, prints one line per step plus a failing step's tail, writes the complete
output to ``target/check.log``, and ends with PASS or FAIL. The commands stay defined in
``mise-tasks/``: each step is executed as ``mise run <task>``, so there is no second copy of the
gate to drift. See [ADR 0014](../docs/adr/0014-the-gate-is-one-ordered-script.md).

Steps run as *lanes*: the steps in one lane run in order, and lanes run at the same time. A lane
is the unit of an exclusively held resource, so the cargo steps that build into one target
directory share a lane, while a step that only reads files, or builds into a target directory of
its own, gets a lane of its own. See [ADR 0016](../docs/adr/0016-the-gate-runs-independent-lanes.md).

The gate reports every failing step, not just the first: lanes keep running so one run names all
of them. The plan is one step list for the whole gate and for each half.

The ``docs`` half runs only the documentation tests (``test-py-docs``, ``pytest -m docs``): a
change that touches no Python still runs them, since a Rust or Markdown change can break a cited
path. ``classify`` sorts a changed path into a category, and ``scope_for`` turns the categories into
the halves a run needs, or the full gate with a reason. See the scoped-gate plan,
``work/2026-11/scoped-gate/spec.md``.

``gate.py all`` also decides apart from the halves whether stunt-render's ``gpu`` test binary runs
(``gpu_needed``, ADR 0038). When no changed path reaches it, ``test-rust`` gets
``STUNT_GPU_PART=0/1``, which makes ``test_rust.py`` run only ``cargo test --workspace``.

``STEP_ENV`` holds the environment a step runs with only inside the gate. The Python test steps
set ``STUNT_REQUIRE_KSC=1``, so a missing Kaitai compiler fails the gate instead of skipping the
schema contract test, and ``STUNT_REQUIRE_PREK=1`` does the same for the commit hooks' prek test.
It also runs pytest across every core (``-n auto --dist loadgroup``, which still spreads
ungrouped tests but keeps a marked group on one worker), the gate's longest lane; a scoped
``mise run test-py -- <file>`` stays in one process, where starting workers would cost more than
it saves.

``gate.py all`` reads the branch's changed paths from git and runs only the halves they need;
``--full``, a set ``CI``, an unclassified path, no changes, or paths git cannot give run the full
gate. The paths are counted from the merge base with ``origin/main`` when that ref resolves, else
with ``main``: a local ``main`` is often stale, and counting from it charges the branch with every
commit that has landed since. ``--base`` names another ref. ``gate.py scope`` prints
``docs_only=true`` when the changed paths need only the docs half, else ``docs_only=false``
(also when git cannot give the paths), and ``msrv_differs=true`` when Cargo.toml's
``rust-version`` and mise.toml's rust pin name different major.minor versions, or when either
manifest cannot be read or names no version (else ``false``), and exits 0; CI's ``scope`` job
reads both ([`ci.yml`](../../.github/workflows/ci.yml)). With ``--changed-paths-file`` (a
NUL-separated list), ``--cargo-toml`` and ``--mise-toml`` it classifies those files as data
instead of reading this checkout's git and manifests, so CI can run the base revision's copy of
this script over the pull request's paths and manifests (#2656): a pull request never supplies
the classifier, only the data it classifies.

A Rust test that finds no usable adapter writes a ``[test] Skipping ...`` line straight to stderr,
past ``cargo test``'s capture of a passing test's output; the gate counts those lines in
``test-rust``'s output and prints ``skipped_note`` before the verdict, so a skipped GPU test is not read as a pass
(issue #1114).

Three guards stop a run that could not pass. The gate runs as plain ``python`` (ADR 0014), so
``python_pin.guard`` first hands it to the interpreter ``mise which python`` names when PATH gives
one older than ``requires-python``, or exits 1 naming the version it needs: loading a
``stunt_reel`` module there raises ``SyntaxError`` before any step could run (issue #884).
``scope`` skips the guard and those loads, reading git through ``changed_paths`` alone, which
parses on pre-3.15 Python, so CI's ``scope`` job runs it on the runner's stock Python without a
mise install (ADR 0047). Before
a Python or docs step, the ``uv`` on PATH must be the version ``mise.toml`` pins: a stale
standalone uv ahead of mise's otherwise fails only in ``test-py``, after every other step. And
each step gets a temp directory that works (``temp_env``) and ``STEP_TIMEOUT_S`` (``--step-timeout``); a step past it is killed with its child
processes and reported as failed, where a hung test would otherwise hold the gate until stopped
by hand.

Usage: ``python python/scripts/gate.py {all|rust|py|docs|scope} [--full] [--base REF] [--tail N]
[--step-timeout S]``
"""

from __future__ import annotations

import argparse
import contextlib
import functools
import importlib.util
import os
import re
import shutil
import subprocess
import sys
import threading
import time
import tomllib
from concurrent.futures import ThreadPoolExecutor, wait
from dataclasses import dataclass, field
from pathlib import Path, PurePosixPath
from typing import TYPE_CHECKING, Literal, TextIO

import python_pin

if TYPE_CHECKING:
    from collections.abc import Mapping, Sequence
    from types import ModuleType


def _guard(argv: Sequence[str] | None = None) -> int | None:
    """Hand the gate to mise's Python when this one is below ``requires-python``.

    None to carry on with this interpreter, else the status the command ends with.
    """
    return python_pin.guard(Path(__file__).resolve(), list(sys.argv[1:] if argv is None else argv))


def _load_stunt_reel(name: str) -> ModuleType:
    """Load ``stunt_reel/<name>.py`` by path: the gate runs as plain ``python`` (ADR 0014).

    Importing the ``stunt_reel`` package would pull in its dependencies, so a
    standard-library file is loaded alone.
    """
    path = Path(__file__).resolve().parent.parent / "stunt_reel" / f"{name}.py"
    spec = importlib.util.spec_from_file_location(f"stunt_reel_{name}", path)
    if spec is None or spec.loader is None:
        raise ImportError(f"cannot load {path}")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


@dataclass(frozen=True)
class _GateModules:
    """The ``stunt_reel`` modules that execute a step, loaded on first use."""

    process_tree: ModuleType
    uv: ModuleType
    timeout_exit: int


@functools.cache
def _modules() -> _GateModules:
    """Load the ``stunt_reel`` modules a step needs; ``scope`` never calls this.

    They use Python 3.15's PEP 810 ``lazy from``, and ``process_tree`` uses 3.14 syntax, so only
    a run that will execute a step loads them.
    """
    process_tree = _load_stunt_reel("process_tree")
    # The uv check init and ensure share, loaded the same way for the same reason.
    return _GateModules(process_tree, _load_stunt_reel("uv"), process_tree.TIMEOUT_EXIT)


def _load_gate_modules() -> None:
    """Load the modules before the first step, once the guard may have handed the run on."""
    _modules()


@functools.cache
def _changed() -> ModuleType:
    """The ``stunt_reel`` module that names a branch's changed paths, loaded on first use.

    Only ``scope`` and ``all`` need it. It is standard-library only and parses on Python older
    than 3.15, so ``scope`` loads it before the guard, on CI's stock Python.
    """
    return _load_stunt_reel("changed_paths")


def uv_pin(mise_toml: Path) -> str:
    """The uv version *mise_toml* pins."""
    pinned: str = _modules().uv.uv_pin(mise_toml)
    return pinned


def uv_problem(pin: str, found: str | None, report: str, on_path: Sequence[str]) -> str | None:
    """The message naming a uv that is not the pinned one, or None for one that is."""
    problem: str | None = _modules().uv.uv_problem(pin, found, report, on_path)
    return problem


_SCOPE_FLAGS = frozenset({"-h", "--help", "--full"})
_SCOPE_VALUE_FLAGS = frozenset(
    {
        "--base",
        "--tail",
        "--step-timeout",
        "--changed-paths-file",
        "--cargo-toml",
        "--mise-toml",
    }
)


def _is_scope_argv(argv: Sequence[str]) -> bool:
    """Whether *argv* makes ``scope`` the half, past the flags that may precede it."""
    arguments = iter(argv)
    for argument in arguments:
        if argument == "--":
            return next(arguments, None) == "scope"
        if argument in _SCOPE_VALUE_FLAGS:
            next(arguments, None)
            continue
        if argument in _SCOPE_FLAGS or any(
            argument.startswith(f"{flag}=") for flag in _SCOPE_VALUE_FLAGS
        ):
            continue
        return argument == "scope"
    return False


def _prepare(argv: Sequence[str]) -> int | None:
    """Guard and load the package for a run that executes steps; ``scope`` needs neither.

    ``scope`` reads git's paths and the classifier only, so it must run on the stock interpreter
    of a CI runner: no pinned Python install, no ``stunt_reel`` module (ADR 0047). Flags may come
    before the half. None to carry on, else the status the command ends with.
    """
    if _is_scope_argv(argv):
        return None
    status = _guard(argv)
    if status is not None:
        return status
    _load_gate_modules()
    return None


LOG_PATH = Path("target") / "check.log"

# A whole step's limit: generous enough for a cold `cargo test` build on a CI runner.
STEP_TIMEOUT_S = 1800.0

# The step list is every leaf task, in display order; a task that only aggregates others
# (check, fmt-check, lint, test) must never appear here or the gate recurses. A step added here
# needs a STEP_LANES entry, and _lane_plan refuses to run without one.
STEPS: dict[str, list[str]] = {
    "rust": [
        "fmt-check-rust",
        "deny",
        "lint-rust",
        "test-rust",
        "doc",
        "check-rust-matrix",
        "check-wasm",
    ],
    "py": ["fmt-check-py", "lint-py", "check-layers", "typecheck", "test-py"],
    "docs": ["test-py-docs"],
}

# Each step belongs to one lane. Steps in the same lane run in order, one at a time; lanes run
# concurrently. The lane is the unit of an exclusively held resource, so a cargo step shares its
# lane with every other step that builds into the same target directory: cargo holds an exclusive
# lock there, and two lanes on one directory would only serialise on it. lint-rust and doc share
# target/check and so one lane; check-rust-matrix alone builds target/matrix and owns its lane.
STEP_LANES: dict[str, str] = {
    "fmt-check-rust": "rust-fmt",
    "deny": "rust-deny",
    "lint-rust": "rust-lint",
    "test-rust": "rust-build",
    "doc": "rust-lint",
    "check-rust-matrix": "rust-matrix",
    "check-wasm": "rust-wasm",
    "fmt-check-py": "py-fmt",
    "lint-py": "py-lint",
    "check-layers": "py-layers",
    "typecheck": "py-typecheck",
    "test-py": "py-test",
    "test-py-docs": "py-docs",
}

# The scoped task that runs each half of STEPS (mise-tasks/gate.toml: check-rust, check-py). A failing step
# names the task for its own half, so membership comes from STEPS and cannot drift from the plan.
SCOPED_TASKS: dict[str, str] = {"rust": "check-rust", "py": "check-py", "docs": "check-docs"}

# Steps whose failure `mise run fix` repairs mechanically: ruff's fixable lint findings, ruff
# format and rustfmt. The task itself is defined in mise-tasks/gate.toml beside the steps it mirrors.
FIX_TASK = "fix"
FIXABLE_STEPS = frozenset({"fmt-check-rust", "fmt-check-py", "lint-py"})

# `loadgroup` keeps the tests that share an `xdist_group` name on one worker; ungrouped tests
# spread as `load` spreads them.
# The CI `coverage-py` job sets the same `PYTEST_ADDOPTS` in `.github/workflows/ci.yml`; change both.
_PYTEST_ENV = {
    "STUNT_REQUIRE_KSC": "1",
    "STUNT_REQUIRE_PREK": "1",
    "PYTEST_ADDOPTS": "-n auto --dist loadgroup",
}
STEP_ENV: dict[str, dict[str, str]] = {
    "test-py": _PYTEST_ENV,
    "test-py-docs": dict(_PYTEST_ENV),
}

# What a Rust test writes to stderr, past cargo's capture, to say it skipped for want of a usable
# adapter (`report_skip` in crates/stunt-render/tests/gpu/common/mod.rs, fragment_index.rs, and the
# stunt-cli tests); a skipped test passes, so only this line says so. A skip printed with
# `eprintln!` is captured and not counted.
SKIP_MARKER = "[test] Skipping"
SKIP_HOWTO = "docs/howto/render-on-lavapipe.md"

#: What stunt-render's ``gpu`` test binary is built or run from (ADR 0038); a trailing ``/`` names
#: a tree and ``*`` one path segment. Every crate's manifest is in it, because cargo unifies
#: features across the workspace. tests/test_gate_plan.py checks the binary's crates and the files
#: they read against this list.
GPU_INPUTS = (
    "crates/stunt-render/",
    "crates/stunt-core/",
    "crates/*/Cargo.toml",
    "tests/fixtures/",
    ".cargo/",
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    "mise.toml",
    "mise-tasks/",
    "python/scripts/test_rust.py",
    "python/scripts/gate.py",
)
# The test-rust environment that leaves the gpu binary unbuilt and unrun (test_rust.py).
_NO_GPU_ENV = {"test-rust": {"STUNT_GPU_PART": "0/1"}}

Category = Literal["rust", "python", "docs", "other"]

# The full gate's halves; every other run is a subset of these plus ``docs``.
_FULL = ("rust", "py")
#: Files cargo's tools read, not either test half: rustfmt and clippy configs, plus the manifest.
_RUST_FILES = frozenset({"Cargo.toml", "Cargo.lock", "deny.toml", "rustfmt.toml", "clippy.toml"})
#: Files Python's tests read: the packaging configs and prek, whose hooks' tests are Python.
_PYTHON_FILES = frozenset(
    {"pyproject.toml", "uv.lock", "python-deps.toml", "tach.toml", "prek.toml"}
)
# Documents a Rust test reads from outside crates/ (report_doc.rs checks the parity report's
# field tables, sound_pages.rs the sound catalogue's). tests/test_gate_plan.py finds every such
# read, so this set cannot fall behind.
_RUST_READS = frozenset(
    {
        "research/parity/measurement/report-fields.md",
        "research/formats/audio/sound-effects.md",
        "research/formats/audio/sound-dialogue.md",
        "research/formats/audio/sounds.csv",
        "research/formats/audio/sound-labels.toml",
    }
)
#: The parity data files Python's tests read. ``python``, not ``docs``: test_references,
#: test_expected_file and test_parity_figures carry no ``docs`` marker, so the docs half would
#: skip them, while ``test-py`` runs every test.
_PARITY_DATA = (
    "research/parity/error-examples/",
    "research/parity/expected/",
    "research/parity/readouts/",
)
#: The debugger plans ``tests/test_debug_x_script.py`` reads, a docs-marked test.
_DBX_PLANS = "tools/dosbox-x/plans/"
#: Work-folder artifacts no build reads; the docs half's work-frozen test checks their folders.
#: A work folder's own source and lockfiles stay ``other``: they are code, not records. So does a
#: manifest, even though ``.toml`` is data here: a repro crate keeps its ``Cargo.toml`` beside its
#: ``Cargo.lock`` and source.
_WORK_DATA = frozenset(
    {
        ".avi",
        ".csv",
        ".diff",
        ".json",
        ".mkv",
        ".mp4",
        ".patch",
        ".png",
        ".toml",
        ".txt",
        ".webm",
        ".xz",
    }
)
_WORK_CODE = frozenset({"Cargo.toml"})


def classify(path: str) -> Category:
    """Sort one changed path (git's: ``/``-separated, from the root) into a gate category.

    The first rule that matches wins. Fixtures feed both languages' tests, so they are ``other``
    and run the full gate; a Markdown file under ``crates/`` is Rust, because rustdoc reads it, and so is a document a Rust
    test reads (``_RUST_READS``). Parity data is Python because the tests that read it are, and a
    frozen work folder's data files are docs because only the docs half's work-frozen test reads
    the folder.
    """
    if path.startswith("tests/fixtures/"):
        return "other"
    if path.startswith("crates/") or path in _RUST_FILES or path in _RUST_READS:
        return "rust"
    if path.endswith(".py") or path in _PYTHON_FILES:
        return "python"
    if (path.startswith(_PARITY_DATA) and not path.endswith((".md", ".ksy"))) or (
        path.startswith("research/parity/") and path.endswith(".toml")
    ):
        return "python"
    if path.endswith((".md", ".ksy")):
        return "docs"
    if path.startswith(_DBX_PLANS) and path.endswith(".toml"):
        return "docs"
    if (
        path.startswith("work/")
        and Path(path).suffix in _WORK_DATA
        and Path(path).name not in _WORK_CODE
    ):
        return "docs"
    return "other"


def is_gpu_input(path: str) -> bool:
    """Whether ``GPU_INPUTS`` names the changed *path*."""
    return any(
        path.startswith(entry) if entry.endswith("/") else PurePosixPath(path).full_match(entry)
        for entry in GPU_INPUTS
    )


def gpu_needed(paths: list[str] | None, *, full_flag: bool, ci: bool) -> tuple[bool, str]:
    """Whether the ``gpu`` test binary must run for *paths*, and why.

    ``None`` and no paths need it, and so does an unclassified path outside ``data/``.
    """
    if full_flag:
        return True, "--full"
    if ci:
        return True, "CI is set"
    if paths is None:
        return True, "changed paths unknown"
    if not paths:
        return True, "no changes"
    for path in paths:
        if is_gpu_input(path):
            return True, f"GPU input: {path}"
        if classify(path) == "other" and not path.startswith("data/"):
            return True, f"unclassified path: {path}"
    return False, "no changed path reaches it"


@dataclass(frozen=True)
class Scope:
    """What one ``gate.py all`` run executes, and why.

    ``reason`` says why it is the full gate, ``gpu_reason`` why the ``gpu`` binary runs or not.
    """

    halves: tuple[str, ...]
    full: bool
    reason: str = ""
    paths: dict[Category, list[str]] = field(default_factory=dict)
    gpu: bool = True
    gpu_reason: str = ""


def scope_for(
    paths: list[str] | None,
    *,
    full_flag: bool,
    ci: bool,
    error: str = "",
    base: str = "main",
) -> Scope:
    """Choose the halves for *paths*, or the full gate with the first reason that applies.

    *paths* is ``None`` when they could not be read, and *error* says why. A Rust change runs the
    docs half too; a Python change does not need it, since ``test-py`` runs every test. A GPU
    input, a Python one included, runs the Rust half.
    """
    grouped: dict[Category, list[str]] = {}
    for path in paths or []:
        grouped.setdefault(classify(path), []).append(path)
    unclassified = grouped.get("other", [])
    if full_flag:
        reason = "--full"
    elif ci:
        reason = "CI is set"
    elif paths is None:
        reason = f"changed paths unknown: {error}"
    elif unclassified:
        reason = f"unclassified path: {unclassified[0]}"
    elif not paths:
        reason = f"no changes against {base}"
    else:
        reason = ""
    gpu, gpu_reason = gpu_needed(paths, full_flag=full_flag, ci=ci)
    if reason:
        return Scope(_FULL, full=True, reason=reason, paths=grouped, gpu=gpu, gpu_reason=gpu_reason)
    halves = [
        half for half, category in (("rust", "rust"), ("py", "python")) if category in grouped
    ]
    if "py" not in halves:
        halves.append("docs")
    # test_rust.py and this script are GPU inputs that classify as Python.
    if "rust" not in halves and any(is_gpu_input(path) for path in paths or []):
        halves.insert(0, "rust")
    return Scope(tuple(halves), full=False, paths=grouped, gpu=gpu, gpu_reason=gpu_reason)


def docs_only(paths: list[str] | None) -> bool:
    """Whether *paths* need only the docs half; ``None`` (unreadable) and no paths are not."""
    scope = scope_for(paths, full_flag=False, ci=False)
    return not scope.full and scope.halves == ("docs",)


#: What an unreadable manifest looks like: a missing file, a missing table or key, or bad TOML.
#: Named once because ruff format writes Python 3.14's unparenthesized ``except A, B:`` at py315,
#: and gate.py must parse before python_pin.guard can hand it on (tests/test_python_pin.py).
_UNAVAILABLE = (OSError, KeyError, TypeError, ValueError)


def _major_minor(version: object) -> tuple[int, int] | None:
    """The major and minor numbers *version* names, or None when it names none."""
    match = re.search(r"(\d+)\.(\d+)", str(version))
    return (int(match.group(1)), int(match.group(2))) if match else None


def _msrv_differs_texts(cargo_text: str, mise_text: str) -> bool:
    """Whether the manifest *texts* name different MSRV major.minor versions.

    True when either cannot be parsed or names no version, so a runner that cannot say runs the
    ``msrv`` job instead of skipping it.
    """
    try:
        cargo = tomllib.loads(cargo_text)
        mise = tomllib.loads(mise_text)
        floor = cargo["workspace"]["package"]["rust-version"]
        pin = mise["tools"]["rust"]
    except _UNAVAILABLE:
        return True
    pinned = pin.get("version") if isinstance(pin, dict) else pin
    floor_version, pinned_version = _major_minor(floor), _major_minor(pinned)
    if floor_version is None or pinned_version is None:
        return True
    return floor_version != pinned_version


def msrv_differs(root: Path = Path()) -> bool:
    """Whether Cargo.toml's ``rust-version`` differs from mise.toml's rust pin, by minor.

    True when either manifest cannot be read or names no version.
    """
    try:
        return _msrv_differs_texts(
            (root / "Cargo.toml").read_text(encoding="utf-8"),
            (root / "mise.toml").read_text(encoding="utf-8"),
        )
    except OSError:
        return True


def msrv_differs_from_files(cargo_path: Path, mise_path: Path) -> bool:
    """Whether the manifests *cargo_path* and *mise_path* name different MSRV minors.

    The texts are data read by the base revision's classifier (``scope --cargo-toml``), never
    code run from them; unreadable files differ, so ``msrv`` runs.
    """
    try:
        return _msrv_differs_texts(
            cargo_path.read_text(encoding="utf-8"), mise_path.read_text(encoding="utf-8")
        )
    except OSError:
        return True


def ci_requested(env: Mapping[str, str]) -> bool:
    """Whether ``CI`` asks for the full gate: set, and neither ``false`` nor ``0``."""
    return env.get("CI", "").strip().lower() not in {"", "false", "0"}


def _not_run(halves: Sequence[str]) -> list[str]:
    """The scoped tasks of the halves a run skipped; ``docs`` is covered whenever ``py`` ran."""
    return [
        SCOPED_TASKS[half]
        for half in ("rust", "py", "docs")
        if half not in halves and not (half == "docs" and "py" in halves)
    ]


def _scope_lines(scope: Scope) -> list[str]:
    """What the run decided and from which paths, printed before the steps and logged."""
    if scope.full:
        lines = [f"[gate] scope: full ({scope.reason})"]
    else:
        halves, skipped = ", ".join(scope.halves), ", ".join(_not_run(scope.halves))
        not_run = f"; not run: {skipped}" if skipped else ""
        lines = [f"[gate] scope: {halves}{not_run}"]
    for category, paths in scope.paths.items():
        more = f" (+{len(paths) - 3} more)" if len(paths) > 3 else ""
        lines.append(f"[gate]   {category}: {', '.join(paths[:3])}{more}")
    if "rust" in scope.halves:
        gpu = (
            f"run ({scope.gpu_reason})"
            if scope.gpu
            else f"not run ({scope.gpu_reason}; --full runs it)"
        )
        lines.append(f"[gate] stunt-render gpu binary: {gpu}")
    return lines


def _plan(half: str) -> list[str]:
    """Return the ordered steps for one half of the gate."""
    return [*STEPS["rust"], *STEPS["py"]] if half == "all" else STEPS[half]


def _reruns(failed: Sequence[str], half: str) -> list[str]:
    """Return the scoped tasks that re-run only the failed lanes' half of the gate.

    A task is named for each half with a failing step, except the half this run already is
    (``check-rust`` never suggests itself). A step in neither half names nothing.
    """
    return [
        f"mise run {scoped}"
        for scope, scoped in SCOPED_TASKS.items()
        if scope != half and any(task in STEPS[scope] for task in failed)
    ]


def _verdict(
    failed: Sequence[str],
    plan: Sequence[str],
    half: str,
    total: float,
    *,
    gpu_skipped: bool = False,
) -> str:
    """Return the gate's closing line: PASS, or FAIL naming the failing steps and what to run.

    *gpu_skipped* makes a PASS say the ``gpu`` binary did not run.
    """
    passed = len(plan) - len(failed)
    if not failed:
        line = f"[gate] PASS {passed}/{len(plan)} steps in {total:.0f}s; log: {LOG_PATH}"
        return f"{line}; stunt-render gpu binary not run" if gpu_skipped else line
    line = f"[gate] FAIL ({', '.join(failed)}) {passed}/{len(plan)} steps in {total:.0f}s"
    line += f"; log: {LOG_PATH}"
    if any(task in FIXABLE_STEPS for task in failed):
        line += f"; fix: mise run {FIX_TASK}"
    reruns = _reruns(failed, half)
    return f"{line}; re-run: {', '.join(reruns)}" if reruns else line


def skipped_note(output: str) -> str:
    """Return the gate's line about tests that skipped for want of an adapter, or ``""`` for none."""
    skipped = output.count(SKIP_MARKER)
    if not skipped:
        return ""
    return (
        f"[gate] NOTE {skipped} adapter-test skip(s): no usable adapter here, so those tests did not "
        f"run and CI's lavapipe may fail what passes; to run them see {SKIP_HOWTO}"
    )


def _report(task: str, code: int, elapsed: float) -> None:
    print(f"[gate] {task:<18} {'ok' if code == 0 else 'FAIL':<4} ({elapsed:>4.0f}s)", flush=True)


def _lane_plan(plan: Sequence[str]) -> list[tuple[str, list[str]]]:
    """Group the plan into lanes, keeping each lane's steps in plan order."""
    lanes: dict[str, list[str]] = {}
    for task in plan:
        try:
            lane = STEP_LANES[task]
        except KeyError:
            raise SystemExit(f"step {task!r} has no lane in STEP_LANES") from None
        lanes.setdefault(lane, []).append(task)
    return list(lanes.items())


def _mise() -> str:
    """Resolve the mise executable, which is how every step is dispatched."""
    executable = shutil.which("mise")
    if executable is None:
        raise SystemExit("mise is not on PATH; run the gate through 'mise run check'")
    return executable


def _check_uv() -> str | None:
    """The shared uv check for this process's PATH, which every step inherits."""
    problem: str | None = _modules().uv.check_uv(Path("mise.toml"))
    return problem


# Run in a child: make, write, list and delete in the temp directory, then name it. Where the OS
# one is refused, tempfile falls back to the current directory, so the name must be checked too.
_TEMP_PROBE = """\
import os, tempfile
made = tempfile.mkdtemp()
probe = os.path.join(made, "probe")
with open(probe, "w") as file:
    file.write("x")
os.listdir(made)
os.remove(probe)
os.rmdir(made)
print(tempfile.gettempdir())
"""
# What a probe or `git check-ignore` that cannot run raises; named for the reason _UNAVAILABLE is.
_NOT_RUN = (OSError, subprocess.TimeoutExpired)


def _probe_temp(root: Path) -> Path | None:
    """The temp directory a step's Python would use from *root*, or None when it cannot use one.

    Asks a child run by the checkout's ``.venv`` Python when there is one: a sandbox, or a
    Low-integrity checkout, can refuse it what the gate's own Python is allowed.
    """
    venv = root / ".venv"
    candidates = (venv / "Scripts" / "python.exe", venv / "bin" / "python")
    python = next((str(path) for path in candidates if path.is_file()), sys.executable)
    try:
        proc = subprocess.run(  # noqa: S603 - fixed probe source, our own interpreter
            [python, "-X", "utf8", "-c", _TEMP_PROBE],
            cwd=root,
            capture_output=True,
            encoding="utf-8",
            errors="replace",
            timeout=60,
            check=False,
        )
    except _NOT_RUN:
        return None
    named = proc.stdout.strip()
    return Path(named).resolve() if proc.returncode == 0 and named else None


def _is_ignored(root: Path, path: Path) -> bool:
    """Whether git ignores *path* in *root*; False when git cannot say."""
    git = shutil.which("git")
    if git is None:
        return False
    env = {k: v for k, v in os.environ.items() if k not in _git_local_env_vars()}
    try:
        proc = subprocess.run(  # noqa: S603 - fixed git arguments, git resolved from PATH
            [git, "check-ignore", "-q", "--", str(path)],
            cwd=root,
            env=env,
            capture_output=True,
            timeout=60,
            check=False,
        )
    except _NOT_RUN:
        return False
    return proc.returncode == 0


def temp_env(root: Path) -> dict[str, str]:
    """The temp variables steps need in the checkout *root*; empty when theirs is usable.

    Usable is outside the checkout or gitignored in it; else ``target/tmp`` is made and named.
    Raises OSError when it cannot be made.
    """
    root = root.resolve()
    found = _probe_temp(root)
    if found is not None and (not found.is_relative_to(root) or _is_ignored(root, found)):
        return {}
    fallback = root / "target" / "tmp"
    fallback.mkdir(parents=True, exist_ok=True)
    return dict.fromkeys(("TMPDIR", "TEMP", "TMP"), str(fallback))


# The steps running now, so an interrupted gate can kill them: on POSIX each leads its own
# session, which Ctrl-C at the terminal never reaches. _CANCEL stops lanes starting more.
_ACTIVE: set[subprocess.Popen[str]] = set()
_ACTIVE_LOCK = threading.Lock()
_CANCEL = threading.Event()


def cancel_steps() -> None:
    """Start no further step, and kill every running one with its children."""
    _CANCEL.set()
    with _ACTIVE_LOCK:
        running = list(_ACTIVE)
    for proc in running:
        # A step that exited between the snapshot and the kill raises; it is gone either way.
        with contextlib.suppress(OSError):
            _modules().process_tree.kill_tree(proc)


def run_bounded(
    argv: Sequence[str], env: Mapping[str, str] | None, timeout: float
) -> tuple[int, str]:
    """Run *argv*, returning its exit code and combined output.

    Past *timeout* seconds it kills the process tree and returns ``TIMEOUT_EXIT``, with a closing
    line saying so: a grandchild holding the output pipes cannot keep the read waiting.
    ``cancel_steps`` kills it the same way, and it returns the code the kill left.
    """
    modules = _modules()
    proc = modules.process_tree.spawn(argv, env=env)
    with _ACTIVE_LOCK:
        _ACTIVE.add(proc)
        # cancel_steps sets _CANCEL before it reads _ACTIVE under this lock, so a step that
        # registers after that read sees the flag here and is killed at once.
        cancelled = _CANCEL.is_set()
    if cancelled:
        modules.process_tree.kill_tree(proc)
    try:
        code, output = modules.process_tree.wait(proc, timeout, reap=30.0)
        if code == modules.timeout_exit:
            note = f"[gate] timed out after {timeout:.0f}s; killed the step and its children"
            return code, f"{output}\n{note}\n"
        return code, output
    finally:
        with _ACTIVE_LOCK:
            _ACTIVE.discard(proc)


@functools.cache
def _git_local_env_vars() -> frozenset[str]:
    """The variables that point git at a repository, as ``git rev-parse --local-env-vars`` lists.

    Empty when git is missing or fails.
    """
    git = shutil.which("git")
    if git is None:
        return frozenset()
    proc = subprocess.run(  # noqa: S603 - fixed git arguments, git resolved from PATH
        [git, "rev-parse", "--local-env-vars"], capture_output=True, text=True, check=False
    )
    return frozenset(proc.stdout.split()) if proc.returncode == 0 else frozenset()


def step_env(
    task: str,
    inherited: Mapping[str, str],
    extra: Mapping[str, Mapping[str, str]] | None = None,
) -> dict[str, str]:
    """The environment `task` runs with: `inherited`, the gate's own for it, then `extra`'s.

    A step's `PYTEST_ADDOPTS` follows the gate's with the caller's, so CI can add flags such as
    `--durations` without dropping the gate's xdist ones.
    """
    env = {**inherited, "MISE_QUIET": "1", **STEP_ENV.get(task, {})}
    addopts = inherited.get("PYTEST_ADDOPTS", "").strip()
    if addopts and "PYTEST_ADDOPTS" in STEP_ENV.get(task, {}):
        env["PYTEST_ADDOPTS"] = f"{STEP_ENV[task]['PYTEST_ADDOPTS']} {addopts}"
    env.update((extra or {}).get(task, {}))
    return env


def _step(
    mise: str,
    task: str,
    timeout: float,
    extra: Mapping[str, Mapping[str, str]] | None = None,
) -> tuple[int, str, float]:
    """Run one mise task, returning its exit code, combined output and duration."""
    # A gate run under `git rebase --exec` or a hook inherits GIT_DIR and its kin; a step's git
    # (a test's `git config`, say) would act on the caller's repository instead of its own.
    inherited = {k: v for k, v in os.environ.items() if k not in _git_local_env_vars()}
    # MISE_QUIET silences the child mise's own tool-resolution chatter, which would
    # otherwise repeat once per step in the log.
    env = step_env(task, inherited, extra)
    started = time.monotonic()
    code, output = run_bounded([mise, "run", task], env, timeout)
    return code, output, time.monotonic() - started


def _run_lane(
    mise: str,
    tasks: Sequence[str],
    log: TextIO,
    lock: threading.Lock,
    results: dict[str, tuple[int, str, float]],
    timeout: float,
    extra: Mapping[str, Mapping[str, str]] | None = None,
) -> None:
    """Run one lane's steps in order, reporting each as it finishes, until cancelled."""
    for task in tasks:
        if _CANCEL.is_set():
            return
        try:
            code, output, elapsed = _step(mise, task, timeout, extra)
        except Exception as exc:  # noqa: BLE001 - the failure is reported in the verdict
            # A step that cannot even start must still name the failure in the verdict.
            code, output, elapsed = 1, f"gate could not run the step: {exc!r}", 0.0
        with lock:
            results[task] = (code, output, elapsed)
            log.write(f"\n===== mise run {task} (exit {code}, {elapsed:.1f}s) =====\n")
            log.write(output)
            log.flush()
            _report(task, code, elapsed)


def main(argv: Sequence[str] | None = None) -> int:
    arguments = list(sys.argv[1:] if argv is None else argv)
    prepared = _prepare(arguments)
    if prepared is not None:
        return prepared
    # `_is_scope_argv` matches flags by exact name, so a prefix must not parse here as the flag.
    parser = argparse.ArgumentParser(
        description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter,
        allow_abbrev=False,
    )
    parser.add_argument(
        "half",
        choices=("all", "rust", "py", "docs", "scope"),
        help="which half of the gate, or scope to print docs_only and msrv_differs",
    )
    parser.add_argument("--tail", type=int, default=40, help="lines shown of a failing step")
    parser.add_argument("--full", action="store_true", help="run every half whatever changed")
    parser.add_argument(
        "--base",
        help="the ref changes are counted from (default: origin/main if it resolves, else main)",
    )
    parser.add_argument(
        "--step-timeout",
        type=float,
        default=STEP_TIMEOUT_S,
        help=f"seconds before a step is killed (default: {STEP_TIMEOUT_S:.0f})",
    )
    parser.add_argument(
        "--changed-paths-file",
        type=Path,
        help="NUL-separated changed paths to classify as data (scope only, #2656)",
    )
    parser.add_argument(
        "--cargo-toml",
        type=Path,
        help="the Cargo.toml whose rust-version scope compares, read as data (scope only)",
    )
    parser.add_argument(
        "--mise-toml",
        type=Path,
        help="the mise.toml whose rust pin scope compares, read as data (scope only)",
    )
    args = parser.parse_args(argv)

    half = str(args.half)
    if half == "scope":
        changed: list[str] | None = None
        if args.changed_paths_file is not None:
            try:
                raw = args.changed_paths_file.read_bytes()
                changed = [p for p in raw.decode("utf-8").split("\0") if p]
            except (OSError, UnicodeDecodeError) as err:
                print(f"[gate] changed paths unknown: {err}", file=sys.stderr)
        else:
            base = str(args.base) if args.base else _changed().default_base(Path.cwd())
            try:
                changed = _changed().changed_paths(Path.cwd(), base)
            except _changed().ChangedPathsError as err:
                print(f"[gate] changed paths unknown: {err}", file=sys.stderr)
        if args.cargo_toml is not None or args.mise_toml is not None:
            cargo = args.cargo_toml if args.cargo_toml is not None else Path("Cargo.toml")
            mise = args.mise_toml if args.mise_toml is not None else Path("mise.toml")
            differs = msrv_differs_from_files(cargo, mise)
        else:
            differs = msrv_differs()
        print(f"docs_only={'true' if docs_only(changed) else 'false'}")
        print(f"msrv_differs={'true' if differs else 'false'}")
        return 0
    scope_lines: list[str] = []
    gpu_skipped = False
    if half == "all":
        full_flag, ci = bool(args.full), ci_requested(os.environ)
        paths: list[str] | None = None
        error = ""
        base = str(args.base) if args.base else _changed().default_base(Path.cwd())
        if not (full_flag or ci):
            try:
                paths = _changed().changed_paths(Path.cwd(), base)
            except _changed().ChangedPathsError as err:
                error = str(err)
        scope = scope_for(paths, full_flag=full_flag, ci=ci, error=error, base=base)
        plan = [step for scoped in scope.halves for step in STEPS[scoped]]
        scope_lines = _scope_lines(scope)
        gpu_skipped = "test-rust" in plan and not scope.gpu
    else:
        plan = _plan(half)
    for line in scope_lines:
        print(line, flush=True)
    lanes = _lane_plan(plan)
    mise = _mise()
    try:
        temp = temp_env(Path.cwd())
    except OSError as err:
        print(f"[gate] FAIL before any step: no usable temp directory: {err}", flush=True)
        return 1
    if temp:
        os.environ.update(temp)
        print(f"[gate] temp: the inherited one is unusable; steps use {temp['TEMP']}", flush=True)
    if any(step in plan for half in ("py", "docs") for step in STEPS[half]):
        problem = _check_uv()
        if problem is not None:
            print(f"[gate] FAIL before any step: {problem}", flush=True)
            return 1
    LOG_PATH.parent.mkdir(parents=True, exist_ok=True)
    _CANCEL.clear()
    results: dict[str, tuple[int, str, float]] = {}
    lock = threading.Lock()
    started = time.monotonic()

    with LOG_PATH.open("w", encoding="utf-8", errors="replace") as log:
        log.write(f"# gate {args.half} started {time.strftime('%Y-%m-%dT%H:%M:%S')}\n")
        for line in scope_lines:
            log.write(f"# {line.removeprefix('[gate] ')}\n")
        for lane, tasks in lanes:
            log.write(f"# lane {lane:<12} {' -> '.join(tasks)}\n")
        log.flush()

        # One worker per lane, but never more lanes than CPUs: a small runner would otherwise
        # over-subscribe several concurrent cargo builds and slow every one of them down.
        workers = max(1, min(len(lanes), os.cpu_count() or 1))
        with ThreadPoolExecutor(max_workers=workers, thread_name_prefix="gate") as pool:
            futures = [
                pool.submit(
                    _run_lane,
                    mise,
                    tasks,
                    log,
                    lock,
                    results,
                    args.step_timeout,
                    _NO_GPU_ENV if gpu_skipped else None,
                )
                for _, tasks in lanes
            ]
            try:
                # Waiting in short slices keeps Ctrl-C deliverable on every platform.
                while not all(future.done() for future in futures):
                    wait(futures, timeout=0.5)
            except KeyboardInterrupt:
                cancel_steps()
                print("\n[gate] interrupted: killed the running steps", flush=True)
                log.write("\n# interrupted\n")
                return 130
            for future in futures:
                future.result()

        for task in plan:
            results.setdefault(task, (1, "gate never ran this step", 0.0))
        total = time.monotonic() - started
        failed = [task for task in plan if results[task][0] != 0]
        for task in failed:
            note = f" (fix: mise run {FIX_TASK})" if task in FIXABLE_STEPS else ""
            print(f"\n---- {task} output tail{note} ----", flush=True)
            print("\n".join(results[task][1].rstrip().splitlines()[-args.tail :]), flush=True)

        note = skipped_note(results["test-rust"][1]) if "test-rust" in plan else ""
        if note:
            print(note, flush=True)
            log.write(f"\n# {note.removeprefix('[gate] ')}\n")
        verdict = _verdict(failed, plan, half, total, gpu_skipped=gpu_skipped)
        print(verdict, flush=True)
        log.write(f"\n# {verdict.removeprefix('[gate] ')}\n")

    return 0 if not failed else 1


if __name__ == "__main__":
    sys.exit(main())
