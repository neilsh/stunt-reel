"""Offline tests for `python/scripts/open_model_stills.py` (fake renders only)."""

from __future__ import annotations

import contextlib
import sys
from pathlib import Path
from typing import TYPE_CHECKING

from PIL import Image
lazy import pytest

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import open_model_stills  # noqa: E402

from stunt_reel import dataroot, parity_pipeline, public_assets  # noqa: E402

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator
    from contextlib import AbstractContextManager

Call = tuple[list[str], dict[str, str] | None]


def _fake_binary() -> Path:
    return Path("/opt/stuntreel")


def _reference_job(
    tmp_path: Path,
) -> Callable[[Path, str], AbstractContextManager[parity_pipeline.FilmJob]]:
    """A context manager yielding a job whose film is named after the reference row."""

    @contextlib.contextmanager
    def job(_root: Path, name: str) -> Iterator[parity_pipeline.FilmJob]:
        yield parity_pipeline.FilmJob(
            name=name,
            slug=f"vault-{name}",
            flm=tmp_path / f"{name.upper()}.FLM",
            capture=tmp_path / "capture",
            root=tmp_path,
        )

    return job


def _recording_run(
    calls: list[Call],
) -> Callable[[list[str], dict[str, str] | None], tuple[int, str]]:
    """A fake adapter that records each call and writes the asked-for PNG."""

    def run(argv: list[str], env: dict[str, str] | None = None) -> tuple[int, str]:
        calls.append((argv, env))
        png = Path(argv[argv.index("-o") + 1])
        Image.new("RGB", (4, 3), (10, 20, 30)).save(png)
        return 0, ""

    return run


def _use_root(monkeypatch: pytest.MonkeyPatch, root: Path) -> None:
    """Makes *root*, holding a kit folder, the data root the script reads."""
    (root / public_assets.INTO).mkdir(parents=True, exist_ok=True)
    monkeypatch.setenv(dataroot.DATA_ENV, str(root))
    dataroot.data_root.cache_clear()


def _community_film(root: Path) -> Path:
    """Creates the community film under *root* and returns its path."""
    film = root / open_model_stills.COMMUNITY_STILLS[0][0]
    film.parent.mkdir(parents=True)
    film.write_bytes(b"")
    return film


def _sheet_names() -> list[str]:
    """Every default sheet's name, in the order ``main`` renders them."""
    names = [f"{name}_{tick}.png" for name, tick in open_model_stills.REFERENCE_STILLS]
    names += [
        f"{open_model_stills.film_label(Path(film))}_{tick}.png"
        for film, tick in open_model_stills.COMMUNITY_STILLS
    ]
    return names


def test_the_tick_table_is_the_five_reference_and_community_pairs() -> None:
    assert open_model_stills.REFERENCE_STILLS == (
        ("location", 2000),
        ("ctry", 1000),
        ("intro", 1009),
        ("traintnl", 584),
    )
    assert open_model_stills.COMMUNITY_STILLS == (
        ("corpus/siarchive/Films/MultiFLM/Intruder/INTRUD2.FLM", 9700),
    )


def test_still_argvs_puts_open_models_only_on_the_open_panel() -> None:
    binary = Path("/opt/stuntreel")
    flm = Path("DIR/INTRO.FLM")
    panels = Path("build/panels")
    game, opened = open_model_stills.still_argvs(binary, flm, 42, panels, ["--look", "modern"])
    assert game == (
        "game",
        panels / "game.png",
        [
            str(binary),
            str(flm),
            "--headless",
            "--tick-range",
            "42..=42",
            "-o",
            str(panels / "game.png"),
            "--look",
            "modern",
        ],
    )
    assert opened == (
        "open models",
        panels / "open.png",
        [
            str(binary),
            str(flm),
            "--force-open-models",
            "--headless",
            "--tick-range",
            "42..=42",
            "-o",
            str(panels / "open.png"),
            "--look",
            "modern",
        ],
    )


def test_still_argvs_puts_the_pack_order_only_on_the_open_panel() -> None:
    binary = Path("/opt/stuntreel")
    flm = Path("DIR/INTRO.FLM")
    panels = Path("build/panels")
    game, opened = open_model_stills.still_argvs(
        binary, flm, 42, panels, ["--look", "modern"], packs="generated"
    )
    game_default, opened_default = open_model_stills.still_argvs(
        binary, flm, 42, panels, ["--look", "modern"]
    )

    assert "--packs" not in game[2]
    at = opened[2].index("--packs")
    assert opened[2][at : at + 2] == ["--packs", "generated"]
    assert at < opened[2].index("--look")
    assert "--packs" not in game_default[2]
    assert "--packs" not in opened_default[2]


