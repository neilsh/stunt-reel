"""The Python advisory audit rates each OSV advisory itself and fails on high or worse (#2599).

`uv audit` reports no severity, so `py_deps_audit` fetches each record from the
same OSV service and applies the severity rule of ADR 0073: a curated label
beats a CVSS v3 vector, an unrated or `MAL-` advisory fails closed, and an
ignore row in `python-deps.toml` needs a reason and an issue. All offline,
against a dict-backed fake fetch.
"""

from __future__ import annotations

import json
import re
import sys
import tomllib
from pathlib import Path
from typing import Any

import pytest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python" / "scripts"))

import py_deps_audit as audit  # noqa: E402

CVSS_98 = "CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H"
CVSS_75 = "CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:N/I:N/A:H"
CVSS_70 = "CVSS:3.1/AV:N/AC:H/PR:N/UI:N/S:U/C:H/I:L/A:L"
CVSS_69 = "CVSS:3.1/AV:N/AC:L/PR:H/UI:R/S:C/C:H/I:L/A:N"
CVSS_59 = "CVSS:3.1/AV:N/AC:H/PR:N/UI:N/S:U/C:H/I:N/A:N"


def _record(
    label: str | None = None,
    severities: list[tuple[str, str]] | None = None,
) -> dict[str, Any]:
    record: dict[str, Any] = {"severity": [{"type": t, "score": s} for t, s in severities or []]}
    if label is not None:
        record["database_specific"] = {"severity": label}
    return record


def _advisory(ident: str, aliases: list[str] | None = None) -> dict[str, Any]:
    return {
        "dependency": {"name": "pkg", "version": "1.0"},
        "id": ident,
        "display_id": ident,
        "aliases": aliases or [],
        "summary": "s",
        "description": "d",
        "link": "l",
        "fix_versions": [],
        "published": "p",
        "modified": "m",
    }


def _payload(
    vulnerabilities: list[dict[str, Any]] | None = None,
    statuses: list[dict[str, Any]] | None = None,
    audited: int = 43,
    version: str = "preview",
) -> str:
    return json.dumps(
        {
            "schema": {"version": version},
            "summary": {"audited_packages": audited},
            "vulnerabilities": vulnerabilities or [],
            "adverse_statuses": statuses or [],
        }
    )


def _boom(_ident: str) -> None:
    raise AssertionError("fetch must not be called")


def _no_records(_ident: str) -> None:
    return None


@pytest.mark.parametrize(
    ("vector", "expected"),
    [
        ("CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H", 9.8),
        ("CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:C/C:H/I:H/A:H", 10.0),
        ("CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:N/I:N/A:H", 7.5),
        ("CVSS:3.1/AV:L/AC:L/PR:L/UI:N/S:U/C:H/I:H/A:H", 7.8),
        ("CVSS:3.1/AV:N/AC:H/PR:N/UI:N/S:U/C:H/I:L/A:L", 7.0),
        ("CVSS:3.1/AV:N/AC:L/PR:H/UI:R/S:C/C:H/I:L/A:N", 6.9),
        ("CVSS:3.1/AV:N/AC:L/PR:N/UI:R/S:C/C:L/I:L/A:N", 6.1),
        ("CVSS:3.1/AV:N/AC:H/PR:N/UI:N/S:U/C:H/I:N/A:N", 5.9),
        ("CVSS:3.1/AV:L/AC:L/PR:L/UI:N/S:U/C:H/I:N/A:N", 5.5),
        ("CVSS:3.0/AV:N/AC:L/PR:N/UI:N/S:U/C:N/I:N/A:N", 0.0),
        ("CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H/E:U/RL:O/RC:R", 9.8),
        ("CVSS:4.0/AV:N/AC:L/AT:N/PR:N/UI:N/VC:H/VI:H/VA:H/SC:N/SI:N/SA:N", None),
        ("AV:N/AC:L/Au:N/C:P/I:P/A:P", None),
        ("CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H", None),
        ("CVSS:3.1/AV:N/AV:L/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H", None),
        ("CVSS:3.1/AV:X/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H", None),
    ],
)
def test_cvss3_base(vector: str, expected: float | None) -> None:
    assert audit.cvss3_base(vector) == expected


