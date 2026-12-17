"""Direct-dependency admissions for the first-pass manifests (issue #2616).

The ledger is ``dependencies.toml`` at the repository root, beside ``deny.toml``.
Each ``[[admission]]`` entry is keyed by ecosystem, consuming manifest, dependency
name and usage category, and carries the admitting ADR or policy path (or the
``baseline`` marker for an entry seeded from a manifest as it stood when the
ledger landed) and a ``usage`` naming the job the dependency does.

First pass: Rust workspace declarations (including target-specific ones, with
workspace inheritance charged to the consuming crate), the Python ``[project]``
dependencies and dependency groups in ``pyproject.toml``, and ``site/package.json``.
``mise.toml`` tool pins and the ``tools/*`` npm projects are out of scope.
Licence checking stays with cargo-deny (Rust) and issue #2599 (Python); this
module checks admission only.
"""

from __future__ import annotations

import json
import re
import sys
import tomllib
from dataclasses import dataclass
from typing import Any
lazy from pathlib import Path

#: A ledger or manifest key: (ecosystem, consuming manifest, name, category).
Key = tuple[str, str, str, str]

ECOSYSTEMS = frozenset({"rust", "python", "npm"})

#: Rust and npm sections by their TOML/JSON names, mapped to the category a key carries.
_RUST_CATEGORIES = {
    "dependencies": "runtime",
    "dev-dependencies": "dev",
    "build-dependencies": "build",
}
_NPM_CATEGORIES = {"dependencies": "runtime", "devDependencies": "dev"}

#: Admissions that admit a Python dependency in the dev group only, so they can
#: never admit a ``[project]`` runtime dependency: ADR 0010 keeps the shipped
#: wheel free of runtime dependencies, and ADR 0058 amends it for the dev group
#: only, recording that a runtime dependency needs its own record.
DEV_ONLY_ADMISSIONS = frozenset(
    {
        "docs/adr/0010-python-scripts-may-take-well-established-dependencies.md",
        "docs/adr/0058-stunt-reel-is-repo-internal-tooling-that-may-take-dev-dependencies.md",
    }
)

_ENTRY_FIELDS = frozenset(
    {"ecosystem", "manifest", "name", "category", "admission", "usage", "baseline"}
)

_PY_NAME = re.compile(r"^\s*([A-Za-z0-9._-]+)")


def format_key(key: Key) -> str:
    """Render *key* as ``ecosystem manifest name category`` for failure messages."""
    return " ".join(key)


@dataclass(frozen=True)
class Admission:
    """One ledger row; ``baseline`` marks a seeded entry with no admitting record."""

    ecosystem: str
    manifest: str
    name: str
    category: str
    admission: str
    usage: str
    baseline: bool = False

    @property
    def key(self) -> Key:
        """The key this entry admits."""
        return (self.ecosystem, self.manifest, self.name, self.category)


def _table(value: object) -> dict[str, Any]:
    """*value* as a table, or an empty one when it is not a table."""
    return value if isinstance(value, dict) else {}


def _load_toml(path: Path) -> dict[str, Any]:
    """Parse the TOML file at *path*."""
    with path.open("rb") as stream:
        return tomllib.load(stream)


def _is_internal_path(root: Path, manifest_dir: Path, spec: dict[str, Any]) -> bool:
    """Whether a ``path`` dependency resolves inside the workspace's ``crates/``."""
    raw = spec.get("path")
    if not isinstance(raw, str):
        return False
    resolved = (manifest_dir / raw).resolve()
    try:
        resolved.relative_to((root / "crates").resolve())
    except ValueError:
        return False
    return True


def _rust_spec_name(alias: str, spec: object) -> tuple[str, dict[str, Any]]:
    """The real package name a Rust dependency spec keys on, and the spec itself."""
    if isinstance(spec, str):
        return alias, {"version": spec}
    table = _table(spec)
    package = table.get("package")
    return (package if isinstance(package, str) else alias), table


def _rust_keys(
    root: Path, manifest_path: Path, data: dict[str, Any], workspace: dict[str, Any]
) -> set[Key]:
    """Keys declared by one crate manifest, expanding any workspace inheritance."""
    manifest = manifest_path.relative_to(root).as_posix()
    keys: set[Key] = set()
    sections: list[dict[str, Any]] = [
        data,
        *(target for target in _table(data.get("target")).values() if isinstance(target, dict)),
    ]
    for section in sections:
        for section_name, category in _RUST_CATEGORIES.items():
            declared = section.get(section_name)
            if not isinstance(declared, dict):
                continue
            for alias, raw_spec in declared.items():
                spec = raw_spec
                base_dir = manifest_path.parent
                if isinstance(spec, dict) and spec.get("workspace") is True:
                    package = spec.get("package")
                    inherited = workspace.get(package if isinstance(package, str) else alias)
                    if inherited is None:
                        inherited = workspace.get(alias)
                    merged: dict[str, Any] = {}
                    if isinstance(inherited, str):
                        merged["version"] = inherited
                    elif isinstance(inherited, dict):
                        merged.update(inherited)
                        base_dir = root
                    merged.update({k: v for k, v in spec.items() if k != "workspace"})
                    spec = merged
                name, resolved = _rust_spec_name(alias, spec)
                if _is_internal_path(root, base_dir, resolved):
                    continue
                keys.add(("rust", manifest, name, category))
    return keys


