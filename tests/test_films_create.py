"""Tests for ``films_create.py``: the ``films_create`` column of ``shapes.csv``."""

from pathlib import Path

import films_create
import pytest
import shape_tables

ROOT = Path(__file__).resolve().parents[1]

CATALOGUE = (
    'id,title,shapes,custom\na,"One, again",0x0101 0x0102 0x0101,0\nb,Two,0x0101,1\nc,Unread,,0\n'
)

SHAPES = "id,res,films_actor_inside,tris,near\r\n0x0102,GAME,19,74,0\r\n0x0101,GAME,,0,640\r\n0x0105,GAME,,,0\r\n"


def test_a_film_counts_once_per_id_and_films_add_up() -> None:
    assert films_create.counts(CATALOGUE) == {0x0101: 2, 0x0102: 1}


def test_a_catalogue_without_the_shapes_column_is_an_error() -> None:
    with pytest.raises(ValueError, match="shapes"):
        films_create.counts("id,title\na,One\n")


def test_the_column_goes_before_tris_and_only_it_is_added() -> None:
    out = films_create.with_films_create(SHAPES, {0x0101: 2, 0x0102: 1})
    assert out == (
        "id,res,films_actor_inside,films_create,tris,near\r\n"
        "0x0102,GAME,19,1,74,0\r\n"
        "0x0101,GAME,,2,0,640\r\n"
        "0x0105,GAME,,0,,0\r\n"
    )
    assert films_create.with_films_create(out, {0x0101: 2, 0x0102: 1}) == out


def test_an_existing_column_is_rewritten_in_place() -> None:
    text = "id,films_create,tris,near\n0x0101,9,12,3\n\n0x0102,9,,\n"
    assert films_create.with_films_create(text, {0x0102: 4}) == (
        "id,films_create,tris,near\n0x0101,0,12,3\n\n0x0102,4,,\n"
    )


def test_a_wrong_field_count_is_an_error() -> None:
    with pytest.raises(ValueError, match="0x0101 has 2 columns"):
        films_create.with_films_create("id,tris,near\n0x0101,1\n", {})


def _files(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> tuple[Path, Path]:
    catalogue, shapes = tmp_path / "catalogue.csv", tmp_path / "shapes.csv"
    shapes.write_bytes(SHAPES.encode())
    monkeypatch.setattr(films_create, "CATALOGUE", catalogue)
    monkeypatch.setattr(films_create, "SHAPES", shapes)
    return catalogue, shapes


def test_main_writes_once_and_check_reports_a_difference(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    catalogue, shapes = _files(tmp_path, monkeypatch)
    catalogue.write_text(CATALOGUE)
    assert shape_tables.main(["created", "--check"]) == 1
    assert shapes.read_bytes() == SHAPES.encode()
    assert shape_tables.main(["created"]) == 0
    written = shapes.read_bytes()
    assert b"films_create,tris,near\r\n" in written
    assert shape_tables.main(["created"]) == 0
    assert shape_tables.main(["created", "--check"]) == 0
    assert shapes.read_bytes() == written


def test_a_missing_catalogue_exits_2_and_leaves_the_table(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    _, shapes = _files(tmp_path, monkeypatch)
    assert shape_tables.main(["created"]) == 2
    assert shapes.read_bytes() == SHAPES.encode()
    assert "films-create" in capsys.readouterr().err


def test_the_committed_column_is_a_recount_of_the_committed_catalogue() -> None:
    catalogue = films_create.CATALOGUE.read_text(encoding="utf-8")
    text = (ROOT / "data/open/shapes.csv").read_bytes().decode()
    assert films_create.with_films_create(text, films_create.counts(catalogue)) == text, (
        "data/open/shapes.csv is stale: run mise run shape:tables -- created"
    )
