"""The gate's lane map stays in step with its one step list (ADR 0016).

The gate is one plan of leaf tasks (ADR 0014) that runs as concurrent lanes (ADR 0016). These
checks hold the two together: a step added to `STEPS` without a lane must fail here, before the
gate refuses to start at run time, and a lane must never reorder or drop a step of its plan.
A test that reads the checkout's `crates/` takes the docs marker, so a Rust-only run of the gate
runs it (issue #1041).
"""

from __future__ import annotations

import ast
import os
import posixpath
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path
from typing import Any

import pytest

from stunt_reel import mise_tasks
from stunt_reel.changed_paths import ChangedPathsError, changed_paths, default_base

ROOT = Path(__file__).resolve().parent.parent
TESTS = ROOT / "tests"
SCRIPTS_DIR = ROOT / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import gate  # noqa: E402


@pytest.fixture(autouse=True)
def _no_temp_probe(monkeypatch: pytest.MonkeyPatch) -> None:
    """``main`` must not probe or rewrite this process's temp variables."""
    monkeypatch.setattr(gate, "temp_env", lambda _root: {})


def test_lane_map_covers_every_step_exactly_once() -> None:
    steps = [step for half in gate.STEPS.values() for step in half]
    assert len(steps) == len(set(steps)), "a step is listed twice in STEPS"
    assert sorted(gate.STEP_LANES) == sorted(steps), (
        "STEP_LANES must name every step, and only steps"
    )


def test_the_rust_and_python_halves_make_the_whole_plan() -> None:
    assert gate._plan("all") == [*gate.STEPS["rust"], *gate.STEPS["py"]]
    assert gate._plan("rust") == gate.STEPS["rust"]
    assert gate._plan("py") == gate.STEPS["py"]


def test_the_docs_half_shares_no_step_with_the_whole_plan() -> None:
    assert gate._plan("docs") == gate.STEPS["docs"]
    assert not set(gate._plan("docs")) & set(gate._plan("all"))


def test_lanes_keep_plan_order_and_drop_no_step() -> None:
    for half in ("all", "rust", "py", "docs"):
        plan = gate._plan(half)
        lanes = gate._lane_plan(plan)
        scheduled = [task for _, tasks in lanes for task in tasks]
        assert sorted(scheduled) == sorted(plan)
        for _, tasks in lanes:
            positions = [plan.index(task) for task in tasks]
            assert positions == sorted(positions), "a lane reordered its steps"


def test_the_gate_has_no_staged_half() -> None:
    """The commit hooks run through prek now (ADR 0026), not a plan of the gate's own."""
    with pytest.raises(SystemExit):
        gate.main(["staged"])


def _verdict(failed: list[str], half: str) -> str:
    return gate._verdict(failed, gate._plan(half), half, 43.0)


def test_a_passing_run_names_no_next_command() -> None:
    line = _verdict([], "all")
    assert line.startswith("[gate] PASS 12/12 steps")
    assert "re-run" not in line
    assert "fix:" not in line


def test_a_rust_failure_names_the_rust_rerun() -> None:
    line = _verdict(["test-rust"], "all")
    assert line.endswith("; re-run: mise run check-rust")
    assert "fix:" not in line


def test_a_python_failure_names_the_python_rerun() -> None:
    line = _verdict(["typecheck"], "all")
    assert line.endswith("; re-run: mise run check-py")


def test_a_mixed_failure_names_both_reruns() -> None:
    line = _verdict(["doc", "test-py"], "all")
    assert "re-run: mise run check-rust, mise run check-py" in line


def test_a_scoped_task_never_suggests_itself() -> None:
    assert "re-run" not in _verdict(["test-rust"], "rust")
    assert "re-run" not in _verdict(["test-py"], "py")


def test_a_step_in_neither_half_names_no_rerun() -> None:
    assert "re-run" not in _verdict(["not-a-step"], "all")


def test_scoped_tasks_are_the_mise_tasks_that_run_each_half() -> None:
    tasks = mise_tasks.load()
    for half, scoped in gate.SCOPED_TASKS.items():
        assert tasks[scoped]["run"] == f"python python/scripts/gate.py {half}"


def test_fixable_steps_are_gate_steps_and_get_the_fix_hint() -> None:
    assert set(gate.STEP_LANES) >= gate.FIXABLE_STEPS
    for step in gate.FIXABLE_STEPS:
        assert "fix: mise run fix" in _verdict([step], "all")
    for step in set(gate.STEP_LANES) - gate.FIXABLE_STEPS:
        assert "fix:" not in _verdict([step], "all")


def test_fix_task_applies_what_the_fixable_steps_check() -> None:
    tasks = mise_tasks.load()
    assert tasks[gate.FIX_TASK]["description"]
    commands = " | ".join(
        c if isinstance(c, str) else c.get("task", "") for c in tasks[gate.FIX_TASK]["run"]
    )
    assert "ruff check --fix" in commands
    assert "fmt-py" in commands
    assert "fmt-rust" in commands


def test_failure_tail_header_carries_fix_hint_only_for_fixable_failures(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str], tmp_path: Path
) -> None:
    """The output-tail header is printed by main alone, so exercise it there."""
    failed = {*gate.FIXABLE_STEPS, "test-rust"}

    def fake_step(_mise: str, task: str, _timeout: float, _extra: object) -> tuple[int, str, float]:
        return (1 if task in failed else 0, f"{task} output\n", 0.0)

    monkeypatch.setattr(gate, "_mise", lambda: "mise")
    monkeypatch.setattr(gate, "_check_uv", lambda: None)
    monkeypatch.setattr(gate, "_step", fake_step)
    monkeypatch.setattr(gate, "LOG_PATH", tmp_path / "gate.log")

    assert gate.main(["all", "--full", "--tail", "1"]) == 1
    output = capsys.readouterr().out
    for task in gate._plan("all"):
        if task not in failed:
            assert f"---- {task} output tail" not in output
            continue
        note = f" (fix: mise run {gate.FIX_TASK})" if task in gate.FIXABLE_STEPS else ""
        assert f"---- {task} output tail{note} ----" in output