def _rust_manifest_keys(root: Path) -> set[Key]:
    """Keys from the root ``Cargo.toml`` workspace and every member crate."""
    root_manifest = root / "Cargo.toml"
    if not root_manifest.is_file():
        return set()
    data = _load_toml(root_manifest)
    workspace_table = _table(data.get("workspace"))
    workspace = workspace_table.get("dependencies")
    workspace = workspace if isinstance(workspace, dict) else {}
    keys: set[Key] = set()
    # A root manifest that is also a package declares its own dependencies.
    if isinstance(data.get("package"), dict) and any(
        isinstance(data.get(section), dict) for section in _RUST_CATEGORIES
    ):
        keys |= _rust_keys(root, root_manifest, data, workspace)
    members = workspace_table.get("members")
    excluded = (
        {entry for entry in workspace_table.get("exclude", []) if isinstance(entry, str)}
        if isinstance(workspace_table.get("exclude"), list)
        else set()
    )
    member_dirs: list[Path] = []
    if isinstance(members, list) and members:
        for pattern in members:
            if not isinstance(pattern, str):
                continue
            if "*" in pattern:
                member_dirs.extend(p for p in sorted(root.glob(pattern)) if p.is_dir())
            else:
                member_dirs.append(root / pattern)
    else:
        crates_dir = root / "crates"
        if crates_dir.is_dir():
            member_dirs = [p for p in sorted(crates_dir.iterdir()) if p.is_dir()]
    for member_dir in member_dirs:
        rel = member_dir.relative_to(root).as_posix() if member_dir.is_relative_to(root) else ""
        if rel in excluded or member_dir.name in excluded:
            continue
        manifest_path = member_dir / "Cargo.toml"
        if not manifest_path.is_file():
            continue
        keys |= _rust_keys(root, manifest_path, _load_toml(manifest_path), workspace)
    return keys


def _normalize_python_name(requirement: str) -> str:
    """The PEP 503-normalized name of a requirement string, extras aside."""
    match = _PY_NAME.match(requirement)
    name = match.group(1) if match else requirement.strip()
    return re.sub(r"[-_.]+", "-", name).lower()


def _python_group_names(groups: dict[str, Any], group: str, seen: frozenset[str]) -> set[str]:
    """Normalized names in one dependency group, expanding ``include-group`` entries."""
    if group in seen:
        return set()
    seen = seen | {group}
    names: set[str] = set()
    members = groups.get(group)
    if not isinstance(members, list):
        return names
    for member in members:
        if isinstance(member, str):
            names.add(_normalize_python_name(member))
        elif isinstance(member, dict):
            included = member.get("include-group")
            if isinstance(included, str):
                names |= _python_group_names(groups, included, seen)
    return names


def _python_manifest_keys(root: Path) -> set[Key]:
    """Keys from ``pyproject.toml``: runtime ``[project]`` deps and each group by name."""
    path = root / "pyproject.toml"
    if not path.is_file():
        return set()
    data = _load_toml(path)
    keys: set[Key] = set()
    dependencies = _table(data.get("project")).get("dependencies")
    if isinstance(dependencies, list):
        for requirement in dependencies:
            if isinstance(requirement, str):
                keys.add(
                    ("python", "pyproject.toml", _normalize_python_name(requirement), "runtime")
                )
    groups = data.get("dependency-groups")
    if isinstance(groups, dict):
        for group in groups:
            for name in _python_group_names(groups, group, frozenset()):
                keys.add(("python", "pyproject.toml", name, group))
    return keys


def _npm_manifest_keys(root: Path) -> set[Key]:
    """Keys from ``site/package.json`` ``dependencies`` and ``devDependencies`` only.

    An npm ``overrides`` pin is not a direct declaration and gets no entry.
    """
    path = root / "site" / "package.json"
    if not path.is_file():
        return set()
    data = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(data, dict):
        return set()
    keys: set[Key] = set()
    for section, category in _NPM_CATEGORIES.items():
        declared = data.get(section)
        if isinstance(declared, dict):
            for name in declared:
                keys.add(("npm", "site/package.json", name, category))
    return keys


def manifest_keys(root: Path) -> set[Key]:
    """Every direct-dependency key the first-pass manifests declare under *root*."""
    return _rust_manifest_keys(root) | _python_manifest_keys(root) | _npm_manifest_keys(root)


