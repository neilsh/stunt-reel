"""The shared lock reading and ignore validation of `stunt_reel.lock_policy` (#2599)."""

from __future__ import annotations

import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python" / "scripts"))

from stunt_reel import lock_policy  # noqa: E402

_VALID = 'ignore = [{id = "GHSA-x", reason = "r", issue = "https://github.com/neilsh/stunt-reel/issues/1"}]\n'


def test_external_packages_drops_editable_and_virtual(tmp_path: Path) -> None:
    lock = tmp_path / "uv.lock"
    lock.write_text(
        'version = 1\n\n[[package]]\nname = "ext"\nversion = "1.0"\nsource = { registry = "https://pypi.org/simple" }\n\n'
        '[[package]]\nname = "local"\nversion = "0.1"\nsource = { editable = "." }\n\n'
        '[[package]]\nname = "root"\nversion = "0.1"\nsource = { virtual = "." }\n',
        encoding="utf-8",
    )
    assert lock_policy.external_packages(lock) == [("ext", "1.0")]


def test_external_packages_reads_the_live_lock() -> None:
    packages = lock_policy.external_packages(ROOT / "uv.lock")
    assert len(packages) == 43
    assert ("colorama", "0.4.6") in packages


def test_ignores_accepts_a_valid_row(tmp_path: Path) -> None:
    policy = tmp_path / "python-deps.toml"
    policy.write_text(f"[advisories]\n{_VALID}", encoding="utf-8")
    assert lock_policy.ignores(policy) == [
        lock_policy.Ignore(
            id="GHSA-x", reason="r", issue="https://github.com/neilsh/stunt-reel/issues/1"
        )
    ]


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
        ('ignore = ["GHSA-x"]\n', r"not a table"),
    ],
)
def test_ignores_rejects_a_malformed_row(tmp_path: Path, body: str, pattern: str) -> None:
    policy = tmp_path / "python-deps.toml"
    policy.write_text(f"[advisories]\n{body}", encoding="utf-8")
    with pytest.raises(ValueError, match=pattern):
        lock_policy.ignores(policy)