@pytest.mark.parametrize(
    ("score", "expected"),
    [
        (9.0, "CRITICAL"),
        (8.9, "HIGH"),
        (7.0, "HIGH"),
        (6.9, "MODERATE"),
        (4.0, "MODERATE"),
        (3.9, "LOW"),
        (0.1, "LOW"),
        (0.0, "NONE"),
    ],
)
def test_bucket(score: float, expected: str) -> None:
    assert audit.bucket(score) == expected


# (advisory, records, rating, outcome under judge)
_RATE_CASES: list[tuple[dict[str, Any], dict[str, Any], str, str]] = [
    (_advisory("GHSA-crit"), {"GHSA-crit": _record("CRITICAL")}, "CRITICAL", "FAIL"),
    (_advisory("GHSA-high"), {"GHSA-high": _record("HIGH")}, "HIGH", "FAIL"),
    (
        _advisory("GHSA-mod"),
        {"GHSA-mod": _record("MODERATE", [("CVSS_V3", CVSS_98)])},
        "MODERATE",
        "report",
    ),
    (_advisory("GHSA-low"), {"GHSA-low": _record("LOW")}, "LOW", "report"),
    (_advisory("GHSA-med"), {"GHSA-med": _record("medium")}, "MODERATE", "report"),
    (_advisory("GHSA-odd"), {"GHSA-odd": _record("URGENT")}, "UNRATED", "FAIL"),
    (
        _advisory("PYSEC-a", ["GHSA-high"]),
        {"PYSEC-a": _record(), "GHSA-high": _record("HIGH")},
        "HIGH",
        "FAIL",
    ),
    (
        _advisory("PYSEC-b", ["GHSA-low", "GHSA-crit"]),
        {"PYSEC-b": _record(), "GHSA-low": _record("LOW"), "GHSA-crit": _record("CRITICAL")},
        "CRITICAL",
        "FAIL",
    ),
    (
        _advisory("PYSEC-c"),
        {"PYSEC-c": _record(severities=[("CVSS_V3", CVSS_70)])},
        "HIGH",
        "FAIL",
    ),
    (
        _advisory("PYSEC-d"),
        {"PYSEC-d": _record(severities=[("CVSS_V3", CVSS_69)])},
        "MODERATE",
        "report",
    ),
    (
        _advisory("PYSEC-e", ["GHSA-high"]),
        {"PYSEC-e": _record(severities=[("CVSS_V3", CVSS_69)]), "GHSA-high": _record("HIGH")},
        "HIGH",
        "FAIL",
    ),
    (
        _advisory("PYSEC-f"),
        {"PYSEC-f": _record(severities=[("CVSS_V3", CVSS_59), ("CVSS_V3", CVSS_98)])},
        "CRITICAL",
        "FAIL",
    ),
    (
        _advisory("PYSEC-g", ["CVE-x"]),
        {"PYSEC-g": _record(), "CVE-x": _record(severities=[("CVSS_V3", CVSS_75)])},
        "HIGH",
        "FAIL",
    ),
    (
        _advisory("PYSEC-v4"),
        {"PYSEC-v4": _record(severities=[("CVSS_V4", "CVSS:4.0/AV:N")])},
        "UNRATED",
        "FAIL",
    ),
    (
        _advisory("PYSEC-v2"),
        {"PYSEC-v2": _record(severities=[("CVSS_V2", "AV:N/AC:L/Au:N/C:P/I:P/A:P")])},
        "UNRATED",
        "FAIL",
    ),
    (
        _advisory("PYSEC-none", ["CVE-404"]),
        {"PYSEC-none": _record(), "CVE-404": None},
        "UNRATED",
        "FAIL",
    ),
]


@pytest.mark.parametrize(
    ("adv", "records", "rating", "outcome"), _RATE_CASES, ids=[c[0]["id"] for c in _RATE_CASES]
)
def test_rate(adv: dict[str, Any], records: dict[str, Any], rating: str, outcome: str) -> None:
    fetch = records.get
    got, _source = audit.rate(adv, fetch)
    assert got == rating
    code, lines = audit.judge(1, _payload([adv]), 43, [], fetch)
    assert lines[0].startswith(outcome), lines
    assert (code == 1) == (outcome == "FAIL")


