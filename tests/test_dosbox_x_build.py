"""`mise run dosbox-x-build`: when a cached Linux DOSBox-X counts as current."""

from __future__ import annotations

lazy from pathlib import Path

import dosbox_x_build as b
import pytest

from stunt_reel.dbx.boot import DOSBOX_X_VERSION

pytestmark = pytest.mark.windows


def test_is_current_needs_binary_and_matching_stamp(tmp_path: Path) -> None:
    assert not b.is_current(tmp_path)
    (tmp_path / "dosbox-x").write_bytes(b"")
    assert not b.is_current(tmp_path)
    (tmp_path / b.STAMP).write_text("0" * 40 + "\n", encoding="utf-8")
    assert not b.is_current(tmp_path)
    (tmp_path / b.STAMP).write_text(b.COMMIT + "\n", encoding="utf-8")
    assert b.is_current(tmp_path)


def test_tag_is_the_runtime_version() -> None:
    assert f"dosbox-x-v{DOSBOX_X_VERSION}" == b.TAG