def test_cargo_steps_share_a_lane_exactly_when_they_share_a_target_dir() -> None:
    """Cargo locks a target directory for a whole build: one lane per directory (ADR 0016)."""
    tasks = mise_tasks.load()
    # `cargo fmt` and `cargo deny` build nothing, so they hold no target directory.
    target_dirs = {
        step: tasks[step].get("env", {}).get("CARGO_TARGET_DIR", "{{config_root}}/target")
        for step in gate.STEP_LANES
        if str(tasks[step].get("run", "")).startswith(
            ("cargo ", "python python/scripts/test_rust.py", "['cargo ")
        )
        and "fmt" not in str(tasks[step]["run"])
        and "cargo deny " not in str(tasks[step]["run"])
    }
    assert {"lint-rust", "test-rust", "doc", "check-rust-matrix", "check-wasm"} <= set(target_dirs)
    for step, target in target_dirs.items():
        for other, other_target in target_dirs.items():
            same_lane = gate.STEP_LANES[step] == gate.STEP_LANES[other]
            assert same_lane == (target == other_target), (step, other)


@pytest.mark.parametrize(
    ("path", "category"),
    [
        ("tests/fixtures/synthetic_pfont.bin", "other"),
        ("tests/fixtures/README.md", "other"),
        ("crates/stunt-core/src/lib.rs", "rust"),
        ("crates/stunt-core/README.md", "rust"),
        ("research/parity/measurement/report-fields.md", "rust"),
        ("research/parity/measurement/method.md", "docs"),
        ("Cargo.lock", "rust"),
        ("deny.toml", "rust"),
        ("rustfmt.toml", "rust"),
        ("clippy.toml", "rust"),
        ("python/scripts/gate.py", "python"),
        ("uv.lock", "python"),
        ("python-deps.toml", "python"),
        ("pyproject.toml", "python"),
        ("tach.toml", "python"),
        ("prek.toml", "python"),
        ("research/parity/references.toml", "python"),
        ("research/parity/error-categories.toml", "python"),
        ("research/parity/expected/gpu.toml", "python"),
        ("research/parity/readouts/baseline.toml", "python"),
        ("research/parity/readouts/ctry.json", "python"),
        ("research/parity/error-examples/ctry-0004.png", "python"),
        ("research/formats/x.ksy", "docs"),
        ("work/2026-11/1_run/readme.txt", "docs"),
        ("work/2026-11/1_run/sweeps/a.toml", "docs"),
        ("work/2026-11/1_run/images/a.png", "docs"),
        ("work/2026-11/1_run/images/a.mp4", "docs"),
        ("work/2026-11/1_run/images/a.webm", "docs"),
        ("work/2026-11/1_run/images/a.mkv", "docs"),
        ("work/2026-11/1_run/images/a.avi", "docs"),
        ("tools/dosbox-x/plans/smoke.toml", "docs"),
        ("AGENTS.md", "docs"),
        ("ä/ä.md", "docs"),
        ("mise.toml", "other"),
        (".github/workflows/ci.yml", "other"),
        ("tools/x/Cargo.toml", "other"),
        ("work/2026-11/1_run/a.sh", "other"),
        ("work/2026-11/1_run/repro/src/main.rs", "other"),
        ("work/2026-11/1_run/repro/Cargo.lock", "other"),
        ("work/2026-11/1_run/repro/Cargo.toml", "other"),
    ],
)
def test_classify(path: str, category: str) -> None:
    assert gate.classify(path) == category


@pytest.mark.docs
def test_every_file_rust_reads_outside_crates_runs_the_rust_half() -> None:
    """A document a Rust test reads is a Rust input, or editing it alone would skip that test."""
    reads = {
        match
        for source in (ROOT / "crates").rglob("*.rs")
        for match in re.findall(
            r'(?:"\.\./\.\./|workspace_root\(\)\s*\.join\(\s*")([^"]+)"',
            source.read_text(encoding="utf-8"),
        )
        if not match.startswith("tests/fixtures/")
    }
    assert "research/parity/measurement/report-fields.md" in reads
    for path in reads:
        assert gate.classify(path) in {"rust", "other"}, path


#: The marker a test reading ``crates/`` must take, so a scoped gate runs it (issue #1041).
_DOCS_MARK = "pytest.mark.docs"

#: Modules whose ``crates`` path joins address a stand-in they write under ``tmp_path`` or a
#: scratch repository, never the checkout, so no Rust change can break them. The reason, keyed
#: by file name: an entry here is a promise, not a convenience.
_STAND_IN_CRATES = {
    "test_expected_scores.py": "a scratch repository's own crates/",
    "test_parity_agreement.py": "a scratch repository's own crates/",
    "test_target_seed.py": "tmp_path workspaces' own crates/",
}


def _is_crates(node: ast.expr) -> bool:
    """Whether *node* is the path component ``crates`` or a path under it."""
    return (
        isinstance(node, ast.Constant)
        and isinstance(node.value, str)
        and node.value.replace("\\", "/").split("/")[0] == "crates"
    )


def _joins_crates(node: ast.expr) -> bool:
    """Whether *node* joins a ``crates`` path onto a base.

    That is ``base / "crates"`` or ``Path(base, "crates")``, at any depth of a ``/`` chain.
    """
    if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Div):
        return _is_crates(node.left) or _is_crates(node.right) or _joins_crates(node.left)
    if isinstance(node, ast.Call):
        func = node.func
        name = func.attr if isinstance(func, ast.Attribute) else getattr(func, "id", "")
        if name in {"Path", "joinpath"}:
            return any(_is_crates(arg) for arg in node.args)
        if name in {"glob", "rglob", "iterdir"} and node.args:
            return _is_crates(node.args[0])
    return False


