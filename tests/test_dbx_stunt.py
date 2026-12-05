"""The STUNT.EXE boot: the click, the eight UI steps and the staged set, without an emulator."""

from __future__ import annotations

import shutil
import time
from typing import TYPE_CHECKING, cast
lazy from pathlib import Path

import pytest

from stunt_reel.dbx import boot, stunt

if TYPE_CHECKING:
    from stunt_reel.dbx.link import Link

# It imports `boot`, which branches on sys.platform; the Windows smoke job runs marked modules.
pytestmark = pytest.mark.windows


class FakeLink:
    """Records every request and command in one ordered list."""

    def __init__(self) -> None:
        self.events: list[tuple[str, object]] = []

    def ex(self, command: str) -> list[str]:
        self.events.append(("ex", command))
        return []

    def req(self, command: str, **_kwargs: object) -> list[str]:
        self.events.append(("req", command))
        return []


def test_click_presses_the_button(monkeypatch: pytest.MonkeyPatch) -> None:
    link = FakeLink()
    monkeypatch.setattr(time, "sleep", lambda s: link.events.append(("sleep", s)))
    stunt.click(cast("Link", link), 0x2345, 128, 141)
    assert link.events == [
        ("ex", "SM 2345:91F6 080 000 08D 000"),
        ("ex", "SM 2345:91CE 0FF"),
        ("sleep", 0.5),
        ("req", "BREAK"),
        ("ex", "SM 2345:91F4 001"),
        ("ex", "FM 2345:91F4"),
        ("ex", "RUN"),
        ("sleep", 1.0),
        ("req", "BREAK"),
        ("ex", "BPDEL *"),
        ("ex", "SM 2345:91F4 000"),
        ("ex", "RUN"),
        ("sleep", 0.5),
    ]


def test_ui_path_is_eight_steps_in_order() -> None:
    assert len(stunt.UI_STEPS) == 8
    assert stunt.UI_STEPS[0] == (
        stunt.Wait(8.0),
        stunt.Keys((stunt.ESC,)),
        stunt.Wait(4.0),
        stunt.Keys((stunt.ESC,)),
        stunt.Wait(3.0),
    )
    assert stunt.UI_STEPS[1] == (
        stunt.Keys((boot.char_key("1"), boot.KEY_ENTER)),
        stunt.Wait(4.0),
    )
    assert stunt.UI_STEPS[2] == (
        stunt.Keys((boot.char_key("n"),)),
        stunt.Wait(3.0),
        stunt.Keys((boot.char_key("n"),)),
        stunt.Wait(4.0),
    )
    assert isinstance(stunt.UI_STEPS[5][0], stunt.LoadSet)
    clicks = [
        action for step in stunt.UI_STEPS for action in step if isinstance(action, stunt.Click)
    ]
    assert clicks == [
        stunt.Click(128, 141),
        stunt.Click(226, 176),
        stunt.Click(235, 191),
        stunt.Click(40, 28),
    ]


def test_stage_set_copies_the_tree_and_the_variant(tmp_path: Path) -> None:
    build = tmp_path / "tree"
    (build / "SETS").mkdir(parents=True)
    (build / "RES").mkdir()
    (build / "STUNT.EXE").write_bytes(b"MZ")
    (build / "SETS" / "OLD.SET").write_bytes(b"old")
    (build / "RES" / "keep.bin").write_bytes(b"keep")
    (build / "RES" / "drop.exo").write_bytes(b"drop")
    (build / "Stunt Island (1992).exo").write_bytes(b"drop")
    (build / "NEV_001").mkdir()
    (build / "NEV_001" / "STUNT.EXE").write_bytes(b"nev")
    variant = tmp_path / "seek1.set"
    variant.write_bytes(b"variant")
    stage = stunt.stage_set(variant, build)
    try:
        assert stage != build
        assert (stage / "STUNT.EXE").read_bytes() == b"MZ"
        assert (stage / "SETS" / "OLD.SET").read_bytes() == b"old"
        assert (stage / "SETS" / "SEEK1.SET").read_bytes() == b"variant"
        assert (stage / "RES" / "keep.bin").read_bytes() == b"keep"
        assert not (stage / "NEV_001").exists()
        assert list(stage.rglob("*.exo")) == []
        assert not list(stage.rglob("*.EXO"))
    finally:
        shutil.rmtree(stage, ignore_errors=True)


def test_stage_set_needs_the_build_and_the_set(tmp_path: Path) -> None:
    build = tmp_path / "tree"
    build.mkdir()
    variant = tmp_path / "x.set"
    variant.write_bytes(b"x")
    with pytest.raises(FileNotFoundError, match=r"STUNT\.EXE"):
        stunt.stage_set(variant, build)
    (build / "STUNT.EXE").write_bytes(b"MZ")
    with pytest.raises(FileNotFoundError, match="not found"):
        stunt.stage_set(tmp_path / "missing.set", build)
