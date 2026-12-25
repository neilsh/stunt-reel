"""Offline tests for `python/scripts/open_compare.py` (synthetic catalogs and PNGs only)."""

from __future__ import annotations

import functools
import sys
from pathlib import Path
from typing import Any

import pytest
from PIL import Image

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import open_compare  # noqa: E402

from render_helpers import record_bands  # noqa: E402
from stunt_reel import parity_pipeline  # noqa: E402
from stunt_reel.images import BAND_HEIGHT  # noqa: E402

# The tests compare Path objects, which differ by platform (a drive-less "/f/A.FLM" resolves
# against the checkout's drive on Windows), so the Windows smoke job runs this module (#2381).
pytestmark = pytest.mark.windows

HIDDEN = "SHAPENAME"


def _catalog(
    films: list[tuple[str, str]], shapes: list[dict[str, Any]], schema: int = 2
) -> dict[str, Any]:
    return {
        "schema": schema,
        "films": [{"name": name, "path": path} for name, path in films],
        "shapes": shapes,
    }


def _seen(
    film: str,
    pixels: int,
    tick: int | None,
    box: list[int] | None,
    total: int,
    *,
    whole: bool = True,
) -> dict[str, Any]:
    return {
        "film": film,
        "peak_pixels": pixels * 10,
        "peak_tick": tick,
        "peak_tick_pixels": pixels if tick is not None else None,
        "peak_bounds": box,
        "peak_whole": whole if tick is not None else None,
        "pixel_ticks": total,
    }


def test_pick_frames_takes_the_film_with_the_largest_peak_and_its_path() -> None:
    one = _catalog(
        [("A.FLM", "/films/A.FLM")],
        [{"id": "0x0102", "name": HIDDEN, "films": [_seen("A.FLM", 10, 4, [1, 2, 3, 4], 100)]}],
    )
    two = _catalog(
        [("B.FLM", "/other/B.FLM")],
        [
            {"id": "0x0102", "name": HIDDEN, "films": [_seen("B.FLM", 30, 9, [5, 6, 7, 8], 50)]},
            {"id": "0x0103", "name": HIDDEN, "films": [_seen("B.FLM", 0, None, None, 0)]},
        ],
    )
    picks = open_compare.pick_frames([one, two], {0x0102, 0x0103})
    assert set(picks) == {0x0102}, "an id no film shows is absent"
    pick = picks[0x0102]
    assert (pick.film, pick.tick, pick.bounds, pick.pixels) == (
        open_compare._film_path("/other/B.FLM"),
        9,
        (5, 6, 7, 8),
        30,
    )
    assert pick.pixel_ticks == 150, "coverage sums over every film"


def test_pick_frames_prefers_a_whole_view_over_a_bigger_cut_off_one() -> None:
    catalog = _catalog(
        [("A.FLM", "/f/A.FLM"), ("B.FLM", "/f/B.FLM")],
        [
            {
                "id": "0x0102",
                "films": [
                    _seen("A.FLM", 900, 1, [0, 0, 9, 9], 5, whole=False),
                    _seen("B.FLM", 20, 2, [3, 3, 9, 9], 5),
                ],
            }
        ],
    )
    pick = open_compare.pick_frames([catalog], {0x0102})[0x0102]
    assert (pick.film, pick.whole) == (open_compare._film_path("/f/B.FLM"), True)


def test_pick_frames_keeps_the_first_film_on_a_tie() -> None:
    catalog = _catalog(
        [("A.FLM", "/f/A.FLM"), ("B.FLM", "/f/B.FLM")],
        [
            {
                "id": "0x0102",
                "films": [
                    _seen("A.FLM", 5, 1, [0, 0, 1, 1], 5),
                    _seen("B.FLM", 5, 2, [0, 0, 1, 1], 5),
                ],
            }
        ],
    )
    film = open_compare.pick_frames([catalog], {0x0102})[0x0102].film
    assert film == open_compare._film_path("/f/A.FLM")


def test_pick_frames_refuses_a_schema_1_catalog() -> None:
    with pytest.raises(ValueError, match="schema 1"):
        open_compare.pick_frames([_catalog([], [], schema=1)], {1})


def test_scale_box_doubles_inclusive_bounds() -> None:
    assert open_compare.scale_box((10, 20, 30, 40)) == (20, 40, 61, 81)


def _side(tmp_path: Path, film: Path, *, open_models: bool) -> list[str]:
    return open_compare.side_argv(
        Path("/bin/stuntreel"),
        film,
        [700, 300, 700],
        tmp_path / "out",
        ["--clouds"],
        open_models=open_models,
        corpus=Path("/corpus"),
        kit=Path("/kit"),
    )


def test_side_argv_uses_the_game_tree_only_without_a_sibling_all(tmp_path: Path) -> None:
    bare = tmp_path / "bare" / "CTRY.FLM"
    bare.parent.mkdir()
    bare.write_bytes(b"")
    paired = tmp_path / "paired" / "MINE.FLM"
    paired.parent.mkdir()
    paired.write_bytes(b"")
    (paired.parent / "mine.all").write_bytes(b"")

    game = _side(tmp_path, bare, open_models=False)
    assert game[game.index("--game") + 1] == str(Path("/corpus/stuntisl"))
    assert "--force-open-models" not in game
    assert "--game" not in _side(tmp_path, paired, open_models=False)

    opened = _side(tmp_path, bare, open_models=True)
    assert "--force-open-models" in opened
    assert "--game" not in opened
    for argv in (game, opened):
        assert argv[argv.index("--at-ticks") + 1] == "300,700"
        assert argv[argv.index("--width") + 1] == "640"
        assert argv[argv.index("--height") + 1] == "400"
        assert argv[argv.index("--viewport-rows") + 1] == "370"
        assert argv[argv.index("--scenery-detail") + 1] == "1"
        assert argv[argv.index("--look") + 1] == "modern"
        assert "--no-grade" in argv
        assert "--no-vignette" in argv
        assert argv[argv.index("--player") + 1] == str(Path("/kit/PLAYONE.EXE"))
        assert argv[-1] == "--clouds", "extra args go last"


