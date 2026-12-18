"""Check every `uv.lock` package's licence against `deny.toml` and `python-deps.toml` (#2599, ADR 0073).

Offline: the allow-list is read from `deny.toml` `[licenses].allow`, shared with the
Rust check so the two cannot drift, and each locked package's recorded licence
expression in `python-deps.toml` must be satisfied by that list or by a
per-package `[[exception]]` carrying an approval issue URL. `hatchling`, a
build-time requirement outside the lock, is recorded as `[[excluded]]` and still
checked. A lock change that adds or bumps a package fails until its census row
is added here.
"""

from __future__ import annotations

import re
import tomllib
from pathlib import Path
from typing import Any
lazy from collections.abc import Callable

_SOURCES = frozenset({"License-Expression", "License", "classifier", "licence-file"})
_TOKEN_RE = re.compile(r"\(|\)|[A-Za-z0-9][A-Za-z0-9.:+\-]*")
_APPROVAL_PREFIX = "https://github.com/neilsh/stunt-reel/issues/"


def allowed(deny_toml: Path) -> frozenset[str]:
    """The `[licenses].allow` identifiers in *deny_toml*."""
    data: dict[str, Any] = tomllib.loads(deny_toml.read_text(encoding="utf-8"))
    return frozenset(str(x) for x in (data.get("licenses") or {}).get("allow") or [])


# `tests/test_module_layers.py` forbids a script importing another script, so the lock
# reading and ignore validation mirror `py_deps_audit` here instead of importing it.
def _external_packages(lock: Path) -> list[tuple[str, str]]:
    """The `(name, version)` of each locked package that is not editable or virtual."""
    data: dict[str, Any] = tomllib.loads(lock.read_text(encoding="utf-8"))
    return [
        (str(pkg["name"]), str(pkg["version"]))
        for pkg in data.get("package", [])
        if "editable" not in (pkg.get("source") or {})
        and "virtual" not in (pkg.get("source") or {})
    ]


def _validate_ignores(policy: Path) -> None:
    """Raise `ValueError` naming a malformed `[advisories].ignore` row of *policy*."""
    data = tomllib.loads(policy.read_text(encoding="utf-8"))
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
        if not (
            isinstance(issue, str)
            and re.fullmatch(r"https://github\.com/neilsh/stunt-reel/issues/\d+", issue)
        ):
            raise ValueError(f"bad [advisories].ignore row {ident!r}: bad issue {issue!r}")


def _tokens(expression: str) -> list[str]:
    tokens: list[str] = []
    pos = 0
    while pos < len(expression):
        if expression[pos].isspace():
            pos += 1
            continue
        match = _TOKEN_RE.match(expression, pos)
        if match is None:
            raise ValueError(f"unknown token at {expression[pos:]!r} in {expression!r}")
        tokens.append(match.group(0))
        pos = match.end()
    return tokens


def _identifiers(expression: str) -> list[str]:
    """The licence identifiers of a well-formed expression, `WITH` pairs kept whole."""
    tokens = _tokens(expression)
    ids: list[str] = []
    i = 0
    while i < len(tokens):
        tok = tokens[i]
        if tok in ("(", ")", "AND", "OR"):
            i += 1
        elif tok == "WITH":
            raise ValueError(f"dangling WITH in {expression!r}")
        elif i + 1 < len(tokens) and tokens[i + 1] == "WITH":
            if i + 2 >= len(tokens) or tokens[i + 2] in ("(", ")", "AND", "OR", "WITH"):
                raise ValueError(f"dangling WITH in {expression!r}")
            ids.append(f"{tok} WITH {tokens[i + 2]}")
            i += 3
        else:
            ids.append(tok)
            i += 1
    if not ids:
        raise ValueError(f"empty expression {expression!r}")
    return ids


def satisfied(expression: str, ok: Callable[[str], bool]) -> bool:
    """Whether *expression* holds when each identifier is judged by *ok*.

    SPDX operators: `AND` binds tighter than `OR`, `X WITH Y` is one identifier,
    and parentheses group. An empty, unbalanced or unknown-token expression
    raises `ValueError`.
    """
    tokens = _tokens(expression)
    if not tokens:
        raise ValueError("empty licence expression")
    pos = 0

    def peek() -> str | None:
        return tokens[pos] if pos < len(tokens) else None

    def parse_or() -> bool:
        nonlocal pos
        value = parse_and()
        while peek() == "OR":
            pos += 1
            rhs = parse_and()
            value = value or rhs
        return value

    def parse_and() -> bool:
        nonlocal pos
        value = parse_factor()
        while peek() == "AND":
            pos += 1
            rhs = parse_factor()
            value = value and rhs
        return value

    def parse_factor() -> bool:
        nonlocal pos
        tok = peek()
        if tok is None:
            raise ValueError(f"unexpected end of licence expression {expression!r}")
        if tok == "(":
            pos += 1
            value = parse_or()
            if peek() != ")":
                raise ValueError(f"unbalanced parentheses in licence expression {expression!r}")
            pos += 1
            return value
        if tok in (")", "AND", "OR", "WITH"):
            raise ValueError(f"unknown token {tok!r} in licence expression {expression!r}")
        pos += 1
        ident = tok
        if peek() == "WITH":
            pos += 1
            exc = peek()
            if exc is None or exc in ("(", ")", "AND", "OR", "WITH"):
                raise ValueError(f"dangling WITH in licence expression {expression!r}")
            pos += 1
            ident = f"{tok} WITH {exc}"
        return ok(ident)

    result = parse_or()
    if pos != len(tokens):
        raise ValueError(f"trailing tokens in licence expression {expression!r}")
    return result


