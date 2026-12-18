"""Offline tests for `python/scripts/blind_sheet.py` (tiny TOML fixtures, no renderers)."""

from __future__ import annotations

import re
import sys
from pathlib import Path

import pytest
from PIL import Image, ImageDraw

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import blind_sheet  # noqa: E402
import prop_sheet  # noqa: E402

from stunt_reel import parity_pipeline  # noqa: E402

PICKS_TOML = """\
[[asset]]
id = 0x1100
models = ["kenney/Car Kit/Models/GLB format/police.glb"]

[[asset]]
id = 0x1101
models = ["kenney/Nature Kit/Models/GLTF format/tree_oak.glb"]

[[district]]
grid = 0
lots = 4
width = 9
height = [6, 18]
models = ["kenney/city/district.glb"]
"""

KENNEY_TOML = """\
[[asset]]
ids = [0x1102, 0x1103]
models = ["kenney/Car Kit/Models/GLB format/sedan.glb", "kenney/Car Kit/Models/GLB format/van.glb"]

[[asset]]
ids = [0x1110, 0x1111]
models = ["kenney/city/building-a.glb"]

[[asset]]
id = 0x1120
models = ["kenney/Train Kit/Models/GLB format/train-a.glb"]
"""

PROPS_TOML = """\
[[prop]]
id = 0x1100
min = [0.0, 0.0, 0.0]
max = [1.0, 1.0, 1.0]
class = "car"
solid = false
pass_through = false
flat = false
sprite = false

[[prop]]
id = 0x1101
min = [0.0, 0.0, 0.0]
max = [1.0, 1.0, 1.0]
class = "other"
solid = false
pass_through = false
flat = false
sprite = false

[[prop]]
id = 0x1102
min = [0.0, 0.0, 0.0]
max = [1.0, 1.0, 1.0]
class = "car"
solid = false
pass_through = false
flat = false
sprite = false

[[prop]]
id = 0x1103
min = [0.0, 0.0, 0.0]
max = [1.0, 1.0, 1.0]
class = "car"
solid = false
pass_through = false
flat = false
sprite = false

[[prop]]
id = 0x1110
min = [0.0, 0.0, 0.0]
max = [1.0, 1.0, 1.0]
class = "building"
solid = false
pass_through = false
flat = false
sprite = false

[[prop]]
id = 0x1111
min = [0.0, 0.0, 0.0]
max = [1.0, 1.0, 1.0]
class = "building"
solid = false
pass_through = false
flat = false
sprite = false

[[prop]]
id = 0x1120
min = [0.0, 0.0, 0.0]
max = [1.0, 1.0, 1.0]
class = "train"
solid = false
pass_through = false
flat = false
sprite = false
generator = "vehicle:locomotive:olive"

[[prop]]
id = 0x1130
min = [0.0, 0.0, 0.0]
max = [1.0, 1.0, 1.0]
class = "other"
solid = false
pass_through = false
flat = false
sprite = false
plane = "jet"

[[prop]]
id = 0x1140
min = [0.0, 0.0, 0.0]
max = [1.0, 1.0, 1.0]
class = "other"
solid = false
pass_through = false
flat = false
sprite = false
"""


def _fixture(tmp_path: Path) -> tuple[Path, Path, Path]:
    """The pack folder, the open model folder holding the props and a stand-in archive file."""
    packs = tmp_path / "packs"
    packs.mkdir()
    (packs / "picks.toml").write_text(PICKS_TOML, encoding="utf-8")
    (packs / "kenney.toml").write_text(KENNEY_TOML, encoding="utf-8")
    (packs / "sand3d.toml").write_text("", encoding="utf-8")
    (packs / "stunt-gen").mkdir()
    (packs / "stunt-gen" / "pack.toml").write_text(
        "[pack]\nkeep_orientation = true\n", encoding="utf-8"
    )
    (packs / "people.toml").write_text("", encoding="utf-8")
    (tmp_path / "props.toml").write_text(PROPS_TOML, encoding="utf-8")
    props = tmp_path
    archive = tmp_path / "SUPERSET.ALL"
    archive.write_bytes(b"")
    return packs, props, archive


