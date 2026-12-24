"""``label_audit`` checks open-issue label invariants; the cases are synthetic, nothing calls gh."""

from __future__ import annotations

import sys
from pathlib import Path
from typing import Any

lazy import pytest

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import label_audit as la  # noqa: E402
import labels  # noqa: E402
from gh_api import GhError  # noqa: E402


def _issue(number: int, *names: str, body: str = "", total: int = 0) -> dict[str, Any]:
    return {
        "number": number,
        "title": f"Issue {number}",
        "labels": [{"name": name} for name in names],
        "body": body,
        "sub_issues_summary": {"total": total, "completed": 0},
    }


def _messages(findings: list[la.Finding]) -> list[str]:
    return [finding.message for finding in findings]


def test_a_clean_leaf_has_no_findings() -> None:
    issue = _issue(
        1,
        labels.READY_FOR_AGENT,
        labels.PRIORITY_P2,
        labels.AREA_CORE,
        labels.MODEL_TIER_MEDIUM,
    )
    assert la.audit_issues([issue]) == []


def test_off_catalog_and_missing_or_multiple_status_labels() -> None:
    missing = _issue(1, "type:enhancement", labels.AREA_CORE)
    multiple = _issue(2, labels.NEEDS_PLAN, labels.READY_FOR_AGENT, labels.AREA_CORE)
    findings = la.audit_issues([missing, multiple])
    assert _messages(findings) == [
        "off-catalog label type:enhancement",
        "open leaf issue has no status label",
        "open leaf issue carries 2 status labels",
    ]


def test_parents_may_have_zero_or_one_status_label() -> None:
    native_parent = _issue(
        10, labels.PRIORITY_P2, labels.AREA_CORE, labels.MODEL_TIER_MEDIUM, total=1
    )
    body_parent = _issue(
        20, labels.READY_FOR_AGENT, labels.AREA_CORE, labels.MODEL_TIER_MEDIUM, total=1
    )
    child = _issue(
        21, labels.READY_FOR_AGENT, labels.AREA_CORE, labels.MODEL_TIER_MEDIUM, body="Part of #20"
    )
    part_of_parent = _issue(30, labels.AREA_CORE, labels.MODEL_TIER_MEDIUM)
    part_of_child = _issue(
        31, labels.READY_FOR_AGENT, labels.AREA_CORE, labels.MODEL_TIER_MEDIUM, body="Part of #30\n"
    )
    findings = la.audit_issues([native_parent, body_parent, child, part_of_parent, part_of_child])
    assert findings == []


def test_a_parent_with_two_status_labels_is_flagged() -> None:
    parent = _issue(10, labels.NEEDS_PLAN, labels.NEEDS_INFO, labels.AREA_CORE, total=1)
    assert _messages(la.audit_issues([parent])) == ["parent carries 2 status labels"]


def test_tracking_parent_takes_only_tracking_and_priority_labels() -> None:
    clean = _issue(1, labels.TYPE_TRACKING, labels.PRIORITY_P1)
    bad = _issue(
        2,
        labels.TYPE_TRACKING,
        labels.NEEDS_PLAN,
        labels.AREA_CORE,
        labels.MODEL_TIER_MEDIUM,
        "type:research",
        total=1,
    )
    assert la.audit_issues([clean]) == []
    assert _messages(la.audit_issues([bad])) == [
        "type:tracking parent carries area:core",
        "type:tracking parent carries model-tier:medium",
        "type:tracking parent carries status:needs-plan",
        "type:tracking parent carries type:research",
    ]


def test_priority_ranks_allow_deferred_beside_one_rank() -> None:
    clean = _issue(1, labels.NEEDS_PLAN, labels.PRIORITY_P3, labels.PRIORITY_DEFERRED)
    bad = _issue(2, labels.NEEDS_PLAN, labels.PRIORITY_P2, labels.PRIORITY_P3)
    assert la.audit_issues([clean]) == []
    assert _messages(la.audit_issues([bad])) == ["carries 2 priority ranks"]


def test_model_labels_are_reported_on_unplanned_states_and_second_tiers_are_errors() -> None:
    needs_plan = _issue(1, labels.NEEDS_PLAN, labels.AREA_CORE, labels.MODEL_TIER_MEDIUM)
    needs_info = _issue(2, labels.NEEDS_INFO, labels.AREA_CORE, labels.MODEL_TIER_MEDIUM)
    needs_triage = _issue(3, labels.NEEDS_TRIAGE, labels.AREA_CORE, labels.MODEL_CONTEXT_WIDE)
    two_tiers = _issue(
        4,
        labels.READY_FOR_AGENT,
        labels.AREA_CORE,
        labels.MODEL_TIER_MEDIUM,
        labels.MODEL_TIER_HEAVY,
    )
    ready = _issue(
        5,
        labels.READY_FOR_AGENT,
        labels.AREA_CORE,
        labels.MODEL_TIER_MEDIUM,
        labels.MODEL_CONTEXT_WIDE,
    )
    findings = la.audit_issues([needs_plan, needs_info, needs_triage, two_tiers, ready])
    assert [(f.number, f.severity, f.message) for f in findings] == [
        (1, "advisory", "carries model-tier:medium on status:needs-plan"),
        (2, "error", "carries model-tier:medium on status:needs-info"),
        (3, "error", "carries model-context:wide on status:needs-triage"),
        (4, "error", "carries 2 model-tier labels"),
    ]


def test_two_type_labels_are_flagged() -> None:
    issue = _issue(
        1, labels.READY_FOR_AGENT, labels.AREA_CORE, labels.TYPE_RESEARCH, labels.TYPE_PERF
    )
    assert _messages(la.audit_issues([issue])) == ["carries 2 type labels"]


def test_fetch_issues_reads_numbered_rest_pages_and_drops_pull_requests(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(la, "PER_PAGE", 2)
    calls: list[tuple[str, ...]] = []
    pages = [
        [{"number": 1}, {"number": 2, "pull_request": {"url": "x"}}],
        [{"number": 3}],
    ]

    def gh(*args: str) -> Any:
        calls.append(args)
        page = int(args[-1].rsplit("page=", 1)[1])
        return pages[page - 1]

    monkeypatch.setattr(la, "gh_json", gh)
    assert [issue["number"] for issue in la.fetch_issues("o/r")] == [1, 3]
    assert calls == [
        ("api", "repos/o/r/issues?state=open&per_page=2&page=1"),
        ("api", "repos/o/r/issues?state=open&per_page=2&page=2"),
    ]


def test_main_is_report_only_by_default_and_strict_returns_one(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setattr(la, "fetch_issues", lambda _repo: [_issue(7, labels.AREA_CORE)])
    assert la.main([]) == 0
    out = capsys.readouterr().out
    assert "#7 error: open leaf issue has no status label" in out
    assert "1 finding(s): 1 error(s), 0 advisory(ies)" in out

    assert la.main(["--strict"]) == 1
    assert "#7 error: open leaf issue has no status label" in capsys.readouterr().out


def test_main_prints_clean_and_exits_zero(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setattr(la, "fetch_issues", lambda _repo: [])
    assert la.main([]) == 0
    assert capsys.readouterr().out == "clean: no label findings\n"


def test_main_exits_two_on_gh_error(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    def fail(_repo: str) -> list[dict[str, Any]]:
        raise GhError("HTTP 403")

    monkeypatch.setattr(la, "fetch_issues", fail)
    assert la.main([]) == 2
    assert capsys.readouterr().err == "label-audit: HTTP 403\n"
