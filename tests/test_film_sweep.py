"""Offline tests for `python/scripts/film_sweep.py` (no renders)."""

from __future__ import annotations

import csv
import sys
from pathlib import Path

from PIL import Image

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import film_sweep  # noqa: E402


def row(id_: str, **cells: str) -> dict[str, str]:
    base = {
        "id": id_,
        "names": f"FLMOnly/{id_}.FLM;NewPLAY/Vault/{id_}.FLM",
        "source": "community",
        "ticks": "100",
        "shapes": "0x0201",
        "custom": "0",
    }
    return base | cells


def test_only_readable_stock_only_community_films_with_actors_are_swept() -> None:
    rows = [
        row("a"),
        row("b", source="disney"),
        row("c", custom="2"),
        row("d", ticks=""),
        row("e", shapes=""),
    ]
    assert film_sweep.sweep_films(rows) == [film_sweep.Film("a", "FLMOnly/a.FLM", 50)]


def test_the_render_draws_the_middle_tick_on_open_models(tmp_path: Path) -> None:
    film = film_sweep.Film("a", "FLMOnly/a.FLM", 50)
    argv = film_sweep.render_argv(
        Path("/bin/stuntreel"), tmp_path / "a.FLM", film, tmp_path, tmp_path / "a.png"
    )
    assert "--force-open-models" in argv
    assert argv[argv.index("--tick-range") + 1] == "50..=50"


def test_last_error_prefers_an_error_line_and_is_csv_safe() -> None:
    output = 'loading\n[stuntreel error] bad, "shape"\ndone\n'
    assert film_sweep.last_error(output) == "[stuntreel error] bad; 'shape'"
    assert film_sweep.last_error("") == "no output"


def _written(path: Path) -> list[tuple[str, str, str]]:
    with path.open(newline="", encoding="utf-8") as f:
        return [(r["id"], r["commit"], r["status"]) for r in csv.DictReader(f)]


def test_write_loads_keeps_rows_it_did_not_sweep_only_when_asked(tmp_path: Path) -> None:
    path = tmp_path / "loads.csv"
    first = film_sweep.Load(film_sweep.Film("b", "B.FLM", 1), True, 2.0, "600.0", "")
    film_sweep.write_loads(path, [first], "abc", keep=False)
    again = film_sweep.Load(film_sweep.Film("a", "A.FLM", 1), False, 1.5, "", "exit 1: boom")
    film_sweep.write_loads(path, [again], "def", keep=True)
    assert _written(path) == [("a", "def", "fails"), ("b", "abc", "ok")]
    film_sweep.write_loads(path, [again], "ghi", keep=False)
    assert _written(path) == [("a", "ghi", "fails")]


def test_sheets_hold_a_tile_per_film(tmp_path: Path) -> None:
    stills = tmp_path / "stills"
    stills.mkdir()
    Image.new("RGB", film_sweep.TILE, "blue").save(stills / "a.png")
    loads = [
        film_sweep.Load(film_sweep.Film("a", "A.FLM", 1), True, 1.0, "", ""),
        film_sweep.Load(film_sweep.Film("b", "B.FLM", 1), False, 1.0, "", "exit 1: boom"),
    ]
    sheets = film_sweep.draw_sheets(loads, stills, tmp_path)
    assert [sheet.name for sheet in sheets] == ["sheet-01.png"]
    with Image.open(sheets[0]) as sheet:
        across, down = film_sweep.SHEET_GRID
        assert sheet.size == (
            across * film_sweep.TILE[0],
            down * (film_sweep.TILE[1] + film_sweep.CAPTION),
        )
        assert sheet.getpixel((10, film_sweep.CAPTION + 10)) == (0, 0, 255)