@pytest.mark.parametrize(
    "adv",
    [_advisory("MAL-2026-1"), _advisory("PYSEC-mal", ["MAL-2026-2"])],
    ids=["MAL-2026-1", "PYSEC-mal"],
)
def test_a_malicious_advisory_is_critical_without_a_fetch(adv: dict[str, Any]) -> None:
    assert audit.rate(adv, _boom) == ("CRITICAL", "MAL id")
    code, lines = audit.judge(1, _payload([adv]), 43, [], _boom)
    assert code == 1
    assert lines[0].startswith("FAIL")


def test_judge_clean() -> None:
    code, lines = audit.judge(0, _payload([]), 43, [], _no_records)
    assert code == 0
    assert lines[-1] == "[audit-py] 43 packages: 0 failing, 0 reported, 0 ignored"


def test_judge_moderate_and_low_do_not_fail() -> None:
    records = {"GHSA-mod": _record("MODERATE"), "GHSA-low": _record("LOW")}
    code, lines = audit.judge(
        1, _payload([_advisory("GHSA-mod"), _advisory("GHSA-low")]), 43, [], records.get
    )
    assert code == 0
    assert [line.split()[0] for line in lines[:2]] == ["report", "report"]


def test_judge_high_plus_low_fails() -> None:
    records = {"GHSA-high": _record("HIGH"), "GHSA-low": _record("LOW")}
    code, lines = audit.judge(
        1, _payload([_advisory("GHSA-high"), _advisory("GHSA-low")]), 43, [], records.get
    )
    assert code == 1
    assert [line.split()[0] for line in lines[:2]] == ["FAIL", "report"]


def test_judge_missing_own_record_exits_2() -> None:
    code, lines = audit.judge(1, _payload([_advisory("GHSA-gone")]), 43, [], _no_records)
    assert code == 2
    assert "GHSA-gone" in lines[0]


def test_judge_fetch_error_exits_2() -> None:
    def err(_ident: str) -> None:
        raise OSError("down")

    code, lines = audit.judge(1, _payload([_advisory("GHSA-err")]), 43, [], err)
    assert code == 2
    assert "GHSA-err" in lines[0]


def test_judge_ignore_by_alias_and_by_id() -> None:
    row = audit.Ignore(
        id="CVE-404",
        reason="accepted-risk",
        issue="https://github.com/neilsh/stunt-reel/issues/1",
    )
    records = {"PYSEC-none": _record(), "CVE-404": None}
    code, lines = audit.judge(
        1, _payload([_advisory("PYSEC-none", ["CVE-404"])]), 43, [row], records.get
    )
    assert code == 0
    assert lines[0].startswith("ignored")
    assert "reason: accepted-risk" in lines[0]
    assert row.issue in lines[0]

    row2 = audit.Ignore(
        id="GHSA-high", reason="r", issue="https://github.com/neilsh/stunt-reel/issues/1"
    )
    code, lines = audit.judge(
        1, _payload([_advisory("GHSA-high")]), 43, [row2], {"GHSA-high": _record("HIGH")}.get
    )
    assert code == 0
    assert lines[0].startswith("ignored")


def test_judge_ignore_by_display_id() -> None:
    adv = _advisory("PYSEC-x")
    adv["display_id"] = "GHSA-disp"
    row = audit.Ignore(
        id="GHSA-disp",
        reason="accepted-risk",
        issue="https://github.com/neilsh/stunt-reel/issues/1",
    )
    code, lines = audit.judge(1, _payload([adv]), 43, [row], {"PYSEC-x": _record("HIGH")}.get)
    assert code == 0
    assert lines[0].startswith("ignored")
    assert "reason: accepted-risk" in lines[0]


def test_judge_unused_ignore_warns_without_failing() -> None:
    row = audit.Ignore(
        id="GHSA-absent", reason="r", issue="https://github.com/neilsh/stunt-reel/issues/1"
    )
    code, lines = audit.judge(0, _payload([]), 43, [row], _no_records)
    assert code == 0
    assert any(line.startswith("warning:") and "GHSA-absent" in line for line in lines)


