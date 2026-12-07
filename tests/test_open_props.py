"""Each ``data/open/props/`` row is in the group file ``group_of`` names, and each file stays small."""

import re
import tomllib
from pathlib import Path

import pytest

from stunt_reel import open_props

ROOT = Path(__file__).resolve().parents[1]
OPEN = ROOT / "data" / "open"
FILES = sorted((OPEN / "props").glob("*.toml"))


def test_every_group_has_its_file() -> None:
    assert {path.stem for path in FILES} == set(open_props.GROUPS)


@pytest.mark.parametrize("path", FILES, ids=lambda path: path.name)
def test_a_group_file_is_small_named_and_in_id_order(path: Path) -> None:
    data = tomllib.loads(path.read_text(encoding="utf-8"))
    assert data.get("group") == path.stem
    ids = [row["id"] for row in data["prop"]]
    assert ids == sorted(set(ids)), f"{path.name}: ids out of order or repeated"
    size = path.stat().st_size
    assert size <= open_props.MAX_FILE_BYTES, (
        f"{path.name} is {size} bytes: split it by kind into {path.stem}-<kind>.toml"
    )


def test_every_row_is_in_its_group_file() -> None:
    shapes = open_props.read_shapes(OPEN)
    misplaced = [
        f"{row['id']:#06x} is in {path.name}, belongs in {group}.toml"
        for path, row in open_props.read_rows(OPEN)
        if (group := open_props.group_of(row, shapes.get(row["id"]))) != path.stem
    ]
    assert not misplaced, "\n".join(misplaced)


def test_a_row_leaves_out_its_defaults() -> None:
    written = [
        f"{row['id']:#06x} {key}"
        for _, row in open_props.read_rows(OPEN)
        for key, default in (
            ("class", "other"),
            ("solid", False),
            ("pass_through", False),
            ("flat", False),
            ("sprite", False),
        )
        if row.get(key) is not None and row.get(key) == default
    ]
    assert not written, "rows restating a default:\n" + "\n".join(written)


def test_every_plane_row_has_its_box_in_the_planes_file() -> None:
    planes = tomllib.loads((OPEN / "planes.toml").read_text(encoding="utf-8"))["plane"]
    boxes = tomllib.loads((OPEN / "props" / "planes.toml").read_text(encoding="utf-8"))["prop"]
    assert {p["id"] for p in planes} <= {b["id"] for b in boxes}


def test_both_layouts_at_once_are_refused(tmp_path: Path) -> None:
    (tmp_path / "props").mkdir()
    (tmp_path / "props.toml").write_text("", encoding="utf-8")
    with pytest.raises(ValueError, match=re.escape("both props/ and props.toml")):
        open_props.read_rows(tmp_path)


def test_an_id_in_two_files_is_refused(tmp_path: Path) -> None:
    folder = tmp_path / "props"
    folder.mkdir()
    row = "[[prop]]\nid = 0x0101\nmin = [0, 0, 0]\nmax = [1, 1, 1]\n"
    for name in ("a", "b"):
        (folder / f"{name}.toml").write_text(f'group = "{name}"\n{row}', encoding="utf-8")
    with pytest.raises(ValueError, match=re.escape("0x0101 is in both a.toml and b.toml")):
        open_props.read_rows(tmp_path)
