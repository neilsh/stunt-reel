"""The coverage tasks leave no stale output, the CI cache does not carry it (#860), and the
coverage job runs pytest with the gate's options (#889).

A run that fails before it reports must not leave the last run's files for ``cov-summary``
to print: ``cov-rust`` and ``cov-py`` delete their own outputs first, and the coverage job
deletes the ``target/coverage`` its cargo cache brings back (#2266).
"""

from __future__ import annotations

import re
import shlex
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
SCRIPTS_DIR = ROOT / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import gate  # noqa: E402

OUTPUTS = {
    "cov-rust": ["lcov.info"],
    "cov-py": ["coverage.xml", "coverage.json"],
}


def _first_command(task: str) -> list[str]:
    tasks = tomllib.loads((ROOT / "mise.toml").read_text(encoding="utf-8"))["tasks"]
    argv = shlex.split(tasks[task]["run"][0])
    assert argv[0] == "python"
    return [sys.executable, *argv[1:]]


@pytest.mark.parametrize("task", sorted(OUTPUTS))
def test_a_coverage_task_removes_its_last_outputs_first(task: str, tmp_path: Path) -> None:
    out = tmp_path / "target" / "coverage"
    out.mkdir(parents=True)
    for name in [*OUTPUTS[task], "other.txt"]:
        (out / name).write_text("stale", encoding="utf-8")
    subprocess.run(_first_command(task), cwd=tmp_path, check=True)  # noqa: S603
    assert sorted(p.name for p in out.iterdir()) == ["other.txt"]


@pytest.mark.parametrize("task", sorted(OUTPUTS))
def test_a_coverage_task_starts_without_a_coverage_directory(task: str, tmp_path: Path) -> None:
    subprocess.run(_first_command(task), cwd=tmp_path, check=True)  # noqa: S603


def _coverage_job() -> str:
    workflow = (ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
    return workflow.split("\n  coverage:\n", 1)[1].split("\n  coverage-report:\n", 1)[0]


def test_the_coverage_job_drops_the_measured_files_its_cache_restores() -> None:
    """Issue #2266: actions/cache cannot exclude ``target/coverage``, so a step deletes it."""
    job = _coverage_job()
    restore = job.index("name: Restore the Cargo cache")
    drop = job.index("rm -rf target/coverage")
    measure = job.index("run: mise run cov-rust-part")
    assert restore < drop < measure
    assert "!target/coverage" not in job, "actions/cache ignores it (implicitDescendants off)"


def test_each_coverage_part_uploads_only_its_own_tracefile() -> None:
    """Issue #2266: two artifacts holding one file name splice it in a merge-multiple download."""
    step = (
        _coverage_job().split("- name: Keep this part's coverage files", 1)[1].split("- name:")[0]
    )
    assert "path: target/coverage/lcov-part-${{ strategy.job-index }}.info" in step


def test_the_coverage_job_runs_pytest_with_the_gates_options() -> None:
    """Issue #889: the coverage job and ``STEP_ENV`` carry the same pytest options."""
    workflow = (ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
    job = workflow.split("\n  coverage:\n", 1)[1].split("\n  windows-smoke:\n", 1)[0]
    step = job.split("- name: Python test coverage", 1)[1].split("- name: Coverage summary", 1)[0]
    match = re.search(r'PYTEST_ADDOPTS: "([^"]+)"', step)
    assert match is not None, "the coverage job must set PYTEST_ADDOPTS"
    assert match.group(1) == gate.STEP_ENV["test-py"]["PYTEST_ADDOPTS"]


def test_cov_merge_names_every_part_of_the_coverage_matrix() -> None:
    """Issue #1967: a missing part fails the merge, so cov-merge names each part, not a glob."""
    workflow = (ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
    job = workflow.split("\n  coverage:\n", 1)[1].split("\n  coverage-report:\n", 1)[0]
    match = re.search(r"part: \[([^\]]+)\]", job)
    assert match is not None, "the coverage job must have a part matrix"
    parts = [p.strip().strip('"').split("/")[0] for p in match.group(1).split(",")]
    tasks = tomllib.loads((ROOT / "mise.toml").read_text(encoding="utf-8"))["tasks"]
    argv = shlex.split(tasks["cov-merge"]["run"])
    assert argv[3:] == [f"target/coverage/lcov-part-{k}.info" for k in parts]