def test_render_films_draws_the_page_the_catalog_names(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    asked: list[str] = []

    def run(argv: list[str], *_: object) -> tuple[int, str]:
        out = Path(argv[argv.index("--out-dir") + 1])
        out.mkdir(parents=True)
        asked.append(argv[argv.index("--at-ticks") + 1])
        for tick in asked[-1].split(","):
            (out / f"tick_{int(tick):05d}.png").write_bytes(b"")
        return 0, ""

    monkeypatch.setattr(parity_pipeline, "run_command", run)
    film = tmp_path / "A.FLM"
    film.write_bytes(b"")
    side = functools.partial(
        open_compare.side_argv,
        Path("/bin/stuntreel"),
        extra=[],
        corpus=Path("/corpus"),
        kit=Path("/kit"),
    )
    pick = open_compare.Pick(film, 7145, (0, 0, 1, 1), 4, True, 0)

    panels = open_compare.render_films({0x1100: pick}, tmp_path / "work", side)

    assert asked == ["7146", "7146"], "--at-ticks T draws the scene one tick behind"
    assert [p.name for p in panels[(film, 7145)]] == ["tick_07146.png"] * 2


def test_side_argv_passes_the_pack_order_only_to_the_open_side(tmp_path: Path) -> None:
    film = tmp_path / "bare" / "CTRY.FLM"
    film.parent.mkdir()
    film.write_bytes(b"")
    game = open_compare.side_argv(
        Path("/bin/stuntreel"),
        film,
        [700],
        tmp_path / "out",
        ["--clouds"],
        open_models=False,
        corpus=Path("/corpus"),
        kit=Path("/kit"),
        packs="kenney,generated",
    )
    opened = open_compare.side_argv(
        Path("/bin/stuntreel"),
        film,
        [700],
        tmp_path / "out",
        ["--clouds"],
        open_models=True,
        corpus=Path("/corpus"),
        kit=Path("/kit"),
        packs="kenney,generated",
    )

    assert "--packs" not in game
    at = opened.index("--packs")
    assert opened[at : at + 2] == ["--packs", "kenney,generated"]
    assert at < opened.index("--clouds")


def test_parse_args_reads_the_pack_order() -> None:
    args = open_compare.parse_args(["--ids", "0x1", "--packs", "generated"])

    assert args.packs == "generated"
    assert open_compare.parse_args(["--ids", "0x1"]).packs is None


def test_draw_group_sheet_boxes_both_panels(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    named = record_bands(monkeypatch, open_compare)
    rows = []
    for n in range(2):
        game, opened = tmp_path / f"g{n}.png", tmp_path / f"o{n}.png"
        Image.new("RGB", (640, 400), (10, 20, 30)).save(game)
        Image.new("RGB", (640, 400), (40, 50, 60)).save(opened)
        rows.append((game, opened, (20, 40, 61, 81), f"0x0102  A.FLM tick {n}  pixels 3"))
    out = tmp_path / "sheet" / "group.png"
    open_compare.draw_group_sheet(rows, out)
    with Image.open(out) as sheet:
        assert sheet.size == (1284, BAND_HEIGHT + 2 * (400 + open_compare.LABEL))
        top = BAND_HEIGHT + open_compare.LABEL
        assert sheet.getpixel((20, top + 60)) == open_compare.BOX
        assert sheet.getpixel((640 + open_compare.GAP + 20, top + 60)) == open_compare.BOX
        assert sheet.getpixel((300, top + 300)) == (10, 20, 30)
    assert named == [["original game", "ours"]]


def test_labels_hold_no_catalog_name() -> None:
    pick = open_compare.Pick(Path("/f/CTRY.FLM"), 12, (0, 0, 1, 1), 7, True, 70)
    text = open_compare.label(0x0102, pick)
    assert text == "0x0102  CTRY.FLM tick 12  pixels 7"
    assert HIDDEN not in text
    cut = open_compare.Pick(Path("/f/CTRY.FLM"), 12, (0, 0, 1, 1), 7, False, 70)
    assert open_compare.label(0x0102, cut).endswith("(cut off)")


def test_group_ids_reads_the_group_files(tmp_path: Path) -> None:
    props = tmp_path / "props"
    props.mkdir()
    (props / "alpha.toml").write_text(
        '[[prop]]\nid = 0x0102\ngenerator = "box"\n', encoding="utf-8"
    )
    (props / "beta.toml").write_text('[[prop]]\nid = 0x0203\ngenerator = "box"\n', encoding="utf-8")
    assert open_compare.group_ids(tmp_path, ["alpha"]) == {"alpha": {0x0102}}
    with pytest.raises(ValueError, match="gamma"):
        open_compare.group_ids(tmp_path, ["gamma"])


def test_main_stops_on_a_schema_1_catalog(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    catalog = tmp_path / "catalog"
    catalog.mkdir()
    (catalog / "shapes.json").write_text(
        '{"schema": 1, "films": [], "shapes": []}', encoding="utf-8"
    )
    code = open_compare.main(
        ["--ids", "0x0102", "--catalog", str(catalog), "--data-root", str(tmp_path)]
    )
    assert code == 2
    assert "mise run shape-catalog" in capsys.readouterr().err
