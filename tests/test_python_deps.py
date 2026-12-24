"""The offline licence census over `uv.lock` (docs-marked, so a Rust-only gate run reaches it)."""

from __future__ import annotations

import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python" / "scripts"))

import python_deps  # noqa: E402

from stunt_reel import lock_policy  # noqa: E402

pytestmark = pytest.mark.docs

ISSUE = "https://github.com/neilsh/stunt-reel/issues/2599"


def test_satisfied() -> None:
    allow = {"MIT", "Apache-2.0", "Apache-2.0 WITH LLVM-exception"}
    ok = allow.__contains__
    assert python_deps.satisfied("MIT", ok)
    assert python_deps.satisfied("GPL-3.0-only OR MIT", ok)
    assert not python_deps.satisfied("MIT AND GPL-3.0-only", ok)
    assert python_deps.satisfied("Apache-2.0 WITH LLVM-exception", ok)
    assert python_deps.satisfied("(MIT OR GPL-3.0-only) AND Apache-2.0", ok)
    for expr, pattern in [("", "empty"), ("(MIT", "unbalanced"), ("MIT ???", "unknown token")]:
        with pytest.raises(ValueError, match=pattern):
            python_deps.satisfied(expr, ok)


def _workspace(tmp_path: Path) -> Path:
    files = {
        "deny.toml": '[licenses]\nallow = ["MIT", "BSD-3-Clause", "Apache-2.0"]\n',
        "uv.lock": (
            'version = 1\n\n[[package]]\nname = "pkg"\nversion = "1.0"\n'
            'source = { registry = "https://pypi.org/simple" }\n\n'
            '[[package]]\nname = "root"\nversion = "0.1"\nsource = { editable = "." }\n'
        ),
        "pyproject.toml": (
            '[build-system]\nrequires = ["hatchling==1.33.0"]\n\n'
            '[project]\nname = "demo"\nversion = "0.1.0"\n'
        ),
        "python-deps.toml": (
            "[advisories]\nignore = []\n\n[package]\n"
            'pkg = { version = "1.0", expression = "MIT", source = "License" }\n\n'
            '[[excluded]]\nrequirement = "hatchling==1.33.0"\n'
            'expression = "MIT"\nreason = "build-time only"\n'
        ),
    }
    for name, text in files.items():
        (tmp_path / name).write_text(text, encoding="utf-8")
    return tmp_path


def _problems(tmp_path: Path, *edits: tuple[str, str, str]) -> list[str]:
    root = _workspace(tmp_path)
    for name, old, new in edits:
        path = root / name
        text = path.read_text(encoding="utf-8")
        assert old in text, (name, old)
        path.write_text(text.replace(old, new, 1), encoding="utf-8")
    return python_deps.problems(root)


def _exception(licence: str, approval: str) -> str:
    return f'[[exception]]\nname = "pkg"\nlicences = ["{licence}"]\napproval = "{approval}"\n\n'


def test_workspace_is_clean(tmp_path: Path) -> None:
    assert python_deps.problems(_workspace(tmp_path)) == []


def test_an_unrecorded_locked_package_fails(tmp_path: Path) -> None:
    problems = _problems(
        tmp_path,
        (
            "uv.lock",
            "version = 1\n",
            (
                'version = 1\n\n[[package]]\nname = "other"\nversion = "2.0"\n'
                'source = { registry = "https://pypi.org/simple" }\n'
            ),
        ),
    )
    assert any("other" in p for p in problems)


def test_a_stale_row_fails(tmp_path: Path) -> None:
    problems = _problems(
        tmp_path,
        (
            "python-deps.toml",
            "[package]\n",
            '[package]\nghost = { version = "9.9", expression = "MIT", source = "License" }\n',
        ),
    )
    assert any("ghost" in p and "stale" in p for p in problems)


def test_a_non_table_package_entry_fails(tmp_path: Path) -> None:
    entry = 'pkg = { version = "1.0", expression = "MIT", source = "License" }'
    problems = _problems(tmp_path, ("python-deps.toml", entry, 'pkg = "1.0"'))
    assert any("pkg" in p and "not a table" in p for p in problems)


def test_a_version_mismatch_fails(tmp_path: Path) -> None:
    problems = _problems(tmp_path, ("python-deps.toml", 'version = "1.0"', 'version = "2.0"'))
    assert any("pkg" in p for p in problems)


def test_an_unallowed_licence_fails(tmp_path: Path) -> None:
    problems = _problems(
        tmp_path, ("python-deps.toml", 'expression = "MIT"', 'expression = "GPL-3.0-only"')
    )
    assert any("pkg" in p and "not allowed" in p for p in problems)


def test_an_allowed_by_exception_licence_passes(tmp_path: Path) -> None:
    exc = _exception("GPL-3.0-only", ISSUE)
    problems = _problems(
        tmp_path,
        ("python-deps.toml", 'expression = "MIT"', 'expression = "GPL-3.0-only"'),
        ("python-deps.toml", "[[excluded]]", exc + "[[excluded]]"),
    )
    assert problems == []


def test_an_exception_with_a_non_issue_url_fails(tmp_path: Path) -> None:
    exc = _exception("GPL-3.0-only", "https://example.com/1")
    problems = _problems(
        tmp_path,
        ("python-deps.toml", 'expression = "MIT"', 'expression = "GPL-3.0-only"'),
        ("python-deps.toml", "[[excluded]]", exc + "[[excluded]]"),
    )
    assert any("pkg" in p and "approval" in p for p in problems)


def test_an_exception_for_an_unused_licence_fails(tmp_path: Path) -> None:
    exc = _exception("GPL-3.0-only", ISSUE)
    problems = _problems(tmp_path, ("python-deps.toml", "[[excluded]]", exc + "[[excluded]]"))
    assert any("GPL-3.0-only" in p for p in problems)


def test_a_build_system_change_without_an_excluded_update_fails(tmp_path: Path) -> None:
    problems = _problems(tmp_path, ("pyproject.toml", "hatchling==1.33.0", "hatchling==2.0.0"))
    assert any("hatchling==2.0.0" in p for p in problems)


def test_a_malformed_ignore_row_fails_offline(tmp_path: Path) -> None:
    row = 'ignore = [{id = "GHSA-x", issue = "https://github.com/neilsh/stunt-reel/issues/1"}]'
    problems = _problems(tmp_path, ("python-deps.toml", "ignore = []", row))
    assert any("GHSA-x" in p for p in problems)


def test_the_live_repository_census() -> None:
    assert python_deps.problems(ROOT) == []
    assert len(set(lock_policy.external_packages(ROOT / "uv.lock"))) == 43
