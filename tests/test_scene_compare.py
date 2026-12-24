"""Offline tests for `python/scripts/scene_compare.py` (synthetic images and fake renders only)."""

from __future__ import annotations

import os
import sys
from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from PIL import Image

if TYPE_CHECKING:
    from collections.abc import Callable

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import scene_compare  # noqa: E402

from stunt_reel import parity_pipeline  # noqa: E402
from stunt_reel.images import load_rgb  # noqa: E402

Call = tuple[list[str], dict[str, str]]


def _fake_binary() -> Path:
    return Path("/opt/stuntreel")


def _film(tmp_path: Path) -> Path:
    film = tmp_path / "INTRO.FLM"
    film.write_bytes(b"")
    return film


def _recording_run(
    calls: list[Call], *, code: int = 0, tail: str = "", write: bool = True
) -> Callable[[list[str], dict[str, str] | None], tuple[int, str]]:
    """A fake adapter that records each call and, by default, writes the asked-for PNG."""

    def run(argv: list[str], env: dict[str, str] | None = None) -> tuple[int, str]:
        assert env is not None
        calls.append((argv, dict(env)))
        if write:
            png = Path(argv[argv.index("-o") + 1])
            Image.new("RGB", (4, 3), (10, 20, 30)).save(png)
        return code, tail

    return run


def test_parse_variant_reads_a_name_and_its_environment() -> None:
    assert scene_compare.parse_variant("plain") == scene_compare.Variant("plain", {})
    assert scene_compare.parse_variant("mod:DBG_X=1,DBG_Y=a=b") == scene_compare.Variant(
        "mod", {"DBG_X": "1", "DBG_Y": "a=b"}
    )
    assert scene_compare.parse_variant("mod").label == "mod"


@pytest.mark.parametrize(
    ("spec", "message"),
    [
        (":DBG_X=1", "needs a name"),
        ("mod:DBG-X=1", "bad variable name"),
        ("mod:=1", "bad variable name"),
        ("mod:DBG_X", "expected KEY=VALUE"),
        ("mod:DBG_X=1,", "expected KEY=VALUE"),
    ],
)
def test_parse_variant_rejects_a_bad_spec(spec: str, message: str) -> None:
    with pytest.raises(ValueError, match=message):
        scene_compare.parse_variant(spec)


def test_parse_variants_rejects_a_repeated_name() -> None:
    with pytest.raises(ValueError, match="repeats the name A"):
        scene_compare.parse_variants(["A", "B:DBG_X=1", "A"])


def test_split_argv_keeps_everything_after_the_first_divider() -> None:
    assert scene_compare.split_argv(["F.FLM", "3", "--variant", "A"]) == (
        ["F.FLM", "3", "--variant", "A"],
        [],
    )
    assert scene_compare.split_argv(["F.FLM", "3", "--", "--look", "modern"]) == (
        ["F.FLM", "3"],
        ["--look", "modern"],
    )


def test_render_argv_puts_the_flags_in_their_fixed_order() -> None:
    binary = Path("/bin/stuntreel")
    film = Path("DIR/INTRO.FLM")
    png = Path("build/out.png")
    expected = [
        str(binary),
        str(film),
        "--headless",
        "--tick-range",
        "42..=42",
        "-o",
        str(png),
        "--look",
        "modern",
    ]
    assert (
        scene_compare.render_argv(binary, film, 42, png, ["--look", "modern"], open_models=False)
        == expected
    )
    assert scene_compare.render_argv(
        binary, film, 42, png, ["--look", "modern"], open_models=True
    ) == [*expected[:2], "--force-open-models", *expected[2:]]


def test_draw_sheet_pastes_panels_side_by_side_under_a_black_header(tmp_path: Path) -> None:
    first, second = tmp_path / "first.png", tmp_path / "second.png"
    Image.new("RGB", (4, 3), (255, 0, 0)).save(first)
    Image.new("RGB", (2, 2), (0, 0, 255)).save(second)
    out = tmp_path / "nested" / "sheet.png"
    scene_compare.draw_sheet([first, second], ["game", "mod"], out)
    image = load_rgb(out)
    head, gap = scene_compare.HEADER, scene_compare.GAP
    assert image.size == (4 * 2 + gap, head + 3)
    strip = {image.getpixel((x, y)) for x in range(image.width) for y in range(head)}
    assert (255, 255, 255) in strip, "white labels"
    assert scene_compare.DIVIDER not in strip, "on a black strip across every column"
    assert image.getpixel((4, 0)) == (0, 0, 0), "the divider does not cut the header"
    assert image.getpixel((0, head)) == (255, 0, 0)
    assert image.getpixel((4, head)) == scene_compare.DIVIDER
    assert image.getpixel((4 + gap, head)) == (0, 0, 255)
    assert image.getpixel((4 + gap + 1, head + 1)) == (0, 0, 255)
    assert image.getpixel((4 + gap + 2, head + 2)) == (0, 0, 0), "smaller panel over black"


