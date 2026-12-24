"""``cov_rust_part.py`` reads ``cargo llvm-cov show-env`` and refuses to run unsharded."""

from __future__ import annotations

from typing import TYPE_CHECKING

import cov_rust_part
import pytest

if TYPE_CHECKING:
    from pathlib import Path


def test_parse_env_unquotes_values() -> None:
    text = "LLVM_PROFILE_FILE='/t/x-%p-%4m.profraw'\nCARGO_LLVM_COV=1\nnoise\n"
    assert cov_rust_part.parse_env(text) == {
        "LLVM_PROFILE_FILE": "/t/x-%p-%4m.profraw",
        "CARGO_LLVM_COV": "1",
    }


def test_main_refuses_without_a_part(monkeypatch: pytest.MonkeyPatch, tmp_path: Path) -> None:
    monkeypatch.delenv("STUNT_GPU_PART", raising=False)
    monkeypatch.chdir(tmp_path)
    with pytest.raises(SystemExit, match="not k/n"):
        cov_rust_part.main()
