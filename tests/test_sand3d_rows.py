"""Tests for ``python/scripts/sand3d_rows.py``: listing a family's ids and scaffolding its rows."""

import sys
from pathlib import Path

lazy import pytest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python/scripts"))
import sand3d_rows  # noqa: E402 - a script, beside the tests' path

FAMILIES = {
    "car": ("vehicle:sports", "vehicle:van", "vehicle:pickup", "vehicle:limo", "vehicle:sedan"),
}
TEMPLATE = """\
import sand3d as s3d


def car(L, W, H, *, budget, seed=0, style="sedan", body="#7a7a7a", roof=True, scale=1.5):
    return s3d.box("b", w=W, d=L, h=H)
"""
PROPS = """\
[[prop]]
id = 0x0002
generator = "vehicle:van:olive"

[[prop]]
id = 0x0003
generator = "vehicle:sports"

[[prop]]
id = 0x0004
generator = "vehicle:vanity"

[[prop]]
id = 0x0005
generator = "vehicle:sedan:x"
"""
SHAPES = """\
id,tris,near
0x0002,10,0
0x0003,12,0
0x0004,5,0
0x0005,,0
"""
EXPECTED = (
    "# The car family's rows: templates/car.py draws each id "
    "(docs/howto/write-a-sand3d-family-template.md).\n"
    "# `mise run sand3d-rows -- --family car` scaffolds a row per id; "
    "fill its params from the shape's sheet.\n"
    "\n"
    "[[row]]\n"
    "id = 0x0002\n"
    'program = "templates/car.py"\n'
    'entry = "car"\n'
    'params = { seed = 2, style = "sedan", body = "#7a7a7a", '
    "roof = true, scale = 1.5 }\n"
    "\n"
    "[[row]]\n"
    "id = 0x0003\n"
    'program = "templates/car.py"\n'
    'entry = "car"\n'
    'params = { seed = 3, style = "sedan", body = "#7a7a7a", '
    "roof = true, scale = 1.5 }\n"
)


def _fixture(tmp_path: Path) -> tuple[Path, Path]:
    """A pack with one row and the car template, and an open folder with four vehicle props."""
    pack = tmp_path / "pack"
    (pack / "templates").mkdir(parents=True)
    (pack / "rows.toml").write_text(
        '[[row]]\nid = 0x0001\nprogram = "oneoffs/a.py"\nentry = "a"\n',
        encoding="utf-8",
    )
    (pack / "templates/car.py").write_text(TEMPLATE, encoding="utf-8")
    open_dir = tmp_path / "open"
    (open_dir / "props").mkdir(parents=True)
    (open_dir / "props/a.toml").write_text(PROPS, encoding="utf-8")
    (open_dir / "shapes.csv").write_text(SHAPES, encoding="utf-8")
    return pack, open_dir


def _use(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    """The fixture's pack, with the script pointed at its pack, open folder and family table."""
    pack, open_dir = _fixture(tmp_path)
    monkeypatch.setattr(sand3d_rows, "PACK", pack)
    monkeypatch.setattr(sand3d_rows, "OPEN", open_dir)
    monkeypatch.setattr(sand3d_rows, "FAMILIES", FAMILIES)
    return pack


def test_list_prints_the_measured_ids_and_writes_nothing(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """--list prints the family's measured ids and leaves the pack alone."""
    pack = _use(tmp_path, monkeypatch)
    before = {path: path.read_bytes() for path in pack.rglob("*") if path.is_file()}

    assert sand3d_rows.main(["--family", "car", "--list"]) == 0

    out, err = capsys.readouterr()
    assert out == "0x0002,0x0003\n"
    assert "0x0005: no tris in data/open/shapes.csv; left out" in err
    assert {path: path.read_bytes() for path in pack.rglob("*") if path.is_file()} == before
    assert not (pack / "rows").exists()


def test_scaffolding_writes_a_row_per_id_with_the_template_defaults(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """Scaffolding writes the header and one row per measured id, seed first then the defaults."""
    pack = _use(tmp_path, monkeypatch)

    assert sand3d_rows.main(["--family", "car"]) == 0

    assert (pack / "rows/car.toml").read_text(encoding="utf-8") == EXPECTED
    out, _ = capsys.readouterr()
    assert out == "sand3d-rows: 2 rows added to rows/car.toml\n"


def test_a_rerun_and_an_existing_id_add_nothing(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """A rerun and an id rows.toml already gives report it and leave the rows file unchanged."""
    pack = _use(tmp_path, monkeypatch)
    assert sand3d_rows.main(["--family", "car"]) == 0
    rows = pack / "rows/car.toml"
    before = rows.read_bytes()
    capsys.readouterr()

    assert sand3d_rows.main(["--family", "car"]) == 0
    out, err = capsys.readouterr()
    assert rows.read_bytes() == before
    assert "0x0002: already has a row" in err
    assert "0x0003: already has a row" in err
    assert out == "sand3d-rows: 0 rows added to rows/car.toml\n"

    assert sand3d_rows.main(["--family", "car", "--ids", "0x0001"]) == 0
    _, err = capsys.readouterr()
    assert rows.read_bytes() == before
    assert "0x0001: already has a row" in err


def test_an_unknown_family_exits_one(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """An unknown family exits 1, naming the families there are."""
    _use(tmp_path, monkeypatch)

    assert sand3d_rows.main(["--family", "boat", "--list"]) == 1

    assert capsys.readouterr().err == "sand3d-rows: no family boat; the families are car\n"