def test_parse_args_splits_the_extra_stuntreel_arguments() -> None:
    args = open_model_stills.parse_args(
        ["--out-dir", "somewhere", "--no-build", "--only", "ctry,intro", "--", "--look", "modern"]
    )
    assert (args.out_dir, args.no_build, args.only, args.extra) == (
        Path("somewhere"),
        True,
        "ctry,intro",
        ["--look", "modern"],
    )


def test_main_writes_one_sheet_per_film_named_after_the_film_and_tick(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    root = tmp_path / "data"
    _community_film(root)
    _use_root(monkeypatch, root)
    monkeypatch.setattr(open_model_stills, "binary_path", _fake_binary)
    calls: list[Call] = []
    monkeypatch.setattr(parity_pipeline, "run_command", _recording_run(calls))
    monkeypatch.setattr(parity_pipeline, "reference_job", _reference_job(tmp_path))
    out_dir = tmp_path / "stills"

    code = open_model_stills.main(["--out-dir", str(out_dir), "--no-build"])

    assert code == 0
    assert len(calls) == 10, "two panels per film"
    player = str(root / public_assets.INTO / "PLAYONE.EXE")
    for argv, _ in calls:
        assert argv[argv.index("--player") + 1] == player, "every panel plays on the kit island"
    assert sorted(path.name for path in out_dir.glob("*.png")) == sorted(_sheet_names())
    lines = capsys.readouterr().out.splitlines()
    assert lines[:-1] == [str(out_dir / name) for name in _sheet_names()]
    assert lines[-1] == "panels: game | open models"


def test_a_missing_community_film_names_the_fetch_and_renders_the_rest(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    root = tmp_path / "data"
    root.mkdir()
    _use_root(monkeypatch, root)
    monkeypatch.setattr(open_model_stills, "binary_path", _fake_binary)
    calls: list[Call] = []
    monkeypatch.setattr(parity_pipeline, "run_command", _recording_run(calls))
    monkeypatch.setattr(parity_pipeline, "reference_job", _reference_job(tmp_path))
    out_dir = tmp_path / "stills"

    code = open_model_stills.main(["--out-dir", str(out_dir), "--no-build"])

    assert code == 1
    assert len(calls) == 8, "the four reference films still rendered"
    assert sorted(path.name for path in out_dir.glob("*.png")) == sorted(_sheet_names()[:4])
    film = root / open_model_stills.COMMUNITY_STILLS[0][0]
    assert capsys.readouterr().err == (
        f"open_model_stills: no {film}; mise run cloud-assets -- fetch corpus-community-films-all\n"
    )


def test_a_missing_kit_names_its_fetch_and_renders_nothing(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    root = tmp_path / "data"
    _use_root(monkeypatch, root)
    (root / public_assets.INTO).rmdir()
    calls: list[Call] = []
    monkeypatch.setattr(parity_pipeline, "run_command", _recording_run(calls))

    code = open_model_stills.main(["--out-dir", str(tmp_path / "stills"), "--no-build"])

    assert code == 1
    assert calls == []
    err = capsys.readouterr().err.splitlines()
    assert err == [
        f"open_model_stills: no kit at {root / public_assets.INTO}; mise run public-assets -- fetch"
    ]


def test_only_ctry_renders_one_film(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    root = tmp_path / "data"
    root.mkdir()
    _use_root(monkeypatch, root)
    monkeypatch.setattr(open_model_stills, "binary_path", _fake_binary)
    calls: list[Call] = []
    monkeypatch.setattr(parity_pipeline, "run_command", _recording_run(calls))
    monkeypatch.setattr(parity_pipeline, "reference_job", _reference_job(tmp_path))
    out_dir = tmp_path / "stills"

    code = open_model_stills.main(["--out-dir", str(out_dir), "--no-build", "--only", "ctry"])

    assert code == 0
    assert len(calls) == 2
    assert [path.name for path in out_dir.glob("*.png")] == ["ctry_1000.png"]
    assert capsys.readouterr().out.splitlines() == [
        str(out_dir / "ctry_1000.png"),
        "panels: game | open models",
    ]
