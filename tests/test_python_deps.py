"""The offline licence census over `uv.lock` (docs-marked, so a Rust-only gate run reaches it)."""

from __future__ import annotations

import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python" / "scripts"))

import py_deps_audit as audit  # noqa: E402
import python_deps  # noqa: E402

pytestmark = pytest.mark.docs


def test_satisfied() -> None:
    allow = {"MIT", "Apache-2.0", "Apache-2.0 WITH LLVM-exception"}
    ok = allow.__contains__
    assert python_deps.satisfied("MIT", ok)
    assert python_deps.satisfied("GPL-3.0-only OR MIT", ok)
    assert not python_deps.satisfied("MIT AND GPL-3.0-only", ok)
    assert python_deps.satisfied("Apache-2.0 WITH LLVM-exception", ok)
    assert python_deps.satisfied("(MIT OR GPL-3.0-only) AND Apache-2.0", ok)
    with pytest.raises(ValueError, match="empty"):
        python_deps.satisfied("", ok)
    with pytest.raises(ValueError, match="unbalanced"):
        python_deps.satisfied("(MIT", ok)
    with pytest.raises(ValueError, match="unknown token"):
        python_deps.satisfied("MIT ???", ok)


def _write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def _workspace(tmp_path: Path) -> Path:
    _write(
        tmp_path / "deny.toml",
        '[licenses]\nallow = ["MIT", "BSD-3-Clause", "Apache-2.0"]\n',
    )
    _write(
        tmp_path / "uv.lock",
        'version = 1\n\n[[package]]\nname = "pkg"\nversion = "1.0"\n'
        'source = { registry = "https://pypi.org/simple" }\n\n'
        '[[package]]\nname = "root"\nversion = "0.1"\nsource = { editable = "." }\n',
    )
    _write(
        tmp_path / "pyproject.toml",
        '[build-system]\nrequires = ["hatchling==1.33.0"]\n\n[project]\nname = "demo"\nversion = "0.1.0"\n',
    )
    _write(
        tmp_path / "python-deps.toml",
        "[advisories]\nignore = []\n\n"
        '[[package]]\nname = "pkg"\nversion = "1.0"\nexpression = "MIT"\nsource = "License"\n\n'
        '[[excluded]]\nrequirement = "hatchling==1.33.0"\nexpression = "MIT"\nreason = "build-time only"\n',
    )
    return tmp_path


def _rewrite(tmp_path: Path, name: str, old: str, new: str) -> None:
    path = tmp_path / name
    text = path.read_text(encoding="utf-8")
    assert old in text, (name, old)
    path.write_text(text.replace(old, new, 1), encoding="utf-8")


def test_workspace_is_clean(tmp_path: Path) -> None:
    assert python_deps.problems(_workspace(tmp_path)) == []


def test_an_unrecorded_locked_package_fails(tmp_path: Path) -> None:
    root = _workspace(tmp_path)
    _rewrite(
        root,
        "uv.lock",
        "version = 1\n",
        'version = 1\n\n[[package]]\nname = "other"\nversion = "2.0"\n'
        'source = { registry = "https://pypi.org/simple" }\n',
    )
    assert any("other" in p for p in python_deps.problems(root))


def test_a_stale_row_fails(tmp_path: Path) -> None:
    root = _workspace(tmp_path)
    _rewrite(
        root,
        "python-deps.toml",
        "[[excluded]]",
        '[[package]]\nname = "ghost"\nversion = "9.9"\nexpression = "MIT"\nsource = "License"\n\n[[excluded]]',
    )
    assert any("ghost" in p and "stale" in p for p in python_deps.problems(root))


def test_a_version_mismatch_fails(tmp_path: Path) -> None:
    root = _workspace(tmp_path)
    _rewrite(root, "python-deps.toml", 'version = "1.0"', 'version = "2.0"')
    assert any("pkg" in p for p in python_deps.problems(root))


def test_an_unallowed_licence_fails(tmp_path: Path) -> None:
    root = _workspace(tmp_path)
    _rewrite(root, "python-deps.toml", 'expression = "MIT"', 'expression = "GPL-3.0-only"')
    assert any("pkg" in p and "not allowed" in p for p in python_deps.problems(root))


def _exception(licence: str, approval: str) -> str:
    return f'[[exception]]\nname = "pkg"\nlicences = ["{licence}"]\napproval = "{approval}"\n\n'