def unmarked_crates_reads(tree: ast.Module) -> list[tuple[str, int]]:
    """``(owner, line)`` for each ``crates`` path join no ``docs`` marker covers.

    *owner* is the enclosing test's name, or ``"<module>"`` for a join at module level, which
    only a module-level ``pytestmark`` marks. A decorator marks one test. A join through a
    variable, ``base / name``, is not seen; name the path literally so this check finds it.
    """
    module_marked = any(
        isinstance(node, ast.Assign)
        and any(
            isinstance(target, ast.Name) and target.id == "pytestmark" for target in node.targets
        )
        and _DOCS_MARK in ast.unparse(node.value)
        for node in tree.body
    )
    functions = [
        node for node in ast.walk(tree) if isinstance(node, ast.FunctionDef | ast.AsyncFunctionDef)
    ]
    found: set[tuple[str, int]] = set()
    for node in ast.walk(tree):
        if not isinstance(node, ast.expr) or not _joins_crates(node):
            continue
        owner = next(
            (f for f in functions if f.lineno <= node.lineno <= (f.end_lineno or f.lineno)),
            None,
        )
        marked = module_marked or (
            owner is not None
            and any(ast.unparse(decorator) == _DOCS_MARK for decorator in owner.decorator_list)
        )
        if not marked:
            found.add((owner.name if owner else "<module>", node.lineno))
    return sorted(found, key=lambda hit: hit[1])


def test_a_test_that_reads_crates_runs_when_crates_changes() -> None:
    """A test reading the checkout's ``crates/`` joins the docs half, or a Rust-only check skips it."""
    offenders = [
        f"{path.name}:{line} ({owner})"
        for path in sorted(TESTS.glob("test_*.py"))
        if path.name not in _STAND_IN_CRATES
        for owner, line in unmarked_crates_reads(ast.parse(path.read_text(encoding="utf-8")))
    ]
    assert not offenders, (
        "take @pytest.mark.docs on a test that reads crates/, or pytestmark = pytest.mark.docs on "
        f"its module, so a Rust-only check runs it: {', '.join(offenders)}"
    )


def test_the_crates_read_check_flags_each_form_and_allows_a_marked_test() -> None:
    source = """
SCHEMAS = Path(__file__).parents[1] / "crates" / "schema"
def test_module_level():
    (ROOT / "crates").rglob("*.rs")
def test_stand_in(tmp_path):
    tmp_path / "crates"
@pytest.mark.docs
def test_marked():
    ROOT / "crates"
def test_unmarked():
    Path(ROOT, "crates")
"""
    assert unmarked_crates_reads(ast.parse(source)) == [
        ("<module>", 2),
        ("test_module_level", 4),
        ("test_stand_in", 6),
        ("test_unmarked", 11),
    ]


def test_docs_only_runs_the_docs_half() -> None:
    assert gate.scope_for(["a.md"], full_flag=False, ci=False).halves == ("docs",)


def test_rust_change_runs_rust_and_docs() -> None:
    assert gate.scope_for(["crates/a.rs"], full_flag=False, ci=False).halves == ("rust", "docs")


def test_python_change_needs_no_docs_half() -> None:
    assert gate.scope_for(["a.py", "b.md"], full_flag=False, ci=False).halves == ("py",)


def test_every_manifest_route_reaches_the_dependency_admission_guard() -> None:
    """Each first-pass manifest route runs the docs-marked admission guard (#2616).

    A Rust change runs the rust and docs halves, and the docs half runs
    ``pytest -m docs``; a Python change runs the py half, which runs every
    test; ``site/package.json`` is unclassified, so it runs the full gate.
    """
    rust = ("rust", "docs")
    assert gate.scope_for(["Cargo.toml"], full_flag=False, ci=False).halves == rust
    assert (
        gate.scope_for(["crates/stunt-core/Cargo.toml"], full_flag=False, ci=False).halves == rust
    )
    assert gate.scope_for(["pyproject.toml"], full_flag=False, ci=False).halves == ("py",)
    site = gate.scope_for(["site/package.json"], full_flag=False, ci=False)
    assert site.full is True
    assert site.halves == ("rust", "py")


@pytest.mark.parametrize(
    ("paths", "full_flag", "ci", "error", "reason"),
    [
        (["a.md"], True, False, "", "--full"),
        (["a.md"], False, True, "", "CI is set"),
        (["a.md", "mise.toml"], False, False, "", "unclassified path: mise.toml"),
        ([], False, False, "", "no changes against main"),
        (None, False, False, "no main", "changed paths unknown: no main"),
    ],
)
def test_full_gate_triggers(
    paths: list[str] | None, full_flag: bool, ci: bool, error: str, reason: str
) -> None:
    scope = gate.scope_for(paths, full_flag=full_flag, ci=ci, error=error)
    assert (scope.full, scope.halves, scope.reason) == (True, ("rust", "py"), reason)


@pytest.mark.parametrize(
    ("env", "expected"),
    [
        ({}, False),
        ({"CI": "true"}, True),
        ({"CI": "1"}, True),
        ({"CI": "false"}, False),
        ({"CI": "FALSE"}, False),
        ({"CI": "0"}, False),
        ({"CI": ""}, False),
    ],
)
def test_ci_requested(env: dict[str, str], expected: bool) -> None:
    assert gate.ci_requested(env) is expected


def test_a_docs_failure_names_the_docs_rerun() -> None:
    assert "re-run: mise run check-docs" in _verdict(["test-py-docs"], "all")


def test_no_changes_names_the_base() -> None:
    assert (
        gate.scope_for([], full_flag=False, ci=False, base="HEAD").reason
        == "no changes against HEAD"
    )


@pytest.mark.parametrize(
    ("paths", "expected"),
    [
        (["a.md", "b.ksy"], True),
        (["a.md", "work/2026-11/1_run/images/a.png"], True),
        (["work/2026-11/1_run/images/a.mp4"], True),
        (["a.md", "tools/dosbox-x/plans/smoke.toml"], True),
        (["a.md", "crates/a.rs"], False),
        (["a.md", "a.py"], False),
        (["a.md", "mise.toml"], False),
        (["a.md", "prek.toml"], False),
        (["a.md", "research/parity/references.toml"], False),
        (["a.md", ".github/workflows/ci.yml"], False),
        (["a.md", "tests/fixtures/x.json"], False),
        ([], False),
        (None, False),
    ],
)
def test_docs_only(paths: list[str] | None, expected: bool) -> None:
    assert gate.docs_only(paths) is expected