def test_main_renders_the_game_and_each_variant_then_labels_the_sheet(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    film = _film(tmp_path)
    monkeypatch.setattr(scene_compare, "REPO_ROOT", tmp_path)
    monkeypatch.setattr(scene_compare, "binary_path", _fake_binary)
    calls: list[Call] = []
    monkeypatch.setattr(parity_pipeline, "run_command", _recording_run(calls))
    code = scene_compare.main(
        [
            str(film),
            "42",
            "--variant",
            "plain",
            "--variant",
            "mod:DBG_X=1,DBG_Y=2",
            "--no-build",
            "--",
            "--look",
            "modern",
        ]
    )
    assert code == 0
    panels = tmp_path / scene_compare.COMPARE_DIR / "intro_42"
    by_name = {Path(argv[argv.index("-o") + 1]).name: (argv, env) for argv, env in calls}
    assert set(by_name) == {"game.png", "variant_0.png", "variant_1.png"}
    game, game_env = by_name["game.png"]
    assert game == [
        str(_fake_binary()),
        str(film),
        "--headless",
        "--tick-range",
        "42..=42",
        "-o",
        str(panels / "game.png"),
        "--look",
        "modern",
    ]
    assert game_env == dict(os.environ)
    first, first_env = by_name["variant_0.png"]
    assert first[2] == "--force-open-models"
    assert first[-2:] == ["--look", "modern"]
    assert first_env == dict(os.environ)
    second, second_env = by_name["variant_1.png"]
    assert second[2] == "--force-open-models"
    assert second_env == {**os.environ, "DBG_X": "1", "DBG_Y": "2"}
    out = tmp_path / scene_compare.COMPARE_DIR / "intro_42.png"
    lines = capsys.readouterr().out.splitlines()
    assert lines == [str(out), "panels: game | plain | mod"]
    assert load_rgb(out).size == (
        4 * 3 + scene_compare.GAP * 2,
        scene_compare.HEADER + 3,
    )


def test_main_honours_no_game_out_and_no_extra_arguments(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    film = _film(tmp_path)
    monkeypatch.setattr(scene_compare, "REPO_ROOT", tmp_path)
    monkeypatch.setattr(scene_compare, "binary_path", _fake_binary)
    calls: list[Call] = []
    monkeypatch.setattr(parity_pipeline, "run_command", _recording_run(calls))
    out = tmp_path / "elsewhere" / "one.png"
    code = scene_compare.main(
        [
            str(film),
            "7",
            "--variant",
            "A:DBG_X=1",
            "--no-game",
            "--no-build",
            "--out",
            str(out),
        ]
    )
    assert code == 0
    assert len(calls) == 1
    argv, _env = calls[0]
    assert Path(argv[argv.index("-o") + 1]).name == "variant_0.png"
    assert argv[-1] == str(tmp_path / scene_compare.COMPARE_DIR / "intro_7" / "variant_0.png")
    assert capsys.readouterr().out.splitlines() == [str(out), "panels: A"]
    assert out.is_file()


def test_main_returns_1_after_every_panel_when_a_render_fails(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    film = _film(tmp_path)
    monkeypatch.setattr(scene_compare, "REPO_ROOT", tmp_path)
    monkeypatch.setattr(scene_compare, "binary_path", _fake_binary)
    calls: list[Call] = []
    monkeypatch.setattr(
        parity_pipeline, "run_command", _recording_run(calls, code=3, tail="boom", write=False)
    )
    code = scene_compare.main(
        [str(film), "7", "--variant", "A", "--variant", "B", "--no-game", "--no-build"]
    )
    assert code == 1
    assert len(calls) == 2, "every panel still ran"
    err = capsys.readouterr().err
    assert "scene_compare: A exited 3:\nboom" in err
    assert "scene_compare: B exited 3:\nboom" in err


def test_main_returns_1_when_a_successful_render_wrote_no_png(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    film = _film(tmp_path)
    monkeypatch.setattr(scene_compare, "REPO_ROOT", tmp_path)
    monkeypatch.setattr(scene_compare, "binary_path", _fake_binary)
    monkeypatch.setattr(parity_pipeline, "run_command", _recording_run([], write=False))
    code = scene_compare.main([str(film), "7", "--variant", "A", "--no-game", "--no-build"])
    assert code == 1
    err = capsys.readouterr().err
    assert "scene_compare: A exited 0:" in err
    assert "no PNG at" in err


def test_main_exits_2_for_a_repeated_variant_name(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    film = _film(tmp_path)
    code = scene_compare.main([str(film), "0", "--variant", "A", "--variant", "A", "--no-build"])
    assert code == 2
    assert "repeats the name A" in capsys.readouterr().err


def test_main_exits_2_for_a_bad_variant_spec(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    film = _film(tmp_path)
    code = scene_compare.main([str(film), "0", "--variant", "A:not-a-pair", "--no-build"])
    assert code == 2
    err = capsys.readouterr().err
    assert err.startswith("scene_compare: ")


def test_main_needs_an_existing_film_and_a_valid_tick(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    missing = tmp_path / "NONE.FLM"
    assert scene_compare.main([str(missing), "0", "--variant", "A", "--no-build"]) == 2
    film = _film(tmp_path)
    assert scene_compare.main([str(film), "x", "--variant", "A", "--no-build"]) == 2
    assert scene_compare.main([str(film), "-1", "--variant", "A", "--no-build"]) == 2
    assert "no film" in capsys.readouterr().err
