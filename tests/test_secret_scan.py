"""The secret scan's skipped paths are the ignored ones, and no tracked file (#2614).

`gitleaks dir` does not read `.gitignore`, so `.gitleaks.toml` repeats it. These tests read both
as text and need no gitleaks, which the gate does not require.
"""

from __future__ import annotations

import re
import subprocess
import tomllib
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent


def _skipped() -> list[re.Pattern[str]]:
    """The paths the scan skips outright; an `AND` allowlist skips only named findings."""
    with (REPO_ROOT / ".gitleaks.toml").open("rb") as handle:
        config = tomllib.load(handle)
    assert config["extend"]["useDefault"] is True, "the default rules are what scans"
    return [
        re.compile(path)
        for allowlist in config["allowlists"]
        if allowlist.get("condition") != "AND"
        for path in allowlist["paths"]
    ]


def test_the_scan_skips_no_tracked_file() -> None:
    listed = subprocess.run(
        ["git", "ls-files", "-z"],  # noqa: S607 - git from PATH
        cwd=REPO_ROOT,
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=True,
    ).stdout
    patterns = _skipped()
    assert [
        path for path in listed.split("\0") if path and any(p.search(path) for p in patterns)
    ] == []


def test_the_scan_skips_every_ignored_directory() -> None:
    lines = (REPO_ROOT / ".gitignore").read_text(encoding="utf-8").splitlines()
    directories = [
        line.strip("/").replace("*", "x")
        for line in lines
        if line.endswith(("/", "/**")) and not line.startswith("!")
    ]
    assert {"target", ".venv", "build", ".cache"} <= set(directories)
    patterns = _skipped()
    assert [d for d in directories if not any(p.search(f"{d}/x/y") for p in patterns)] == []