def _raw_entries(root: Path) -> tuple[list[dict[str, Any]], list[str]]:
    """The ledger's raw tables, and a problem when the ledger itself is unreadable."""
    path = root / "dependencies.toml"
    if not path.is_file():
        return [], [f"no admission ledger at {path.relative_to(root).as_posix()}"]
    raw = _load_toml(path).get("admission")
    if not isinstance(raw, list):
        return [], ["dependencies.toml holds no [[admission]] entries"]
    return [entry for entry in raw if isinstance(entry, dict)], []


def _admission(raw: dict[str, Any]) -> Admission:
    """One ledger row from its raw table, with missing fields left empty."""
    return Admission(
        ecosystem=str(raw.get("ecosystem", "")),
        manifest=str(raw.get("manifest", "")),
        name=str(raw.get("name", "")),
        category=str(raw.get("category", "")),
        admission=str(raw.get("admission", "")),
        usage=str(raw.get("usage", "")),
        baseline=raw.get("baseline") is True,
    )


def ledger_entries(root: Path) -> list[Admission]:
    """The ledger's entries under *root*, with missing fields left empty."""
    return [_admission(raw) for raw in _raw_entries(root)[0]]


def problems_for(root: Path, baseline_keys: frozenset[Key]) -> list[str]:
    """Every ledger mismatch under *root*, naming the key and door to fix each one.

    *baseline_keys* is the seeded baseline pinned by the caller: a baseline
    entry outside it, and a runtime entry carrying a dev-only admission, are
    problems even when the key matches a manifest.
    """
    problems: list[str] = []
    raw_entries, problems = _raw_entries(root)
    entries: list[Admission] = []
    seen: set[Key] = set()
    for index, raw in enumerate(raw_entries):
        unknown = sorted(set(raw) - _ENTRY_FIELDS)
        if unknown:
            problems.append(
                f"dependencies.toml entry {index} has unknown field(s) {', '.join(unknown)}"
            )
        entry = _admission(raw)
        entries.append(entry)
        key = entry.key
        for field in ("ecosystem", "manifest", "name", "category", "admission", "usage"):
            if not getattr(entry, field):
                problems.append(f"admission entry {format_key(key)} has no {field}")
        if entry.ecosystem and entry.ecosystem not in ECOSYSTEMS:
            problems.append(
                f"admission entry {format_key(key)} names unknown ecosystem {entry.ecosystem!r}"
            )
        if "baseline" in raw and not isinstance(raw["baseline"], bool):
            problems.append(f"admission entry {format_key(key)} baseline is not a boolean")
        if entry.baseline and entry.admission != "baseline":
            problems.append(
                f"admission entry {format_key(key)} is baseline but its admission is "
                f"{entry.admission!r}, not 'baseline'"
            )
        if entry.admission == "baseline" and not entry.baseline:
            problems.append(
                f"admission entry {format_key(key)} carries the baseline marker without baseline = true"
            )
        if key in seen:
            problems.append(f"admission ledger lists {format_key(key)} twice")
        seen.add(key)
        if entry.baseline:
            if key not in baseline_keys:
                problems.append(
                    f"admission entry {format_key(key)} uses the baseline marker but is not in the "
                    "seeded baseline: a new direct dependency must name its admitting ADR or policy "
                    "in dependencies.toml"
                )
        elif entry.admission:
            admission_path = root / entry.admission
            if (
                Path(entry.admission).is_absolute()
                or ".." in Path(entry.admission).parts
                or not admission_path.is_file()
            ):
                problems.append(
                    f"admission entry {format_key(key)} names admitting record "
                    f"{entry.admission!r}, which is not a file in this repository"
                )
            if (
                entry.ecosystem == "python"
                and entry.category == "runtime"
                and entry.admission in DEV_ONLY_ADMISSIONS
            ):
                problems.append(
                    f"admission entry {format_key(key)} is a runtime dependency admitted only as a "
                    f"dev-group dependency by {entry.admission}: name the record that admits it at runtime"
                )
    ledger_keys = {entry.key for entry in entries}
    declared = manifest_keys(root)
    for key in sorted(declared - ledger_keys):
        problems.append(
            f"direct dependency {format_key(key)} has no entry in dependencies.toml: "
            "add an [[admission]] entry naming the admitting ADR or policy and the job it does"
        )
    for key in sorted(ledger_keys - declared):
        problems.append(
            f"admission ledger entry {format_key(key)} is stale: no first-pass manifest declares it; "
            "remove the entry from dependencies.toml"
        )
    return problems


def main(argv: list[str] | None = None) -> int:
    """Check one checkout's ledger against its manifests, printing each problem.

    The baseline set is the ledger's own baseline entries; the gate's test pins
    that set against the seeded baseline, which a command-line run cannot do.
    Usage: ``python python/scripts/dependency_admissions.py [root]``
    """
    args = sys.argv[1:] if argv is None else argv
    root = Path(args[0]) if args else Path(__file__).resolve().parents[2]
    baseline = frozenset(entry.key for entry in ledger_entries(root) if entry.baseline)
    problems = problems_for(root, baseline)
    for problem in problems:
        print(problem)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