@pytest.mark.parametrize(
    "policy_path",
    [
        ".github/workflows/ci.yml",
        ".github/workflows/open-model-budget.yml",
        "python/scripts/gate.py",
        "python/scripts/open_model_budget.py",
        "python/stunt_reel/changed_paths.py",
        "data/open/rules/budget.toml",
        "data/open/rules/baseline.json",
    ],
)
def test_a_policy_path_never_is_docs_only(policy_path: str) -> None:
    """#2656: a change to the scope or budget policy itself is never docs-only."""
    assert gate.docs_only(["a.md", policy_path]) is False


def _msrv_root(tmp_path: Path, floor: str, pin: str) -> Path:
    """A checkout whose Cargo.toml floor and mise.toml rust pin are *floor* and *pin*."""
    (tmp_path / "Cargo.toml").write_text(
        f'[workspace.package]\nrust-version = "{floor}"\n', encoding="utf-8"
    )
    (tmp_path / "mise.toml").write_text(f'[tools]\nrust = "{pin}"\n', encoding="utf-8")
    return tmp_path


@pytest.mark.parametrize(
    ("floor", "pin", "expected"),
    [
        ("1.100", "1.100.0", False),
        ("1.100.0", "1.100", False),
        ("1.100", "1.101.0", True),
        ("2.0", "1.100.0", True),
    ],
)
def test_msrv_differs_compares_the_manifest_floor_and_the_pin(
    tmp_path: Path, floor: str, pin: str, expected: bool
) -> None:
    assert gate.msrv_differs(_msrv_root(tmp_path, floor, pin)) is expected


def test_msrv_differs_reads_the_mise_rust_version_table(tmp_path: Path) -> None:
    """mise.toml names rust as a table, as it does in this repository."""
    (tmp_path / "Cargo.toml").write_text(
        '[workspace.package]\nrust-version = "1.100"\n', encoding="utf-8"
    )
    (tmp_path / "mise.toml").write_text(
        '[tools]\nrust = { version = "1.100.0" }\n', encoding="utf-8"
    )

    assert gate.msrv_differs(tmp_path) is False


def test_msrv_differs_when_a_manifest_cannot_be_read(tmp_path: Path) -> None:
    """Unknown is not equal: the msrv job runs rather than claim a match it cannot check."""
    (tmp_path / "Cargo.toml").write_text('rust-version = "1.100"\n', encoding="utf-8")

    assert gate.msrv_differs(tmp_path) is True


def test_the_repositorys_manifest_floor_matches_the_pin() -> None:
    assert gate.msrv_differs(ROOT) is False


