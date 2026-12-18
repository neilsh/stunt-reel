"""Audit `uv.lock` against OSV advisories, failing only on high or worse (#2599, ADR 0073).

Online and CI-only: `uv audit` covers every resolved package in the lock, and this
wrapper rates each advisory from the OSV record uv fetched from the same service.
It fails on a CRITICAL, HIGH or unrated advisory, a `MAL-` malicious-package
record, or a quarantined project, unless an ignore row in `python-deps.toml`
records a reason and an issue for it. `hatchling` is outside the audit because it
is a build-time requirement in an isolated build environment, not a locked
package; its licence is still recorded in `python-deps.toml`.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import tomllib
import urllib.error
import urllib.parse
import urllib.request
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path
from typing import Any

DEFAULT_SERVICE = "https://api.osv.dev"
LABELS = ("CRITICAL", "HIGH", "MODERATE", "LOW")
_LABEL_RANK = {label: len(LABELS) - i for i, label in enumerate(LABELS)}
_ISSUE_RE = re.compile(r"^https://github\.com/neilsh/stunt-reel/issues/\d+$")

Fetch = Callable[[str], "dict[str, object] | None"]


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


def command(service: str | None) -> list[str]:
    """The `uv audit` invocation: locked, JSON output, and the service only when given."""
    argv = [
        "uv",
        "audit",
        "--locked",
        "--preview-features",
        "audit-command,json-output",
        "--output-format",
        "json",
    ]
    if service is not None:
        argv += ["--service-url", service]
    return argv


_AV = {"N": 0.85, "A": 0.62, "L": 0.55, "P": 0.2}
_AC = {"L": 0.77, "H": 0.44}
_UI = {"N": 0.85, "R": 0.62}
_CIA = {"H": 0.56, "L": 0.22, "N": 0.0}
_BASE_KEYS = frozenset({"AV", "AC", "PR", "UI", "S", "C", "I", "A"})


def _roundup(x: float) -> float:
    i = round(x * 100000)
    return i / 100000 if i % 10000 == 0 else (i // 10000 + 1) / 10


def cvss3_base(vector: str) -> float | None:
    """The CVSS v3 base score of *vector*, or `None` when it is not a usable v3 vector."""
    if vector.startswith("CVSS:3.0/"):
        rest = vector[len("CVSS:3.0/") :]
    elif vector.startswith("CVSS:3.1/"):
        rest = vector[len("CVSS:3.1/") :]
    else:
        return None
    values: dict[str, str] = {}
    for part in rest.split("/"):
        if ":" not in part:
            return None
        key, value = part.split(":", 1)
        if key in _BASE_KEYS:
            if key in values:
                return None
            values[key] = value
    if set(values) != _BASE_KEYS:
        return None
    if values["AV"] not in _AV or values["AC"] not in _AC or values["UI"] not in _UI:
        return None
    if values["S"] not in ("U", "C"):
        return None
    if any(values[k] not in _CIA for k in ("C", "I", "A")):
        return None
    if values["S"] == "C":
        pr = {"N": 0.85, "L": 0.68, "H": 0.5}
    else:
        pr = {"N": 0.85, "L": 0.62, "H": 0.27}
    if values["PR"] not in pr:
        return None
    c, i_, a = (_CIA[values[k]] for k in ("C", "I", "A"))
    iss = 1 - (1 - c) * (1 - i_) * (1 - a)
    impact = 6.42 * iss if values["S"] == "U" else 7.52 * (iss - 0.029) - 3.25 * (iss - 0.02) ** 15
    exploitability = (
        8.22 * _AV[values["AV"]] * _AC[values["AC"]] * pr[values["PR"]] * _UI[values["UI"]]
    )
    if impact <= 0:
        return 0.0
    if values["S"] == "U":
        return _roundup(min(impact + exploitability, 10))
    return _roundup(min(1.08 * (impact + exploitability), 10))


def bucket(score: float) -> str:
    """The CVSS v3.1 qualitative bucket for a base *score*."""
    if score >= 9.0:
        return "CRITICAL"
    if score >= 7.0:
        return "HIGH"
    if score >= 4.0:
        return "MODERATE"
    if score > 0.0:
        return "LOW"
    return "NONE"


def osv_fetcher(service: str) -> Fetch:
    """A fetch of OSV records from *service*: `None` on 404, every other error raised."""
    base = service.rstrip("/")

    def fetch(ident: str) -> dict[str, object] | None:
        url = f"{base}/v1/vulns/{urllib.parse.quote(ident, safe='')}"
        request = urllib.request.Request(  # noqa: S310 - the OSV service uv already uses
            url, headers={"User-Agent": "stunt-reel-audit-py"}, method="GET"
        )
        try:
            with urllib.request.urlopen(request, timeout=30) as response:  # noqa: S310
                record: dict[str, object] = json.loads(response.read().decode("utf-8"))
                return record
        except urllib.error.HTTPError as error:
            if error.code == 404:
                return None
            raise

    return fetch


def _label(record: dict[str, object]) -> str | None:
    specific = record.get("database_specific")
    if not isinstance(specific, dict):
        return None
    raw = specific.get("severity")
    if not isinstance(raw, str):
        return None
    label = raw.strip().upper()
    if label == "MEDIUM":
        label = "MODERATE"
    return label if label in _LABEL_RANK else None


def _cvss(record: dict[str, object]) -> tuple[float, str] | None:
    """The highest CVSS v3 score and its version in *record*, or `None`."""
    best: tuple[float, str] | None = None
    entries = record.get("severity")
    if not isinstance(entries, list):
        return None
    for entry in entries:
        if not isinstance(entry, dict) or entry.get("type") != "CVSS_V3":
            continue
        vector = entry.get("score")
        if not isinstance(vector, str):
            continue
        score = cvss3_base(vector)
        if score is None:
            continue
        version = vector.split("/", 1)[0].removeprefix("CVSS:")
        if best is None or score > best[0]:
            best = (score, version)
    return best


def rate(advisory: dict[str, object], fetch: Fetch) -> tuple[str, str]:
    """The rating of one uv advisory and where it came from; see the severity rule."""
    ident = str(advisory.get("id") or "")
    raw_aliases = advisory.get("aliases")
    aliases = [str(a) for a in raw_aliases] if isinstance(raw_aliases, list) else []
    if ident.startswith("MAL-") or any(a.startswith("MAL-") for a in aliases):
        return "CRITICAL", "MAL id"
    own = fetch(ident)
    if own is None:
        raise LookupError(f"no OSV record for {ident}")
    label = _label(own)
    if label is not None:
        return label, "label"
    alias_records: list[tuple[str, dict[str, object]]] = []
    best_label: tuple[int, str, str] | None = None
    for alias in aliases:
        record = fetch(alias)
        if record is None:
            continue
        alias_records.append((alias, record))
        alias_label = _label(record)
        if alias_label is not None:
            rank = _LABEL_RANK[alias_label]
            if best_label is None or rank > best_label[0]:
                best_label = (rank, alias_label, alias)
    if best_label is not None:
        return best_label[1], f"alias {best_label[2]} label"
    own_cvss = _cvss(own)
    if own_cvss is not None:
        score, version = own_cvss
        return bucket(score), f"CVSS {version} {score:.1f}"
    best_cvss: tuple[float, str, str] | None = None
    for alias, record in alias_records:
        found = _cvss(record)
        if found is not None and (best_cvss is None or found[0] > best_cvss[0]):
            best_cvss = (found[0], found[1], alias)
    if best_cvss is not None:
        return bucket(best_cvss[0]), f"alias {best_cvss[2]} CVSS {best_cvss[1]} {best_cvss[0]:.1f}"
    return "UNRATED", "no severity in record or aliases"


def judge(
    returncode: int,
    stdout: str,
    expected: int,
    rows: list[Ignore],
    fetch: Fetch,
) -> tuple[int, list[str]]:
    """Decide the audit from one `uv audit` run: an exit code and the lines to print."""
    if returncode not in (0, 1):
        return 2, [f"uv audit could not run (exit {returncode})"]
    try:
        data: Any = json.loads(stdout)
    except ValueError:
        return 2, ["uv audit output is not JSON"]
    if not isinstance(data, dict):
        return 2, ["uv audit output is not a JSON object"]
    schema = data.get("schema")
    summary = data.get("summary")
    if (
        not isinstance(schema, dict)
        or "version" not in schema
        or not isinstance(summary, dict)
        or "audited_packages" not in summary
        or "vulnerabilities" not in data
        or "adverse_statuses" not in data
    ):
        return 2, [
            "uv audit output lacks schema.version, summary, vulnerabilities or adverse_statuses"
        ]
    if schema["version"] != "preview":
        return 2, [f"uv audit output schema version is {schema['version']!r}, expected 'preview'"]
    audited = summary["audited_packages"]
    if audited != expected:
        return 2, [f"uv audit audited {audited} packages, expected {expected}"]
    by_id = {row.id: row for row in rows}
    used: set[str] = set()
    lines: list[str] = []
    failing = reported = ignored_count = 0
    vulnerabilities = data.get("vulnerabilities") or []
    for advisory in vulnerabilities:
        if not isinstance(advisory, dict):
            return 2, ["uv audit output holds a non-object advisory"]
        ident = str(advisory.get("id") or "")
        dependency = advisory.get("dependency") or {}
        name = str(dependency.get("name") or "?") if isinstance(dependency, dict) else "?"
        version = str(dependency.get("version") or "?") if isinstance(dependency, dict) else "?"
        candidates = [ident, str(advisory.get("display_id") or "")]
        candidates += [str(a) for a in advisory.get("aliases") or []]
        match = next((by_id[c] for c in candidates if c in by_id), None)
        try:
            rating, source = rate(advisory, fetch)
        except (OSError, ValueError, LookupError) as error:
            return 2, [f"could not rate advisory {ident}: {error}"]
        fix_versions = advisory.get("fix_versions") or []
        fixes = ", ".join(str(v) for v in fix_versions) if fix_versions else "-"
        summary_text = str(advisory.get("summary") or "")
        link = str(advisory.get("link") or "")
        if match is not None:
            used.add(match.id)
            ignored_count += 1
            lines.append(
                f"ignored {name} {version} {ident} {rating} ({source}) "
                f"{summary_text} {link} {fixes}; reason: {match.reason}; issue: {match.issue}"
            )
        elif rating in ("CRITICAL", "HIGH", "UNRATED"):
            failing += 1
            lines.append(
                f"FAIL {name} {version} {ident} {rating} ({source}) {summary_text} {link} {fixes}"
            )
        else:
            reported += 1
            lines.append(
                f"report {name} {version} {ident} {rating} ({source}) {summary_text} {link} {fixes}"
            )
    for status in data.get("adverse_statuses") or []:
        if not isinstance(status, dict):
            continue
        sname = str(status.get("name") or "?")
        svalue = str(status.get("status") or "?")
        reason = str(status.get("reason") or "")
        if svalue == "quarantined":
            failing += 1
            lines.append(f"FAIL {sname} {svalue}: {reason}".rstrip())
        else:
            reported += 1
            lines.append(f"report {sname} {svalue}: {reason}".rstrip())
    lines.extend(
        f"warning: ignore {row.id} matched no advisory" for row in rows if row.id not in used
    )
    lines.append(
        f"[audit-py] {expected} packages: {failing} failing, {reported} reported, {ignored_count} ignored"
    )
    return (1 if failing else 0), lines


def main(argv: list[str] | None = None) -> int:
    """Run `uv audit` over the lock at the repo root, rate its advisories, and report."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--service-url", default=None)
    args = parser.parse_args(argv)
    root = Path(__file__).resolve().parents[2]
    try:
        expected = len(external_packages(root / "uv.lock"))
        rows = ignores(root / "python-deps.toml")
    except (OSError, ValueError, tomllib.TOMLDecodeError, KeyError) as error:
        print(f"uv audit policy could not be read: {error}", file=sys.stderr)
        return 2
    completed = subprocess.run(  # noqa: S603 - fixed uv audit arguments built above
        command(args.service_url),
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    service = args.service_url or DEFAULT_SERVICE
    code, lines = judge(
        completed.returncode, completed.stdout, expected, rows, osv_fetcher(service)
    )
    if code == 2 and completed.stderr.strip():
        print(completed.stderr.rstrip(), file=sys.stderr)
    for line in lines:
        print(line)
    return code


if __name__ == "__main__":
    raise SystemExit(main())