def test_judge_adverse_statuses() -> None:
    code, lines = audit.judge(
        0,
        _payload([], [{"name": "fakepkg", "status": "quarantined", "reason": "r"}]),
        43,
        [],
        _no_records,
    )
    assert code == 1
    assert lines[0].startswith("FAIL")
    assert "fakepkg" in lines[0]
    code, lines = audit.judge(
        0,
        _payload([], [{"name": "fakepkg", "status": "archived", "reason": "r"}]),
        43,
        [],
        _no_records,
    )
    assert code == 0
    assert lines[0].startswith("report")


@pytest.mark.parametrize(
    ("returncode", "stdout"),
    [
        (2, _payload([])),
        (0, "not json"),
        (0, json.dumps({"schema": {"version": "preview"}})),
        (0, _payload([], version="1")),
        (0, _payload([], audited=42)),
    ],
)
def test_judge_bad_runs_exit_2(returncode: int, stdout: str) -> None:
    code, lines = audit.judge(returncode, stdout, 43, [], _no_records)
    assert code == 2, lines


def test_judge_count_mismatch_names_both_counts() -> None:
    code, lines = audit.judge(0, _payload([], audited=42), 43, [], _no_records)
    assert code == 2
    assert "42" in lines[0]
    assert "43" in lines[0]


def test_judge_exit_2_says_could_not_run() -> None:
    code, lines = audit.judge(2, "", 43, [], _no_records)
    assert code == 2
    assert "could not run" in lines[0]


@pytest.mark.parametrize(
    ("body", "pattern"),
    [
        (
            'ignore = [{id = "GHSA-x", issue = "https://github.com/neilsh/stunt-reel/issues/1"}]\n',
            r"GHSA-x.*empty reason",
        ),
        (
            'ignore = [{id = "", reason = "r", issue = "https://github.com/neilsh/stunt-reel/issues/1"}]\n',
            r"\{'id': ''.*empty id",
        ),
        (
            'ignore = [{id = "GHSA-x", reason = "r", issue = "https://example.com/1"}]\n',
            r"GHSA-x.*bad issue",
        ),
        (
            'ignore = [{id = "GHSA-x", reason = "r", issue = "https://github.com/neilsh/stunt-reel/issues/1\\n"}]\n',
            r"GHSA-x.*bad issue",
        ),
    ],
)
def test_ignores_rejects_a_malformed_row(tmp_path: Path, body: str, pattern: str) -> None:
    policy = tmp_path / "python-deps.toml"
    policy.write_text(f"[advisories]\n{body}", encoding="utf-8")
    with pytest.raises(ValueError, match=pattern):
        audit.ignores(policy)


def test_command() -> None:
    bare = audit.command(None)
    assert "audit-command,json-output" in bare
    assert "--service-url" not in bare
    assert "--ignore" not in bare
    with_service = audit.command("http://127.0.0.1:1")
    assert with_service[-2:] == ["--service-url", "http://127.0.0.1:1"]
    assert "--ignore" not in with_service


def test_external_packages_drops_editable_and_virtual(tmp_path: Path) -> None:
    lock = tmp_path / "uv.lock"
    lock.write_text(
        'version = 1\n\n[[package]]\nname = "ext"\nversion = "1.0"\nsource = { registry = "https://pypi.org/simple" }\n\n'
        '[[package]]\nname = "local"\nversion = "0.1"\nsource = { editable = "." }\n\n'
        '[[package]]\nname = "root"\nversion = "0.1"\nsource = { virtual = "." }\n',
        encoding="utf-8",
    )
    assert audit.external_packages(lock) == [("ext", "1.0")]


def test_the_live_ci_deny_job_and_mise_task_are_wired() -> None:
    ci = (ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
    jobs = ci[ci.index("\njobs:\n") :]
    start = re.search(r"^  deny:\n", jobs, re.MULTILINE)
    assert start is not None
    following = re.search(r"^  [\w-]+:\n", jobs[start.end() :], re.MULTILINE)
    deny = jobs[start.start() : start.end() + following.start() if following else len(jobs)]
    assert "mise run audit-py" in deny
    assert "python uv" in deny

    mise = tomllib.loads((ROOT / "mise.toml").read_text(encoding="utf-8"))
    assert "--service-url" not in mise["tasks"]["audit-py"]["run"]