def test_a_step_runs_without_the_callers_git_repository_variables(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Under `git rebase --exec "mise run check"` a step's git must not act on the caller's repo."""
    seen: list[dict[str, str]] = []

    def run(_argv: object, env: dict[str, str], _timeout: float) -> tuple[int, str]:
        seen.append(env)
        return 0, ""

    monkeypatch.setattr(gate, "run_bounded", run)
    monkeypatch.setattr(gate, "_git_local_env_vars", lambda: frozenset({"GIT_DIR", "GIT_CONFIG"}))
    monkeypatch.setenv("GIT_DIR", "/caller/.git")
    monkeypatch.setenv("GIT_CONFIG", "/caller/config")
    monkeypatch.setenv("GIT_ASKPASS", "askpass")
    gate._step("mise", "test-py", 1.0)
    assert "GIT_DIR" not in seen[0]
    assert "GIT_CONFIG" not in seen[0]
    assert seen[0]["GIT_ASKPASS"] == "askpass"


def test_the_git_repository_variables_are_the_ones_git_lists() -> None:
    if shutil.which("git") is None:
        pytest.skip("git is not on PATH")
    assert {
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_COMMON_DIR",
        "GIT_CONFIG",
    } <= gate._git_local_env_vars()


def test_the_gate_keeps_an_xdist_group_on_one_worker() -> None:
    """``loadgroup`` shares a marked group; a scoped run stays serial in its own process."""
    assert gate.STEP_ENV["test-py"]["PYTEST_ADDOPTS"].split() == [
        "-n",
        "auto",
        "--dist",
        "loadgroup",
    ]


def test_the_gate_counts_the_skips_a_passing_rust_test_prints() -> None:
    """A skip line written past cargo's capture is counted; none gives no note."""
    assert "test-rust" not in gate.STEP_ENV
    output = (
        "test gpu::a ... [test] Skipping GPU test: no compatible GPU adapter\nok\n"
        "[test] Skipping software-only test: no software fallback adapter with clip distances\n"
        "test result: ok. 3 passed\n"
    )
    note = gate.skipped_note(output)
    assert note.startswith("[gate] NOTE 2 adapter-test skip(s)")
    assert "docs/howto/render-on-lavapipe.md" in note
    assert gate.skipped_note("test result: ok. 3 passed\n") == ""


def test_docs_step_requires_the_kaitai_compiler() -> None:
    assert gate.STEP_ENV["test-py-docs"]["STUNT_REQUIRE_KSC"] == "1"
    assert (
        gate.STEP_ENV["test-py-docs"]["PYTEST_ADDOPTS"]
        == gate.STEP_ENV["test-py"]["PYTEST_ADDOPTS"]
    )


@pytest.mark.parametrize(
    "module",
    [
        "test_doc_invariants.py",
        "test_formats_catalog.py",
        "test_schema_contract.py",
        "test_set_schema.py",
        "test_dbx_plan.py",
        "test_debug_x_script.py",
        "test_work_frozen.py",
    ],
)
def test_docs_marker_is_on_the_documentation_modules(module: str) -> None:
    assert "pytest.mark.docs" in (ROOT / "tests" / module).read_text(encoding="utf-8")


_GIT_ENV = {
    "GIT_AUTHOR_NAME": "t",
    "GIT_AUTHOR_EMAIL": "t@example.invalid",
    "GIT_COMMITTER_NAME": "t",
    "GIT_COMMITTER_EMAIL": "t@example.invalid",
}


def _git(repo: Path, *args: str) -> None:
    git = shutil.which("git")
    assert git is not None, "git is not on PATH"
    done = subprocess.run(  # noqa: S603
        [git, *args], cwd=repo, env={**os.environ, **_GIT_ENV}, capture_output=True, check=False
    )
    # Quote git's own reason: one exit 128 under concurrent gates lost it (issue #571).
    assert done.returncode == 0, f"git {' '.join(args)}: exit {done.returncode}, {done.stderr!r}"


def _write(repo: Path, name: str) -> None:
    path = repo / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(name, encoding="utf-8")


def _feature_repo(tmp_path: Path, trunk: str = "main") -> Path:
    """A repository with one commit on *trunk* and a ``feat`` branch checked out."""
    repo = tmp_path / "repo"
    repo.mkdir(parents=True)
    _git(repo, "init", "-q", "-b", trunk)
    _write(repo, "base.md")
    _git(repo, "add", "base.md")
    _git(repo, "commit", "-qm", "base")
    _git(repo, "switch", "-q", "-c", "feat")
    return repo


def test_changed_paths_lists_committed_staged_unstaged_and_untracked(tmp_path: Path) -> None:
    repo = _feature_repo(tmp_path)
    for name in ("committed.md", "staged.py", "untracked.ksy"):
        _write(repo, name)
    _git(repo, "add", "committed.md")
    _git(repo, "commit", "-qm", "work")
    _git(repo, "add", "staged.py")
    (repo / "base.md").write_text("edited", encoding="utf-8")

    assert sorted(changed_paths(repo)) == [
        "base.md",
        "committed.md",
        "staged.py",
        "untracked.ksy",
    ]


def test_changed_paths_lists_only_an_untracked_file(tmp_path: Path) -> None:
    repo = _feature_repo(tmp_path)
    _write(repo, "new.md")

    assert changed_paths(repo) == ["new.md"]


def test_changed_paths_lists_both_sides_of_a_rename(tmp_path: Path) -> None:
    repo = _feature_repo(tmp_path)
    _git(repo, "mv", "base.md", "base.py")
    _git(repo, "commit", "-qm", "rename")

    assert sorted(changed_paths(repo)) == ["base.md", "base.py"]


def test_changed_paths_keeps_a_non_ascii_name(tmp_path: Path) -> None:
    repo = _feature_repo(tmp_path)
    _write(repo, "notes/ä.md")
    _git(repo, "add", ".")
    _git(repo, "commit", "-qm", "umlaut")

    assert changed_paths(repo) == ["notes/ä.md"]


def test_changed_paths_without_main_raises(tmp_path: Path) -> None:
    repo = _feature_repo(tmp_path, trunk="trunk")

    with pytest.raises(ChangedPathsError):
        changed_paths(repo)


def _stale_main_clone(tmp_path: Path) -> Path:
    """A clone whose local ``main`` is one commit behind ``origin/main``, on ``feat`` cut from it."""
    upstream = _feature_repo(tmp_path / "upstream")
    _git(upstream, "switch", "-q", "main")
    clone = tmp_path / "clone"
    _git(tmp_path, "clone", "-q", str(upstream), str(clone))
    _write(upstream, "landed.md")
    _git(upstream, "add", "landed.md")
    _git(upstream, "commit", "-qm", "landed upstream")
    _git(clone, "fetch", "-q", "origin")
    _git(clone, "switch", "-q", "-c", "feat", "origin/main")
    _write(clone, "ours.md")
    _git(clone, "add", "ours.md")
    _git(clone, "commit", "-qm", "ours")
    return clone


def test_changed_paths_counts_from_origin_main_past_a_stale_local_main(tmp_path: Path) -> None:
    clone = _stale_main_clone(tmp_path)

    assert default_base(clone) == "origin/main"
    assert changed_paths(clone) == ["ours.md"]


def test_an_explicit_base_overrides_origin_main(tmp_path: Path) -> None:
    clone = _stale_main_clone(tmp_path)

    assert changed_paths(clone, "main") == ["landed.md", "ours.md"]


def test_without_origin_main_the_base_falls_back_to_main(tmp_path: Path) -> None:
    repo = _feature_repo(tmp_path)
    _write(repo, "ours.md")

    assert default_base(repo) == "main"
    assert changed_paths(repo) == ["ours.md"]


def _run_main(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    paths: list[str] | Exception,
    *args: str,
    expected_base: str = "origin/main",
) -> tuple[list[str], str]:
    """Run ``gate.main`` with every step passing; return the steps it ran and what it printed."""
    ran: list[str] = []

    def step(_mise: str, task: str, _timeout: float, _extra: object) -> tuple[int, str, float]:
        ran.append(task)
        return 0, "", 0.0

    def changed(_repo: Path, base: str | None = None) -> list[str]:
        assert base == expected_base
        if isinstance(paths, Exception):
            raise paths
        return paths

    monkeypatch.delenv("CI", raising=False)
    monkeypatch.setattr(gate, "LOG_PATH", tmp_path / "check.log")
    monkeypatch.setattr(gate, "_mise", lambda: "mise")
    monkeypatch.setattr(gate, "_check_uv", lambda: None)
    monkeypatch.setattr(gate, "_step", step)
    monkeypatch.setattr(gate._changed(), "changed_paths", changed)
    monkeypatch.setattr(gate._changed(), "default_base", lambda _repo: "origin/main")
    assert gate.main(["all", *args]) == 0
    return ran, (tmp_path / "check.log").read_text(encoding="utf-8")


def test_a_documentation_change_runs_only_the_docs_half(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    ran, log = _run_main(monkeypatch, tmp_path, ["a.md", "b.md", "c.md", "d.ksy"])

    out = capsys.readouterr().out
    assert ran == ["test-py-docs"]
    assert "[gate] scope: docs; not run: check-rust, check-py" in out
    assert "[gate]   docs: a.md, b.md, c.md (+1 more)" in out
    assert "# scope: docs; not run: check-rust, check-py" in log
    assert out.rstrip().splitlines()[-1].startswith("[gate] PASS")


def test_unknown_changed_paths_run_the_full_gate(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    ran, _ = _run_main(monkeypatch, tmp_path, gate._changed().ChangedPathsError("no main"))

    out = capsys.readouterr().out
    assert sorted(ran) == sorted(gate._plan("all"))
    assert "[gate] scope: full (changed paths unknown: no main)" in out
    assert out.rstrip().splitlines()[-1].startswith("[gate] PASS")


def test_an_explicit_base_reaches_changed_paths_and_the_reason(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    _run_main(monkeypatch, tmp_path, [], "--base", "main", expected_base="main")

    assert "[gate] scope: full (no changes against main)" in capsys.readouterr().out


def test_no_changes_names_the_default_base(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    _run_main(monkeypatch, tmp_path, [])

    assert "[gate] scope: full (no changes against origin/main)" in capsys.readouterr().out


def test_full_flag_runs_the_full_gate(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    ran, _ = _run_main(monkeypatch, tmp_path, ["a.md"], "--full")

    assert set(ran) == set(gate._plan("all"))
    assert "[gate] scope: full (--full)" in capsys.readouterr().out


def _run_scope(
    monkeypatch: pytest.MonkeyPatch,
    paths: list[str] | Exception,
    *args: str,
    expected_base: str = "origin/main",
    msrv_differs: bool = False,
) -> int:
    """Run ``gate.main(["scope", ...])`` with every step failing the test; return its exit code."""

    def step(_mise: str, task: str, _timeout: float, _extra: object) -> tuple[int, str, float]:
        raise AssertionError(f"scope ran {task}")

    def changed(_repo: Path, base: str | None = None) -> list[str]:
        assert base == expected_base
        if isinstance(paths, Exception):
            raise paths
        return paths

    monkeypatch.setattr(gate, "_step", step)
    monkeypatch.setattr(gate._changed(), "changed_paths", changed)
    monkeypatch.setattr(gate._changed(), "default_base", lambda _repo: "origin/main")
    monkeypatch.setattr(gate, "msrv_differs", lambda: msrv_differs)
    return gate.main(["scope", *args])


def test_scope_prints_docs_only_for_a_documentation_change(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    assert _run_scope(monkeypatch, ["a.md", "b.ksy"]) == 0

    assert capsys.readouterr().out == "docs_only=true\nmsrv_differs=false\n"


def test_scope_reports_a_differing_msrv(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    assert _run_scope(monkeypatch, ["a.md"], msrv_differs=True) == 0

    assert capsys.readouterr().out == "docs_only=true\nmsrv_differs=true\n"


def test_scope_is_false_when_git_cannot_say(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    assert _run_scope(monkeypatch, gate._changed().ChangedPathsError("no main")) == 0

    captured = capsys.readouterr()
    assert captured.out == "docs_only=false\nmsrv_differs=false\n"
    assert "no main" in captured.err


def test_scope_ignores_ci_being_set(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setenv("CI", "true")

    assert _run_scope(monkeypatch, ["a.md"]) == 0

    assert capsys.readouterr().out == "docs_only=true\nmsrv_differs=false\n"


def test_scope_passes_an_explicit_base(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    assert _run_scope(monkeypatch, ["a.md"], "--base", "main", expected_base="main") == 0

    assert capsys.readouterr().out == "docs_only=true\nmsrv_differs=false\n"


def _scope_data_files(
    tmp_path: Path, paths: list[str], floor: str = "1.100", pin: str = "1.100.0"
) -> list[str]:
    """The data-mode scope flags (#2656) over *paths* and manifests naming *floor* / *pin*."""
    changed = tmp_path / "changed.z"
    changed.write_bytes(b"\0".join(p.encode() for p in paths) + (b"\0" if paths else b""))
    head = tmp_path / "head"
    head.mkdir(exist_ok=True)
    root = _msrv_root(head, floor, pin)
    return [
        "--changed-paths-file",
        str(changed),
        "--cargo-toml",
        str(root / "Cargo.toml"),
        "--mise-toml",
        str(root / "mise.toml"),
    ]


def test_scope_as_data_classifies_the_given_paths_without_git(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str], tmp_path: Path
) -> None:
    """#2656: with data inputs the base classifier never asks git; unreadable data is not docs."""

    def forbidden(_repo: Path, _base: str | None = None) -> list[str]:
        raise AssertionError("data-mode scope read git")

    monkeypatch.setattr(gate._changed(), "changed_paths", forbidden)
    monkeypatch.setattr(
        gate, "msrv_differs", lambda: (_ for _ in ()).throw(AssertionError("read manifests"))
    )
    assert gate.main(["scope", *_scope_data_files(tmp_path, ["a.md"])]) == 0
    assert capsys.readouterr().out == "docs_only=true\nmsrv_differs=false\n"
    assert gate.main(["scope", *_scope_data_files(tmp_path, ["a.md", "a.py"])]) == 0
    assert capsys.readouterr().out == "docs_only=false\nmsrv_differs=false\n"
    assert gate.main(["scope", *_scope_data_files(tmp_path, ["a.md"], pin="1.101.0")]) == 0
    assert capsys.readouterr().out == "docs_only=true\nmsrv_differs=true\n"
    absent = tmp_path / "absent.z"
    assert (
        gate.main(
            [
                "scope",
                "--changed-paths-file",
                str(absent),
                "--cargo-toml",
                str(tmp_path / "absent-cargo.toml"),
                "--mise-toml",
                str(tmp_path / "absent-mise.toml"),
            ]
        )
        == 0
    )
    captured = capsys.readouterr()
    assert captured.out == "docs_only=false\nmsrv_differs=true\n"
    assert "changed paths unknown" in captured.err


def test_scope_data_flags_are_recognised_before_the_half() -> None:
    """#2656: the data flags take values, so scope detection skips past them to the half."""
    argv = ["--changed-paths-file", "changed.z", "--cargo-toml", "Cargo.toml", "scope"]
    assert gate._is_scope_argv(argv) is True
    assert set(gate._SCOPE_VALUE_FLAGS) >= {
        "--changed-paths-file",
        "--cargo-toml",
        "--mise-toml",
    }


def test_scope_counts_both_sides_of_a_rename(tmp_path: Path) -> None:
    repo = _feature_repo(tmp_path)
    _git(repo, "switch", "-q", "main")
    _write(repo, "a.py")
    _git(repo, "add", "a.py")
    _git(repo, "commit", "-qm", "python on main")
    _git(repo, "switch", "-q", "-c", "mv")
    _git(repo, "mv", "a.py", "a.md")
    _git(repo, "commit", "-qm", "rename")

    assert sorted(changed_paths(repo)) == ["a.md", "a.py"]
    assert gate.docs_only(changed_paths(repo)) is False


def test_changed_paths_ignores_git_variables_naming_another_checkout(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    repo = _feature_repo(tmp_path / "ours")
    _write(repo, "ours.rs")
    other = _feature_repo(tmp_path / "theirs")
    _write(other, "theirs.md")
    monkeypatch.setenv("GIT_DIR", str(other / ".git"))
    monkeypatch.setenv("GIT_WORK_TREE", str(other))

    assert changed_paths(repo) == ["ours.rs"]


def test_changed_paths_ignores_a_common_dir_naming_another_checkout(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    repo = _feature_repo(tmp_path / "ours")
    _write(repo, "ours.rs")
    other = _feature_repo(tmp_path / "theirs")
    _write(other, "theirs.md")
    monkeypatch.setenv("GIT_COMMON_DIR", str(other / ".git"))

    assert changed_paths(repo) == ["ours.rs"]


def test_a_callers_pytest_addopts_follows_the_gates() -> None:
    """CI's `--durations` reaches test-py without dropping the gate's xdist flags."""
    gate_opts = gate.STEP_ENV["test-py"]["PYTEST_ADDOPTS"]
    env = gate.step_env("test-py", {"PYTEST_ADDOPTS": "--durations=25"})
    assert env["PYTEST_ADDOPTS"] == f"{gate_opts} --durations=25"
    assert gate.step_env("test-py", {})["PYTEST_ADDOPTS"] == gate_opts
    assert gate.step_env("lint-py", {"PYTEST_ADDOPTS": "-x"})["PYTEST_ADDOPTS"] == "-x"


@pytest.mark.parametrize(
    "paths",
    [
        ["crates/stunt-gen/src/x.rs"],
        ["data/open/packs/a.toml"],
        ["crates/stunt-scene/src/x.rs", "docs/tasks.md"],
    ],
)
def test_the_gpu_binary_is_skipped_when_no_path_reaches_it(paths: list[str]) -> None:
    scope = gate.scope_for(paths, full_flag=False, ci=False)

    assert (scope.gpu, scope.gpu_reason) == (False, "no changed path reaches it")


@pytest.mark.parametrize("entry", gate.GPU_INPUTS)
def test_each_gpu_input_alone_runs_the_gpu_binary(entry: str) -> None:
    """The Rust half runs too, a Python-classified input's run included."""
    path = f"{entry}x.rs" if entry.endswith("/") else entry.replace("*", "stunt-gen")
    scope = gate.scope_for([path], full_flag=False, ci=False)

    assert (scope.gpu, scope.gpu_reason) == (True, f"GPU input: {path}")
    assert "rust" in scope.halves


@pytest.mark.parametrize("crate", ["stunt-gen", "stunt-scene"])
def test_the_manifest_of_a_crate_outside_the_gpu_binary_runs_it(crate: str) -> None:
    """Cargo unifies features across the workspace, so any manifest can change the build."""
    path = f"crates/{crate}/Cargo.toml"
    scope = gate.scope_for([path], full_flag=False, ci=False)

    assert (scope.gpu, scope.gpu_reason) == (True, f"GPU input: {path}")


@pytest.mark.parametrize(
    ("paths", "full_flag", "ci", "reason"),
    [
        (["site/x.ts"], False, False, "unclassified path: site/x.ts"),
        (["crates/stunt-gen/src/x.rs"], True, False, "--full"),
        (["crates/stunt-gen/src/x.rs"], False, True, "CI is set"),
        (None, False, False, "changed paths unknown"),
        ([], False, False, "no changes"),
    ],
)
def test_the_gpu_binary_runs_when_the_gate_cannot_rule_it_out(
    paths: list[str] | None, full_flag: bool, ci: bool, reason: str
) -> None:
    scope = gate.scope_for(paths, full_flag=full_flag, ci=ci)

    assert (scope.gpu, scope.gpu_reason) == (True, reason)


@pytest.mark.parametrize(
    ("half", "paths", "skipped", "line"),
    [
        (
            "all",
            ["crates/stunt-gen/src/x.rs"],
            True,
            "not run (no changed path reaches it; --full runs it)",
        ),
        (
            "all",
            ["data/open/packs/a.toml"],
            True,
            "not run (no changed path reaches it; --full runs it)",
        ),
        (
            "all",
            ["crates/stunt-core/src/lib.rs"],
            False,
            "run (GPU input: crates/stunt-core/src/lib.rs)",
        ),
        ("rust", ["crates/stunt-gen/src/x.rs"], False, None),
    ],
)
def test_a_skipped_gpu_binary_reaches_test_rust_alone_and_is_said(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
    half: str,
    paths: list[str],
    skipped: bool,
    line: str | None,
) -> None:
    envs: dict[str, dict[str, str]] = {}

    def run(argv: list[str], env: dict[str, str], _timeout: float) -> tuple[int, str]:
        envs[argv[-1]] = env
        return 0, ""

    monkeypatch.delenv("CI", raising=False)
    # An inherited part is overridden when the gate skips, and left alone when it does not.
    if skipped:
        monkeypatch.setenv("STUNT_GPU_PART", "1/2")
    else:
        monkeypatch.delenv("STUNT_GPU_PART", raising=False)
    monkeypatch.setattr(gate, "LOG_PATH", tmp_path / "check.log")
    monkeypatch.setattr(gate, "_mise", lambda: "mise")
    monkeypatch.setattr(gate, "_check_uv", lambda: None)
    monkeypatch.setattr(gate, "run_bounded", run)
    monkeypatch.setattr(gate._changed(), "changed_paths", lambda _repo, _base: paths)
    monkeypatch.setattr(gate._changed(), "default_base", lambda _repo: "origin/main")

    assert gate.main([half]) == 0

    out = capsys.readouterr().out
    assert envs.pop("test-rust").get("STUNT_GPU_PART") == ("0/1" if skipped else None)
    others = {env.get("STUNT_GPU_PART") for env in envs.values()}
    assert others == {"1/2" if skipped else None}
    verdict = out.rstrip().splitlines()[-1]
    assert verdict.endswith("; stunt-render gpu binary not run") is skipped
    if line is None:
        assert "gpu binary" not in out
    else:
        assert f"[gate] stunt-render gpu binary: {line}" in out.splitlines()


def test_a_failing_run_says_nothing_about_a_skipped_gpu_binary() -> None:
    plan = gate._plan("all")

    assert gate._verdict(["doc"], plan, "all", 1.0, gpu_skipped=True) == gate._verdict(
        ["doc"], plan, "all", 1.0
    )


_DEPENDENCY_TABLES = ("dependencies", "dev-dependencies", "build-dependencies")


def _toml(path: Path) -> dict[str, Any]:
    return tomllib.loads(path.read_text(encoding="utf-8"))


def _path_dependencies(crate: str) -> set[str]:
    """The folders *crate* depends on by path, its own or the workspace table's."""
    manifest = _toml(ROOT / crate / "Cargo.toml")
    shared = _toml(ROOT / "Cargo.toml")["workspace"].get("dependencies", {})
    found = set()
    for table in (manifest, *manifest.get("target", {}).values()):
        for kind in _DEPENDENCY_TABLES:
            for name, declared in table.get(kind, {}).items():
                spec, base = declared, crate
                if isinstance(declared, dict) and declared.get("workspace"):
                    spec, base = shared.get(name), ""
                if isinstance(spec, dict) and "path" in spec:
                    found.add(posixpath.normpath(posixpath.join(base, spec["path"])))
    return found


def _gpu_crates() -> set[str]:
    """stunt-render and every crate it reaches by path."""
    seen: set[str] = set()
    pending = ["crates/stunt-render"]
    while pending:
        crate = pending.pop()
        if crate not in seen:
            seen.add(crate)
            pending += _path_dependencies(crate)
    return seen


#: A Rust source's ways of naming a file: an include or ``#[path]``, relative to the source's
#: folder; ``workspace_root()`` with its literal joins; and a literal starting ``..``, relative
#: to the crate's folder.
_RUST_PATH = re.compile(
    r'(?:include(?:_str|_bytes|_wgsl)?!\(\s*|#\[path\s*=\s*)"(?P<sibling>[^"]+)"'
    r'|(?<!fn )workspace_root\(\)(?P<joins>(?:\s*\.join\(\s*"[^"]*"\s*\))*)'
    r'|"/?(?P<relative>\.\.(?:/[^"]*)?)"'
)


def _rust_paths(source: str, folder: str, crate: str) -> list[str]:
    """The root-relative paths *source*, a file of *crate* in *folder*, names."""
    paths = []
    for match in _RUST_PATH.finditer(source):
        if match["sibling"] is not None:
            path = posixpath.join(folder, match["sibling"])
        elif match["joins"] is not None:
            path = posixpath.join("", *re.findall(r'"([^"]*)"', match["joins"]))
        else:
            path = posixpath.join(crate, match["relative"])
        paths.append(posixpath.normpath(path))
    return paths


def test_the_rust_path_scan_resolves_each_form() -> None:
    source = """
include_bytes!(
    "../../x.bin"
);
#[path = "y.rs"]
wgpu::include_wgsl!("../s.wgsl")
crate::test_support::workspace_root()
    .join("tests")
    .join("fixtures");
Path::new("../../corpus/z");
concat!(env!("CARGO_MANIFEST_DIR"), "/../w");
pub(crate) fn workspace_root() -> PathBuf {}
let dir = workspace_root();
"""
    assert _rust_paths(source, "crates/a/src", "crates/a") == [
        "crates/x.bin",
        "crates/a/src/y.rs",
        "crates/a/s.wgsl",
        "tests/fixtures",
        "corpus/z",
        "crates/w",
        ".",
    ]


@pytest.mark.docs
def test_gpu_inputs_hold_every_crate_and_file_the_gpu_binary_is_built_from() -> None:
    """A new path dependency or read outside ``GPU_INPUTS`` fails here, not by skipping tests."""
    crates = _gpu_crates()
    assert "crates/stunt-core" in crates
    for crate in crates:
        assert f"{crate}/" in gate.GPU_INPUTS, crate
        # A build script could read anything, so one needs its inputs listed and this check changed.
        assert not (ROOT / crate / "build.rs").exists(), crate
        assert "build" not in _toml(ROOT / crate / "Cargo.toml")["package"], crate
    sources = [("crates/stunt-render", ROOT / "crates/stunt-render/tests/gpu")]
    sources += [(crate, ROOT / crate / "src") for crate in crates]
    reads = {
        (source.relative_to(ROOT).as_posix(), path)
        for crate, folder in sources
        for source in folder.rglob("*.rs")
        for path in _rust_paths(
            source.read_text(encoding="utf-8"), source.parent.relative_to(ROOT).as_posix(), crate
        )
    }
    found = {path for _, path in reads}
    assert {"tests/fixtures/synthetic_pfont.bin", "tests/fixtures"} <= found
    outside = sorted(
        (source, path)
        for source, path in reads
        if not (gate.is_gpu_input(path) or gate.is_gpu_input(f"{path}/"))
    )
    assert not outside
