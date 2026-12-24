"""Fail a test that reads a committed docs file without the ``docs`` marker (ADR 0047).

A docs-only pull request runs only ``pytest -m docs``, so an unmarked reader of such a file
would first fail on ``main``.  A file counts when ``gate.classify`` calls its path ``docs``.
Reads by a subprocess, or served from a cache or a higher-scoped fixture that an earlier test
filled, are not seen.
"""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from gate import classify

if TYPE_CHECKING:
    from collections.abc import Generator

REPO = Path(__file__).resolve().parent.parent

_docs_files: dict[str, str] = {}
_read: set[str] = set()
_read_at_import: dict[Path, set[str]] = {}


def _committed_docs_files(repo: Path) -> dict[str, str]:
    """Each tracked docs-category file of *repo*: its normalised absolute path to its git path."""
    git = shutil.which("git")
    if git is None:
        return {}
    listed = subprocess.run(  # noqa: S603 - fixed git arguments, git resolved from PATH
        [git, "ls-files", "-z"], cwd=repo, capture_output=True, check=True
    ).stdout.decode("utf-8")
    return {
        os.path.normcase(repo / path): path
        for path in listed.split("\0")
        if path and classify(path) == "docs"
    }


def _note_open(event: str, args: tuple[object, ...]) -> None:
    if event != "open" or not isinstance(args[0], str | bytes | os.PathLike):
        return
    # abspath, not Path.resolve: this runs on every open, and resolve stats each component.
    opened = os.path.abspath(os.fsdecode(args[0]))  # noqa: PTH100
    found = _docs_files.get(os.path.normcase(opened))
    if found is not None:
        _read.add(found)


def pytest_configure() -> None:
    """Start watching opens, once per process."""
    if not _docs_files:
        _docs_files.update(_committed_docs_files(REPO))
        sys.addaudithook(_note_open)


@pytest.hookimpl(wrapper=True)
def pytest_make_collect_report(
    collector: pytest.Collector,
) -> Generator[None, pytest.CollectReport, pytest.CollectReport]:
    """Note what a test module reads as it is imported, which every test in it may use."""
    _read.clear()
    report: pytest.CollectReport = yield
    if isinstance(collector, pytest.Module) and _read:
        _read_at_import[collector.path] = set(_read)
    return report


def pytest_runtest_logstart() -> None:
    """Forget the reads of the test before."""
    _read.clear()


@pytest.hookimpl(wrapper=True)
def pytest_runtest_makereport(
    item: pytest.Item, call: pytest.CallInfo[None]
) -> Generator[None, pytest.TestReport, pytest.TestReport]:
    """Fail the teardown of an unmarked test that read a docs file."""
    report: pytest.TestReport = yield
    if call.when != "teardown" or item.get_closest_marker("docs") is not None:
        return report
    read = _read | _read_at_import.get(item.path, set())
    if read and report.passed:
        report.outcome = "failed"
        report.longrepr = (
            f"{item.nodeid} read {', '.join(sorted(read))} but has no `docs` marker, so a "
            "docs-only pull request would not run it: add `@pytest.mark.docs` (ADR 0047)."
        )
    return report
