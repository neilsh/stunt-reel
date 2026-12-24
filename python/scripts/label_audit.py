"""Audit open GitHub issues' labels against the triage invariants in ``triage-labels.md``.

Reads open issues over GitHub's REST API (so a cloud session's GraphQL-blocking proxy allows it)
and reports labels outside ``labels.CATALOG_BY_NAME``, bad status/type/priority/model label
shapes, and ``type:tracking`` parent violations. Report-only by default; ``--strict`` exits 1
when any finding is reported.

Usage: ``mise run labels -- audit [--strict] [--repo OWNER/NAME]``.
Exit status: ``0`` on success, ``1`` with ``--strict`` and findings, ``2`` when ``gh`` fails.
"""

from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any

import labels
from gh_api import GhError, gh_json

if TYPE_CHECKING:
    from collections.abc import Sequence

PER_PAGE = 100

_PART_OF_LINE = re.compile(r"^[ \t]*part of[ \t]+#(\d+)", re.IGNORECASE | re.MULTILINE)
_MODEL_PREFIXES = ("model-tier:", "model-context:")
_MODEL_STATES = (
    (labels.NEEDS_TRIAGE, "error"),
    (labels.NEEDS_INFO, "error"),
    (labels.NEEDS_PLAN, "advisory"),
)


@dataclass(frozen=True)
class Finding:
    """One label finding on one open issue."""

    number: int
    severity: str
    message: str

    def line(self) -> str:
        """Render the finding as one output line."""
        return f"#{self.number} {self.severity}: {self.message}"


def _label_names(issue: dict[str, Any]) -> list[str]:
    names = [
        str(raw.get("name", "")) if isinstance(raw, dict) else str(raw)
        for raw in issue.get("labels") or []
    ]
    return sorted(names)


def _open_parents(issues: Sequence[dict[str, Any]]) -> set[int]:
    """Numbers of open issues that are native sub-issue parents or named by an open child."""
    parents: set[int] = set()
    for issue in issues:
        number = int(issue["number"])
        sub = issue.get("sub_issues_summary") or {}
        if int(sub.get("total") or 0) > 0:
            parents.add(number)
        body = issue.get("body")
        if not isinstance(body, str):
            continue
        for raw in _PART_OF_LINE.findall(body):
            parent = int(raw)
            if parent != number:
                parents.add(parent)
    return parents


def audit_issue(issue: dict[str, Any], *, is_parent: bool) -> list[Finding]:
    """Return the label findings for one open *issue*."""
    number = int(issue["number"])
    names = _label_names(issue)
    present = set(names)
    findings: list[Finding] = []

    def add(severity: str, message: str) -> None:
        findings.append(Finding(number, severity, message))

    for name in names:
        if name not in labels.CATALOG_BY_NAME:
            add("error", f"off-catalog label {name}")

    statuses = [name for name in names if name.startswith("status:")]
    priorities = [name for name in names if name in labels.PRIORITIES]
    model_labels = [name for name in names if name.startswith(_MODEL_PREFIXES)]
    model_tiers = [name for name in names if name.startswith("model-tier:")]

    if len(priorities) > 1:
        add("error", f"carries {len(priorities)} priority ranks")
    if len(model_tiers) > 1:
        add("error", f"carries {len(model_tiers)} model-tier labels")

    if labels.TYPE_TRACKING in present:
        allowed = {labels.TYPE_TRACKING, labels.PRIORITY_DEFERRED, *labels.PRIORITIES}
        for name in names:
            if name in labels.CATALOG_BY_NAME and name not in allowed:
                add("error", f"type:tracking parent carries {name}")
        return sorted(findings, key=lambda finding: (finding.number, finding.message))

    if is_parent:
        if len(statuses) > 1:
            add("error", f"parent carries {len(statuses)} status labels")
    elif len(statuses) != 1:
        if statuses:
            add("error", f"open leaf issue carries {len(statuses)} status labels")
        else:
            add("error", "open leaf issue has no status label")

    types = [name for name in names if name.startswith("type:")]
    if len(types) > 1:
        add("error", f"carries {len(types)} type labels")

    for state, severity in _MODEL_STATES:
        if state in present and model_labels:
            add(severity, f"carries {', '.join(model_labels)} on {state}")

    return sorted(findings, key=lambda finding: (finding.number, finding.message))


def audit_issues(issues: Sequence[dict[str, Any]]) -> list[Finding]:
    """Return every label finding for open *issues*, sorted by issue number then message."""
    parents = _open_parents(issues)
    findings: list[Finding] = []
    for issue in issues:
        number = int(issue["number"])
        findings.extend(audit_issue(issue, is_parent=number in parents))
    return sorted(findings, key=lambda finding: (finding.number, finding.message))


def fetch_issues(repo: str) -> list[dict[str, Any]]:
    """Every open issue in *repo* via numbered REST pages, with pull requests dropped."""
    entries: list[dict[str, Any]] = []
    page = 1
    while True:
        batch: list[dict[str, Any]] = gh_json(
            "api", f"repos/{repo}/issues?state=open&per_page={PER_PAGE}&page={page}"
        )
        entries.extend(issue for issue in batch if "pull_request" not in issue)
        if len(batch) < PER_PAGE:
            return entries
        page += 1


def format_summary(findings: Sequence[Finding]) -> str:
    """One summary line naming error and advisory counts."""
    errors = sum(1 for finding in findings if finding.severity == "error")
    advisories = len(findings) - errors
    return f"{len(findings)} finding(s): {errors} error(s), {advisories} advisory(ies)"


def main(argv: Sequence[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--strict", action="store_true", help="exit 1 when any finding is reported")
    parser.add_argument(
        "--repo",
        default="{owner}/{repo}",
        help="owner/name repository (default: resolved from git remote by gh api)",
    )
    args = parser.parse_args(argv)
    try:
        issues = fetch_issues(args.repo)
    except GhError as err:
        print(f"label-audit: {err}", file=sys.stderr)
        return 2
    findings = audit_issues(issues)
    if not findings:
        print("clean: no label findings")
        return 0
    for finding in findings:
        print(finding.line())
    print(format_summary(findings))
    return 1 if args.strict else 0


if __name__ == "__main__":
    sys.exit(main())
