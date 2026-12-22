"""The ``docs_reads`` plugin, run on a throwaway test file that reads a committed docs file."""

from __future__ import annotations

import os
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent

_PROBE = """
from pathlib import Path

import pytest

SPEC = Path({spec!r})


def test_unmarked():
    SPEC.read_text(encoding="utf-8")


@pytest.mark.docs
def test_marked():
    SPEC.read_text(encoding="utf-8")


def test_reads_nothing():
    pass
"""

_PROBE_AT_IMPORT = """
from pathlib import Path

TEXT = Path({spec!r}).read_text(encoding="utf-8")


def test_uses_what_the_module_read():
    pass
"""


def _run(tmp_path: Path, source: str) -> str:
    probe = tmp_path / "test_probe.py"
    probe.write_text(source.format(spec=str(REPO / "docs" / "SPEC.md")), encoding="utf-8")
    ini = tmp_path / "pytest.ini"
    ini.write_text("[pytest]\nmarkers = docs\n", encoding="utf-8")
    path = os.pathsep.join(str(REPO / part) for part in ("tests", "python", "python/scripts"))
    plugins = ["-p", "docs_reads", "-p", "no:cacheprovider", "-p", "no:tach"]
    config = ["-c", str(ini), "--rootdir", str(tmp_path), "-rE"]
    result = subprocess.run(  # noqa: S603 - this interpreter on a file written above
        [sys.executable, "-m", "pytest", *plugins, *config, str(probe)],
        cwd=tmp_path,
        env={**os.environ, "PYTHONPATH": path},
        capture_output=True,
        text=True,
        check=False,
    )
    return result.stdout + result.stderr


def test_only_the_unmarked_reader_fails(tmp_path: Path) -> None:
    output = _run(tmp_path, _PROBE)
    assert "3 passed, 1 error" in output, output
    assert "test_unmarked read docs/SPEC.md" in output


def test_a_read_at_import_counts_for_the_module(tmp_path: Path) -> None:
    output = _run(tmp_path, _PROBE_AT_IMPORT)
    assert "1 passed, 1 error" in output, output
    assert "test_uses_what_the_module_read read docs/SPEC.md" in output