def _load(path: Path) -> dict[str, Any]:
    return tomllib.loads(path.read_text(encoding="utf-8"))


def problems(root: Path) -> list[str]:
    """Every census, exception, exclusion or ignore-row problem in the tree at *root*."""
    out: list[str] = []
    allow = allowed(root / "deny.toml")
    policy = _load(root / "python-deps.toml")
    rows: list[dict[str, Any]] = policy.get("package") or []
    exceptions: list[dict[str, Any]] = policy.get("exception") or []
    excluded: list[dict[str, Any]] = policy.get("excluded") or []

    try:
        _validate_ignores(root / "python-deps.toml")
    except ValueError as error:
        out.append(str(error))

    locked = _external_packages(root / "uv.lock")
    locked_set = set(locked)
    row_keys: list[tuple[str, str]] = []
    for row in rows:
        name = str(row.get("name") or "?")
        version = str(row.get("version") or "?")
        row_keys.append((name, version))
    row_set = set(row_keys)
    for name, version in locked:
        if (name, version) not in row_set:
            out.append(f"{name} {version}: no [[package]] row in python-deps.toml")
    for row in rows:
        name = str(row.get("name") or "?")
        version = str(row.get("version") or "?")
        if (name, version) not in locked_set:
            out.append(f"{name} {version}: [[package]] row has no locked match (stale)")

    by_name: dict[str, dict[str, Any]] = {}
    for row in rows:
        by_name.setdefault(str(row.get("name") or "?"), row)

    exc_by_name: dict[str, set[str]] = {}
    for exc in exceptions:
        name = str(exc.get("name") or "?")
        lics = {str(x) for x in exc.get("licences") or []}
        exc_by_name.setdefault(name, set()).update(lics)
        approval = exc.get("approval")
        if not (isinstance(approval, str) and approval.strip()):
            out.append(f"{name}: [[exception]] has an empty approval")
        elif not approval.startswith(_APPROVAL_PREFIX):
            out.append(f"{name}: [[exception]] approval {approval!r} is not an issue URL")
        pkg_row = by_name.get(name)
        if pkg_row is None:
            out.append(f"{name}: [[exception]] names a package with no [[package]] row")
        else:
            try:
                used = set(_identifiers(str(pkg_row.get("expression") or "")))
            except ValueError as error:
                out.append(f"{name}: {error}")
                used = set()
            out.extend(
                f"{name}: [[exception]] licence {lic} is not used by its row"
                for lic in sorted(lics)
                if lic not in used
            )

    for row in rows:
        name = str(row.get("name") or "?")
        version = str(row.get("version") or "?")
        source = row.get("source")
        if source not in _SOURCES:
            out.append(f"{name} {version}: bad source {source!r}")
        expression = str(row.get("expression") or "")
        ok_lics = allow | exc_by_name.get(name, set())
        try:
            sat = satisfied(expression, ok_lics.__contains__)
        except ValueError as error:
            out.append(f"{name} {version}: {error}")
            continue
        if not sat:
            out.append(f"{name} {version}: licence {expression!r} is not allowed")

    pyproject = _load(root / "pyproject.toml")
    requires = {str(x) for x in ((pyproject.get("build-system") or {}).get("requires") or [])}
    excl_reqs = {str(r.get("requirement") or "?") for r in excluded}
    out.extend(
        f"{req}: [build-system] requirement has no [[excluded]] row"
        for req in sorted(requires - excl_reqs)
    )
    out.extend(
        f"{req}: [[excluded]] row has no [build-system] requirement (stale)"
        for req in sorted(excl_reqs - requires)
    )
    for row in excluded:
        req = str(row.get("requirement") or "?")
        expression = str(row.get("expression") or "")
        try:
            sat = satisfied(expression, lambda ident: ident in allow)
        except ValueError as error:
            out.append(f"{req}: {error}")
            continue
        if not sat:
            out.append(f"{req}: excluded licence {expression!r} is not allowed")
    return out


def main() -> int:
    """Print every problem, or the passed census line, for the tree at the repo root."""
    root = Path(__file__).resolve().parents[2]
    found = problems(root)
    if found:
        for problem in found:
            print(problem)
        return 1
    locked = len(_external_packages(root / "uv.lock"))
    excluded = len(_load(root / "python-deps.toml").get("excluded") or [])
    print(f"[py-licences] {locked} packages, {excluded} excluded, all allowed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