def test_an_allowed_by_exception_licence_passes(tmp_path: Path) -> None:
    root = _workspace(tmp_path)
    _rewrite(root, "python-deps.toml", 'expression = "MIT"', 'expression = "GPL-3.0-only"')
    _rewrite(
        root,
        "python-deps.toml",
        "[[excluded]]",
        _exception("GPL-3.0-only", "https://github.com/neilsh/stunt-reel/issues/2599")
        + "[[excluded]]",
    )
    assert python_deps.problems(root) == []


def test_an_exception_with_a_non_issue_url_fails(tmp_path: Path) -> None:
    root = _workspace(tmp_path)
    _rewrite(root, "python-deps.toml", 'expression = "MIT"', 'expression = "GPL-3.0-only"')
    _rewrite(
        root,
        "python-deps.toml",
        "[[excluded]]",
        _exception("GPL-3.0-only", "https://example.com/1") + "[[excluded]]",
    )
    assert any("pkg" in p and "approval" in p for p in python_deps.problems(root))


def test_an_exception_for_an_unused_licence_fails(tmp_path: Path) -> None:
    root = _workspace(tmp_path)
    _rewrite(
        root,
        "python-deps.toml",
        "[[excluded]]",
        _exception("GPL-3.0-only", "https://github.com/neilsh/stunt-reel/issues/2599")
        + "[[excluded]]",
    )
    assert any("GPL-3.0-only" in p for p in python_deps.problems(root))


def test_a_build_system_change_without_an_excluded_update_fails(tmp_path: Path) -> None:
    root = _workspace(tmp_path)
    _rewrite(root, "pyproject.toml", "hatchling==1.33.0", "hatchling==2.0.0")
    assert any("hatchling==2.0.0" in p for p in python_deps.problems(root))


def test_a_malformed_ignore_row_fails_offline(tmp_path: Path) -> None:
    root = _workspace(tmp_path)
    _rewrite(
        root,
        "python-deps.toml",
        "ignore = []",
        'ignore = [{id = "GHSA-x", issue = "https://github.com/neilsh/stunt-reel/issues/1"}]',
    )
    assert any("GHSA-x" in p for p in python_deps.problems(root))


def _audit_accepts(policy: Path) -> bool:
    try:
        audit.ignores(policy)
    except ValueError:
        return False
    return True


def _deps_accepts(policy: Path) -> bool:
    try:
        python_deps._validate_ignores(policy)
    except ValueError:
        return False
    return True


@pytest.mark.parametrize(
    ("body", "accepted"),
    [
        (
            'ignore = [{id = "GHSA-x", reason = "r", issue = "https://github.com/neilsh/stunt-reel/issues/1"}]\n',
            True,
        ),
        (
            'ignore = [{id = "GHSA-x", issue = "https://github.com/neilsh/stunt-reel/issues/1"}]\n',
            False,
        ),
        (
            'ignore = [{id = "", reason = "r", issue = "https://github.com/neilsh/stunt-reel/issues/1"}]\n',
            False,
        ),
        ('ignore = [{id = "GHSA-x", reason = "r", issue = "https://example.com/1"}]\n', False),
        (
            'ignore = [{id = "GHSA-x", reason = "r", issue = "https://github.com/neilsh/stunt-reel/issues/1\\n"}]\n',
            False,
        ),
        ('ignore = ["GHSA-x"]\n', False),
    ],
)
def test_the_two_ignore_validators_agree(tmp_path: Path, body: str, accepted: bool) -> None:
    """ADR 0073: a change to either rule changes both files; this test ties the copies."""
    policy = tmp_path / "python-deps.toml"
    policy.write_text(f"[advisories]\n{body}", encoding="utf-8")
    assert _audit_accepts(policy) == accepted
    assert _deps_accepts(policy) == accepted


def test_the_two_lock_readers_agree(tmp_path: Path) -> None:
    lock = tmp_path / "uv.lock"
    _write(
        lock,
        'version = 1\n\n[[package]]\nname = "ext"\nversion = "1.0"\nsource = { registry = "https://pypi.org/simple" }\n\n'
        '[[package]]\nname = "local"\nversion = "0.1"\nsource = { editable = "." }\n\n'
        '[[package]]\nname = "root"\nversion = "0.1"\nsource = { virtual = "." }\n',
    )
    assert python_deps._external_packages(lock) == audit.external_packages(lock)
    live = ROOT / "uv.lock"
    assert python_deps._external_packages(live) == audit.external_packages(live)


def test_the_live_repository_census() -> None:
    assert python_deps.problems(ROOT) == []
    locked = set(audit.external_packages(ROOT / "uv.lock"))
    assert len(locked) == 43
