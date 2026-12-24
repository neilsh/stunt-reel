"""The shared `uv.lock` and advisory-policy reading of the Python dependency scripts (#2599).

Standard library only, so the plain-`python` scripts `py_deps_audit.py` and
`python_deps.py` can both import it: which locked packages are external, and
which `[advisories].ignore` rows of `python-deps.toml` are well formed.
"""

from __future__ import annotations

import re
import tomllib
from dataclasses import dataclass
from typing import Any
lazy from pathlib import Path

__all__ = ["ISSUE_URL_PREFIX", "Ignore", "external_packages", "ignores"]

#: Every stunt-reel issue URL starts here.
ISSUE_URL_PREFIX = "https://github.com/neilsh/stunt-reel/issues/"
_ISSUE_RE = re.compile(r"https://github\.com/neilsh/stunt-reel/issues/\d+")


@dataclass(frozen=True)
class Ignore:
    """One `[advisories].ignore` row: an advisory id, why it is tolerated, and its issue."""

    id: str
    reason: str
    issue: str


def external_packages(lock: Path) -> list[tuple[str, str]]:
    """The `(name, version)` of each locked package that is not editable or virtual."""
    data: dict[str, Any] = tomllib.loads(lock.read_text(encoding="utf-8"))
    packages: list[tuple[str, str]] = []
    for pkg in data.get("package", []):
        source = pkg.get("source") or {}
        if "editable" in source or "virtual" in source:
            continue
        packages.append((str(pkg["name"]), str(pkg["version"])))
    return packages


def ignores(policy: Path) -> list[Ignore]:
    """The validated `[advisories].ignore` rows of *policy*; a bad row raises `ValueError`."""
    data: dict[str, Any] = tomllib.loads(policy.read_text(encoding="utf-8"))
    rows: list[Ignore] = []
    for raw in (data.get("advisories") or {}).get("ignore") or []:
        if not isinstance(raw, dict):
            raise ValueError(f"bad [advisories].ignore row {raw!r}: not a table")  # noqa: TRY004
        ident = raw.get("id")
        reason = raw.get("reason")
        issue = raw.get("issue")
        if not (isinstance(ident, str) and ident.strip()):
            raise ValueError(f"bad [advisories].ignore row {raw!r}: empty id")
        if not (isinstance(reason, str) and reason.strip()):
            raise ValueError(f"bad [advisories].ignore row {ident!r}: empty reason")
        if not (isinstance(issue, str) and _ISSUE_RE.fullmatch(issue)):
            raise ValueError(f"bad [advisories].ignore row {ident!r}: bad issue {issue!r}")
        rows.append(Ignore(id=ident, reason=reason, issue=issue))
    return rows