def _fake_render(
    cells: list[prop_sheet.Cell],
    archive: Path,
    work: Path,
    *,
    views: str,
    tile: int | None,
    packs: list[str] | None = None,
) -> list[prop_sheet.RenderedCell]:
    """Stand in for the renderer: a tiny stand-in and original PNG for every cell."""
    del archive, packs, views, tile
    work.mkdir(parents=True, exist_ok=True)
    rendered = []
    for cell in cells:
        standin = work / f"{cell.hex_id}-stand-in.png"
        original = work / f"{cell.hex_id}-original.png"
        Image.new("RGB", (12, 8), (200, 0, 0)).save(standin)
        Image.new("RGB", (12, 8), (0, 0, 200)).save(original)
        rendered.append(prop_sheet.RenderedCell(cell, standin, original))
    return rendered


def _draw_argv(packs: Path, props: Path, archive: Path, out_dir: Path) -> list[str]:
    """A ``draw`` command line that uses the fixture instead of the checkout's data."""
    return [
        "draw",
        "--no-build",
        "--packs-dir",
        str(packs),
        "--props",
        str(props),
        "--archive",
        str(archive),
        "--out-dir",
        str(out_dir),
    ]


def _key(*rows: tuple[int, int]) -> list[dict[str, str]]:
    """Key rows pairing a sheet row number with a prop id."""
    return [
        {
            "row": str(row),
            "sheet": "1",
            "id": f"0x{prop_id:04X}",
            "group": "group",
            "family": "family",
            "source": "source",
            "model": f"model-{prop_id:04X}.glb",
        }
        for row, prop_id in rows
    ]


def _grade(row: str, verdict: str, game: str = "game", ours: str = "ours") -> dict[str, str]:
    """One grade row."""
    return {"row": row, "verdict": verdict, "game": game, "ours": ours}


def _offline(monkeypatch: pytest.MonkeyPatch) -> None:
    """Fail any attempt to build or run a renderer."""
    monkeypatch.setattr(
        parity_pipeline,
        "run_command",
        lambda *_args, **_kwargs: pytest.fail("the test must not run a renderer"),
    )
    monkeypatch.setattr(
        parity_pipeline,
        "build_release",
        lambda: pytest.fail("--no-build must not build"),
    )


def test_shuffle_cells_is_stable_for_a_seed_and_differs_for_another() -> None:
    cells: list[blind_sheet.Cell] = [
        prop_sheet.Cell(0x1100 + index, "car", "picks", f"model-{index}.glb") for index in range(8)
    ]
    original = list(cells)

    first = blind_sheet.shuffle_cells(cells, 5)

    assert cells == original
    assert blind_sheet.shuffle_cells(cells, 5) == first
    assert blind_sheet.shuffle_cells(cells, 6) != first


def test_row_label_pads_to_the_width() -> None:
    assert blind_sheet.row_label(1, 2) == "row 01"
    assert blind_sheet.row_label(10, 2) == "row 10"
    assert blind_sheet.row_label(1, 3) == "row 001"


