"""One flag means one thing in every mise task's script, and each old spelling still works (#3016)."""

from __future__ import annotations

import argparse
import importlib.util
import sys
from pathlib import Path
from types import ModuleType
from typing import Any

import pytest

from stunt_reel import cli_args, dataroot, parity_layout

REPO_ROOT = Path(__file__).resolve().parent.parent
SCRIPTS = REPO_ROOT / "python" / "scripts"
sys.path.insert(0, str(SCRIPTS))


def _load(name: str, path: Path | None = None) -> Any:
    spec = importlib.util.spec_from_file_location(f"{name}_args", path or SCRIPTS / f"{name}.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


class _CaughtError(Exception):
    def __init__(self, parser: argparse.ArgumentParser) -> None:
        super().__init__(parser.prog)
        self.parser = parser


def _parser_of(script: str, monkeypatch: pytest.MonkeyPatch) -> argparse.ArgumentParser:
    """The parser *script* builds, caught where it would first parse."""

    def stop(parser: argparse.ArgumentParser, *_args: object, **_kwargs: object) -> None:
        raise _CaughtError(parser)

    module = _load(script)
    for name in ("_parser", "build_parser"):
        if hasattr(module, name):
            built: argparse.ArgumentParser = getattr(module, name)()
            return built
    monkeypatch.setattr(argparse.ArgumentParser, "parse_args", stop)
    monkeypatch.setattr(sys, "argv", [script])
    entry = getattr(module, "parse_args", None) or module.main
    with pytest.raises(_CaughtError) as caught:
        entry([]) if entry.__code__.co_argcount else entry()
    found: argparse.ArgumentParser = caught.value.parser
    return found


def _subparser(parser: argparse.ArgumentParser, name: str) -> argparse.ArgumentParser:
    for action in parser._actions:
        if isinstance(action, argparse._SubParsersAction):
            chosen: argparse.ArgumentParser = action.choices[name]
            return chosen
    raise AssertionError(f"{parser.prog} has no subcommands")


#: script, subcommand or None, new spelling, old spelling
RENAMED = [
    ("parity_frame", None, "--film", "--flm"),
    ("batch_parity", None, "--films", "--only"),
    ("batch_parity", None, "--rerun", "--force"),
    ("community_parity", "inventory", "--films", "--only"),
    ("community_parity", "collect", "--films", "--only"),
    ("film_sweep", None, "--films", "--only"),
    ("film_sweep", None, "--out", "--out-dir"),
    ("open_model_stills", None, "--films", "--only"),
    ("open_model_stills", None, "--out", "--out-dir"),
    ("open_compare", None, "--out", "--out-dir"),
    ("blind_sheet", "draw", "--out", "--out-dir"),
    ("pad_all", None, "--out", "--output"),
    ("superset_all", None, "--out", "--output"),
    ("stub_sound_samples", None, "--out", "--output"),
    ("bake_sand3d", None, "--ids", "--only"),
    ("bake_sand3d", None, "--rerun", "--force"),
    ("play", None, "--game", "--game-root"),
    ("capture_playone_reference", None, "--game", "--game-root"),
    ("capture_video", None, "--game", "--game-root"),
    ("make_all", None, "--game", "--game-root"),
    ("ab", None, "--allow-busy", "--force"),
    ("modern_bench", None, "--allow-busy", "--force"),
    ("label_sync", None, "--yes", "--apply"),
    ("letter_glbs", None, "--check-size", "--check"),
]


@pytest.mark.parametrize(("script", "command", "new", "old"), RENAMED)
def test_the_old_spelling_parses_as_the_new_one_and_help_shows_only_the_new(
    script: str, command: str | None, new: str, old: str, monkeypatch: pytest.MonkeyPatch
) -> None:
    parser = _parser_of(script, monkeypatch)
    if command is not None:
        parser = _subparser(parser, command)
    actions = parser._option_string_actions
    assert actions[old] is actions[new]
    assert new in actions[new].option_strings
    assert old not in actions[new].option_strings
    # The description may mention anything; only the usage and options must not name the old one.
    usage = parser.format_usage()
    options = parser.format_help().partition("options:")[2]
    assert f"{old} " not in f"{usage} {options} ".replace("]", " ").replace(",", " ")


@pytest.mark.parametrize("script", ["pad_all", "superset_all", "stub_sound_samples"])
def test_the_archive_tools_keep_the_short_output_flag(
    script: str, monkeypatch: pytest.MonkeyPatch
) -> None:
    actions = _parser_of(script, monkeypatch)._option_string_actions
    assert actions["-o"] is actions["--out"]


def _rows(root: Path, *names: str) -> None:
    path = root / parity_layout.REFERENCES_FILE
    path.parent.mkdir(parents=True, exist_ok=True)
    pin = "0" * 64
    path.write_text(
        "".join(f'[{n}]\nfilm = "vault-{n}"\nsha256 = "{pin}"\n' for n in names),
        encoding="utf-8",
    )


@pytest.mark.usefixtures("data_root")
def test_a_films_name_wins_over_a_file_of_that_name_in_the_working_directory() -> None:
    Path("ctry").write_bytes(b"")
    assert cli_args.film_arg("ctry") == cli_args.Film(reference="ctry")
    assert cli_args.reference_name_arg("ctry") == "ctry"


@pytest.mark.usefixtures("data_root")
def test_a_file_that_is_no_films_name_is_a_path() -> None:
    Path("other").write_bytes(b"")
    assert cli_args.film_arg("other") == cli_args.Film(path=Path("other"))
    with pytest.raises(argparse.ArgumentTypeError, match="is a path"):
        cli_args.reference_name_arg("other")


@pytest.fixture
def data_root(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    """A data root whose ``references.toml`` pins ``ctry`` and ``intro``, with ``ctry``'s film."""
    root = tmp_path / "data"
    _rows(root, "ctry", "intro")
    film = root / "corpus" / "stisldem" / "VAULT" / "CTRY.FLM"
    film.parent.mkdir(parents=True)
    film.write_bytes(b"film")
    monkeypatch.chdir(tmp_path)
    monkeypatch.setenv(dataroot.DATA_ENV, str(root))
    dataroot.data_root.cache_clear()
    return root.resolve()


def test_a_reference_name_is_that_films_flm(data_root: Path) -> None:
    flm = data_root / "corpus" / "stisldem" / "VAULT" / "CTRY.FLM"
    assert cli_args.film_path_arg("ctry") == flm
    assert cli_args.film_path_arg("CTRY") == flm


def test_a_path_is_read_as_before_whether_or_not_it_exists(data_root: Path) -> None:
    assert cli_args.film_path_arg("corpus/x/GONE.FLM") == data_root / "corpus" / "x" / "GONE.FLM"
    assert cli_args.film_path_arg("gone.flm") == Path("gone.flm")


@pytest.mark.parametrize("value", ["nope", "intro"])
@pytest.mark.usefixtures("data_root")
def test_a_value_that_is_neither_or_has_no_film_is_refused(value: str) -> None:
    with pytest.raises(argparse.ArgumentTypeError) as refused:
        cli_args.film_path_arg(value)
    if value == "nope":
        assert "ctry, intro" in str(refused.value)
    else:
        assert "no .FLM of vault-intro" in str(refused.value)


@pytest.mark.parametrize("script", ["play", "capture_playone_reference", "capture_video"])
@pytest.mark.usefixtures("data_root")
def test_a_script_takes_a_films_name(script: str, monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(sys, "argv", [script, "--film", "ctry"])
    assert _load(script).parse_args().film.name == "CTRY.FLM"


@pytest.mark.usefixtures("data_root")
def test_an_unknown_film_exits_2_and_lists_the_names(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setattr(sys, "argv", ["play", "--film", "nope"])
    with pytest.raises(SystemExit) as stopped:
        _load("play").parse_args()
    assert stopped.value.code == 2
    assert "ctry, intro" in capsys.readouterr().err


@pytest.mark.usefixtures("data_root")
def test_composite_video_takes_a_name_only(capsys: pytest.CaptureFixture[str]) -> None:
    composite = _load("composite_video")
    assert composite.parse_args(["--film", "intro", "--out", "x.mp4"]).film == "intro"
    with pytest.raises(SystemExit) as stopped:
        composite.parse_args(["--film", "corpus/stisldem/VAULT/CTRY.FLM", "--out", "x.mp4"])
    assert stopped.value.code == 2
    assert "is a path" in capsys.readouterr().err


@pytest.mark.usefixtures("data_root")
def test_frame_keeps_the_capture_panel_for_a_name_and_drops_it_for_a_path() -> None:
    frame = _load("parity_frame")
    named = frame.parse_args(["--film", "ctry", "--ticks", "0"]).film
    assert (named.reference, named.path) == ("ctry", None)
    for flag in ("--film", "--flm"):
        given = frame.parse_args([flag, "a/b.FLM", "--ticks", "0", "--open-models"]).film
        assert (given.reference, given.path) == (None, Path("a/b.FLM"))
    with pytest.raises(SystemExit):
        frame.parse_args(["--film", "ctry", "--ticks", "0", "--open-models"])


@pytest.mark.parametrize("script", ["ab", "icount"])
def test_a_films_name_picks_its_own_film_and_archive(script: str, data_root: Path) -> None:
    module = _load(script)
    args = module._parser().parse_args(["--film", "ctry"])
    inputs = module._inputs(args, data_root)
    assert inputs["film"] == data_root / "corpus" / "stisldem" / "VAULT" / "CTRY.FLM"
    assert inputs["archive"] == data_root / "captures" / "vault-ctry" / "archives" / "CTRY.ALL"


@pytest.mark.parametrize("script", ["ab", "icount"])
def test_a_films_path_keeps_the_location_archive(script: str, data_root: Path) -> None:
    module = _load(script)
    args = module._parser().parse_args(["--film", "a/b.FLM"])
    inputs = module._inputs(args, data_root)
    assert inputs["film"] == Path("a/b.FLM")
    assert inputs["archive"].name == "LOCATION.ALL"


@pytest.mark.parametrize("script", ["ab", "icount"])
def test_an_all_given_wins_over_the_films_own(script: str, data_root: Path) -> None:
    module = _load(script)
    args = module._parser().parse_args(["--film", "ctry", "--all", "mine.ALL"])
    assert module._inputs(args, data_root)["archive"] == Path("mine.ALL")


@pytest.mark.parametrize("flag", ["--ids", "--only"])
def test_the_pose_script_reads_either_spelling(flag: str, monkeypatch: pytest.MonkeyPatch) -> None:
    for name in ("bpy", "bmesh", "mathutils", "mathutils.bvhtree"):
        stub = ModuleType(name)
        stub.Matrix = stub.Vector = stub.BVHTree = object  # type: ignore[attr-defined]
        monkeypatch.setitem(sys.modules, name, stub)
    pose = _load("pose_people", REPO_ROOT / "tools" / "bake-people" / "pose_people.py")
    args = ["--fit", flag, "0x3B02,0x3B03", "spec", "out"]
    assert pose.take_ids(args) == {0x3B02, 0x3B03}
    assert args == ["--fit", "spec", "out"]
