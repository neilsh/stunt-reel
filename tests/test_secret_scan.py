"""The secret scan's config skips ignored directories and no tracked file (#2614).

`gitleaks dir` does not read `.gitignore`, so `.gitleaks.toml` names the ignored directories and
some ignored files. These tests read both as text and need no gitleaks, which the gate does not
require.
"""

from __future__ import annotations

import re
import subprocess
import tomllib
from pathlib import Path
from typing import Any

import pytest

REPO_ROOT = Path(__file__).resolve().parent.parent


def _config() -> dict[str, Any]:
    with (REPO_ROOT / ".gitleaks.toml").open("rb") as handle:
        return tomllib.load(handle)


def _skipped() -> list[re.Pattern[str]]:
    """The paths the config skips outright; an `AND` allowlist skips only named findings."""
    config = _config()
    assert config["extend"]["useDefault"] is True, "the default rules are what scans"
    return [
        re.compile(path)
        for allowlist in config["allowlists"]
        if allowlist.get("condition") != "AND"
        for path in allowlist["paths"]
    ]


def _tracked() -> list[str]:
    listed = subprocess.run(
        ["git", "ls-files", "-z"],  # noqa: S607 - git from PATH
        cwd=REPO_ROOT,
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=True,
    ).stdout
    return [path for path in listed.split("\0") if path]


def test_the_scan_skips_no_tracked_file() -> None:
    patterns = _skipped()
    assert [path for path in _tracked() if any(p.search(path) for p in patterns)] == []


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


@pytest.mark.docs  # an allowlisted file is a work record (ADR 0047)
def test_an_allowlist_pairs_a_file_only_with_text_it_holds() -> None:
    """gitleaks crosses an allowlist's paths with its regexes, so each pairing must be a real line."""
    named = [a for a in _config()["allowlists"] if a.get("condition") == "AND"]
    assert named, "the false positives are allowlisted by file and text"
    tracked = _tracked()
    assert [
        (path, text)
        for allowlist in named
        for path in allowlist["paths"]
        for text in allowlist["regexes"]
        if not any(
            re.search(text, line)
            for name in tracked
            if re.search(path, name)
            for line in (REPO_ROOT / name).read_text(encoding="utf-8").splitlines()
        )
    ] == []