def test_main_draw_writes_sheets_and_the_key_without_a_renderer(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    packs, props, archive = _fixture(tmp_path)
    out_dir = tmp_path / "blind"
    monkeypatch.setattr(prop_sheet, "render_cells", _fake_render)
    _offline(monkeypatch)

    code = blind_sheet.main(
        [*_draw_argv(packs, props, archive, out_dir), "--rows", "2", "--seed", "5"]
    )

    assert code == 0
    sheets = sorted(path.name for path in out_dir.glob("blind-*.png"))
    assert sheets == [f"blind-{number:02d}.png" for number in range(1, 6)]
    labelled = sorted(path.name for path in (out_dir / "labelled").glob("blind-*.png"))
    assert labelled == sheets
    key_path = out_dir / "key.csv"
    assert key_path.read_text(encoding="utf-8").splitlines()[0] == "# seed 5"
    key = blind_sheet.read_key(key_path)
    assert len(key) == 9
    assert len({row["id"] for row in key}) == 9
    assert [int(row["row"]) for row in key] == list(range(1, 10))
    assert [int(row["sheet"]) for row in key] == [1, 1, 2, 2, 3, 3, 4, 4, 5]
    assert not (out_dir / "work").exists()


def test_draw_labels_the_sheets_only_by_row_number(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    packs, props, archive = _fixture(tmp_path)
    out_dir = tmp_path / "blind"
    texts: list[str] = []

    def record_text(
        _self: object, _xy: tuple[int, int], text: str, *_args: object, **_kwargs: object
    ) -> None:
        texts.append(text)

    monkeypatch.setattr(prop_sheet, "render_cells", _fake_render)
    monkeypatch.setattr(blind_sheet, "draw_labelled", lambda *_args: [out_dir / "labelled" / "x"])
    monkeypatch.setattr(ImageDraw.ImageDraw, "text", record_text)
    _offline(monkeypatch)

    code = blind_sheet.main([*_draw_argv(packs, props, archive, out_dir), "--seed", "5"])

    assert code == 0
    assert texts
    assert all(
        text in {"stand-in model", "original shape", "no render"}
        or re.fullmatch(r"row \d{2,}", text)
        for text in texts
    )
    assert any(text.startswith("row ") for text in texts)


def test_join_writes_the_counts_and_only_the_non_ok_rows() -> None:
    key = _key((1, 0x1100), (2, 0x1101), (3, 0x1102), (4, 0x1103), (5, 0x1104))
    key[1]["model"] = "model|1101.glb"
    grades = [
        _grade("1", "ok"),
        _grade("2", "wrong-look", "wrong", "ok"),
        _grade("3", "unsure"),
        _grade("4", "too-close"),
        _grade("5", "same-lettering"),
    ]

    report = blind_sheet.join(key, grades)

    lines = report.splitlines()
    assert (
        lines[0]
        == "5 rows: 1 ok, 1 wrong-look, 0 wrong-kind, 1 too-close, 1 same-lettering, 1 unsure"
    )
    assert lines[1] == ""
    assert lines[2] == "| id | verdict | game | ours | model |"
    assert lines[3] == "|---|---|---|---|---|"
    assert "| 0x1101 | wrong-look | wrong | ok | model\\|1101.glb |" in report
    assert "| 0x1100 |" not in report
    assert "0x1102" in report
    assert "| 0x1103 | too-close |" in report
    assert "| 0x1104 | same-lettering |" in report


def test_join_all_rows_keeps_an_ok_row_and_all_ok_has_no_table() -> None:
    key = _key((1, 0x1100))
    grades = [_grade("1", "ok")]

    assert "| 0x1100 | ok | game | ours | model-1100.glb |" in blind_sheet.join(
        key, grades, all_rows=True
    )
    report = blind_sheet.join(key, grades)
    assert report.splitlines()[-1] == "No rows other than ok."
    assert "| id |" not in report


def test_read_grades_accepts_a_fence_and_normalises_a_padded_row() -> None:
    text = "```csv\nrow,verdict,game,ours\n07,ok,game,ours\n```\n"

    grades = blind_sheet.read_grades(text)

    assert grades == [_grade("07", "ok")]
    assert blind_sheet.join(_key((7, 0x1100)), grades).startswith("1 rows: 1 ok, 0")
    with pytest.raises(ValueError, match="header"):
        blind_sheet.read_grades("row,verdict\n1,ok\n")


def test_join_collects_every_error() -> None:
    key = _key((1, 0x1100), (2, 0x1101), (3, 0x1102))
    grades = [
        _grade("2", "ok"),
        _grade("2", "ok"),
        _grade("9", "ok"),
        _grade("3", "amazing"),
    ]

    with pytest.raises(ValueError, match="graded twice") as excinfo:
        blind_sheet.join(key, grades)

    message = str(excinfo.value)
    assert "row 2 graded twice" in message
    assert "row 9 not in the key" in message
    assert "row 3: unknown verdict 'amazing'" in message
    assert "row 1 not graded" in message
    assert len(message.splitlines()) == 4


def test_join_rejects_a_non_integer_row() -> None:
    with pytest.raises(ValueError, match="not an integer"):
        blind_sheet.join(_key((1, 0x1100)), [_grade("x", "ok")])


def test_main_join_returns_one_for_bad_grades_and_zero_for_good(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    key_path = tmp_path / "key.csv"
    cell: blind_sheet.Cell = prop_sheet.Cell(0x1100, "car", "picks", "model.glb")
    blind_sheet.write_key(key_path, 5, [(1, 1, cell)], {0x1100: "group"})
    good = tmp_path / "good.csv"
    good.write_text("row,verdict,game,ours\n1,ok,ok,ok\n", encoding="utf-8")
    bad = tmp_path / "bad.csv"
    bad.write_text("row,verdict,game,ours\n2,ok,ok,ok\n", encoding="utf-8")

    assert blind_sheet.main(["join", str(key_path), str(good)]) == 0
    assert blind_sheet.main(["join", str(key_path), str(bad)]) == 1
    assert "row 1 not graded" in capsys.readouterr().err


def test_main_join_a_missing_file_exits_two(tmp_path: Path) -> None:
    assert (
        blind_sheet.main(["join", str(tmp_path / "missing-key.csv"), str(tmp_path / "x.csv")]) == 2
    )


def test_parse_args_requires_at_least_one_row() -> None:
    with pytest.raises(SystemExit):
        blind_sheet.parse_args(["draw", "--rows", "0"])


def test_draw_blind_numbers_rows_across_sheets(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    rendered: list[blind_sheet.RenderedCell] = [
        prop_sheet.RenderedCell(
            prop_sheet.Cell(0x1100 + index, "car", "picks", f"model-{index}.glb"), None, None
        )
        for index in range(5)
    ]
    calls: list[tuple[str, list[str]]] = []

    def fake_draw(
        _chunk: list[blind_sheet.RenderedCell],
        path: Path,
        labels: list[str] | None = None,
    ) -> None:
        assert labels is not None
        calls.append((path.name, labels))

    monkeypatch.setattr(prop_sheet, "draw_sheet", fake_draw)

    sheets = blind_sheet.draw_blind(rendered, tmp_path, 2)

    assert [name for name, _ in calls] == ["blind-01.png", "blind-02.png", "blind-03.png"]
    assert [labels for _, labels in calls] == [
        ["row 01", "row 02"],
        ["row 03", "row 04"],
        ["row 05"],
    ]
    assert [(row, sheet) for _, rows in sheets for row, sheet, _ in rows] == [
        (1, 1),
        (2, 1),
        (3, 2),
        (4, 2),
        (5, 3),
    ]


def test_strip_captions_crops_the_id_strip_off_each_render(tmp_path: Path) -> None:
    standin = tmp_path / "stand-in.png"
    original = tmp_path / "original.png"
    for png in (standin, original):
        image = Image.new("RGB", (30, 40), (200, 0, 0))
        image.paste((255, 255, 255), (0, 40 - blind_sheet.CAPTION_STRIP, 30, 40))
        image.save(png)
    cell = prop_sheet.Cell(0x1100, "car", "picks", "model.glb")
    blind_sheet.strip_captions([prop_sheet.RenderedCell(cell, standin, original)])
    for png in (standin, original):
        with Image.open(png) as image:
            assert image.size == (30, 40 - blind_sheet.CAPTION_STRIP)
            assert image.convert("RGB").getcolors() == [(30 * 26, (200, 0, 0))]


def test_join_names_a_grade_line_with_too_few_columns() -> None:
    grades = blind_sheet.read_grades("row,verdict,game,ours\n1,ok\n")
    with pytest.raises(ValueError, match="row 1: fewer than 4 columns"):
        blind_sheet.join(_key((1, 0x1100)), grades)


def test_draw_labelled_names_each_row_and_its_id(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    cells = [prop_sheet.Cell(0x1100 + n, "car", "picks", "m.glb") for n in range(3)]
    rendered: list[blind_sheet.RenderedCell] = [
        prop_sheet.RenderedCell(cell, None, None) for cell in cells
    ]
    sheets = blind_sheet.draw_blind(rendered, tmp_path, 2)
    calls: list[tuple[str, list[str]]] = []

    def record(_rendered: object, out: Path, labels: list[str]) -> None:
        calls.append((out.name, labels))

    monkeypatch.setattr(prop_sheet, "draw_sheet", record)
    paths = blind_sheet.draw_labelled(rendered, sheets, tmp_path / "labelled")
    assert [path.name for path in paths] == ["blind-01.png", "blind-02.png"]
    assert calls == [
        ("blind-01.png", ["row 01  0x1100", "row 02  0x1101"]),
        ("blind-02.png", ["row 03  0x1102"]),
    ]
