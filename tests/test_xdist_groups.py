"""The installed pytest and pytest-xdist honour ``xdist_group`` under ``--dist loadgroup``."""

from __future__ import annotations

import os
import subprocess
import sys
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from pathlib import Path

_TESTS = """
import os
import pytest

def _record():
    with open(os.environ["PIDS"], "a") as out:
        out.write(f"{os.getpid()}\\n")

@pytest.mark.xdist_group("g")
def test_a():
    _record()

@pytest.mark.xdist_group("g")
def test_b():
    _record()

@pytest.mark.xdist_group("g")
def test_c():
    _record()

def test_other():
    pass
"""


def test_a_group_runs_on_one_worker(tmp_path: Path) -> None:
    """A pytest release that stops xdist renaming node ids makes groups silently spread."""
    (tmp_path / "test_grouped.py").write_text(_TESTS, encoding="utf-8")
    (tmp_path / "pytest.ini").write_text("[pytest]\n", encoding="utf-8")
    run = subprocess.run(  # noqa: S603 - fixed pytest arguments
        [sys.executable, "-m", "pytest", "-n", "2", "--dist", "loadgroup", "-p", "no:cacheprovider",
         "-c", str(tmp_path / "pytest.ini"), "--rootdir", str(tmp_path), str(tmp_path)],
        capture_output=True, text=True, check=False, cwd=tmp_path, timeout=120, env={**os.environ, "PIDS": str(tmp_path / "pids")},
    )  # fmt: skip
    pids = set((tmp_path / "pids").read_text(encoding="utf-8").split())
    assert run.returncode == 0, run.stdout + run.stderr
    assert len(pids) == 1, f"the group spread over {len(pids)} workers: {run.stdout}"
