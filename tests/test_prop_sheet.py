"""Offline tests for `python/scripts/prop_sheet.py` (tiny TOML fixtures, no renderers)."""

from __future__ import annotations

import sys
from pathlib import Path

import pytest
from PIL import Image

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import prop_sheet  # noqa: E402

from stunt_reel import parity_pipeline  # noqa: E402

ASSETS_TOML = """\
[[asset]]
id = 0x1100
models = ["kenney/Car Kit/Models/GLB format/police.glb"]

[[asset]]
id = 0x1101
models = ["kenney/Nature Kit/Models/GLTF format/tree_oak.glb"]

[[asset]]
class = "car"
models = ["kenney/Car Kit/Models/GLB format/sedan.glb", "kenney/Car Kit/Models/GLB format/van.glb"]

[[asset]]
class = "building"
models = ["kenney/city/building-a.glb"]

[[asset]]
class = "train"
models = ["kenney/Train Kit/Models/GLB format/train-a.glb"]

[[district]]
grid = 0
lots = 4
width = 9
height = [6, 18]
models = ["kenney/city/district.glb"]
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

EXPECTED_LABELS = [
    "0x1100 | kenney/Car Kit/Models/GLB format/police.glb | car | id",
    "0x1101 | kenney/Nature Kit/Models/GLTF format/tree_oak.glb | other | id",
    "0x1102 | kenney/Car Kit/Models/GLB format/sedan.glb | car | class:car",
    "0x1103 | kenney/Car Kit/Models/GLB format/van.glb | car | class:car",
    "0x1110 | kenney/city/building-a.glb | building | class:building",
    "0x1111 | kenney/city/building-a.glb | building | class:building",
    "0x1120 | vehicle:locomotive:olive | train | generator:vehicle:locomotive:olive",
    "0x1130 | jet | other | plane:jet",
    "0x1140 | box | other | box",
]


def _fixture(tmp_path: Path) -> tuple[Path, Path, Path]:
    """The mapping, the open model folder holding the props and a stand-in archive file."""
    assets = tmp_path / "prop_assets.toml"
    assets.write_text(ASSETS_TOML, encoding="utf-8")
    (tmp_path / "props.toml").write_text(PROPS_TOML, encoding="utf-8")
    props = tmp_path
    archive = tmp_path / "SUPERSET.ALL"
    archive.write_bytes(b"")
    return assets, props, archive


def test_mapped_cells_label_every_prop_and_expand_a_class_row(tmp_path: Path) -> None:
    assets, props, _ = _fixture(tmp_path)
    cells = prop_sheet.mapped_cells(prop_sheet.read_assets(assets), prop_sheet.read_props(props))

    assert [cell.label() for cell in cells] == EXPECTED_LABELS
    assert [cell.prop_id for cell in cells] == sorted(cell.prop_id for cell in cells)
    # The car row reaches every car prop without an id row, picking by id.
    assert {cell.prop_id for cell in cells if cell.source == "class:car"} == {0x1102, 0x1103}
    # An id row wins over the class row, and a class row never replaces a generator.
    assert next(cell for cell in cells if cell.prop_id == 0x1100).source == "id"
    assert (
        next(cell for cell in cells if cell.prop_id == 0x1120).source
        == "generator:vehicle:locomotive:olive"
    )
    # A prop with no mapping still gets its own plane shape, or the box fallback.
    assert next(cell for cell in cells if cell.prop_id == 0x1130).source == "plane:jet"
    assert next(cell for cell in cells if cell.prop_id == 0x1140).source == "box"
    assert all("district" not in cell.model for cell in cells)


def test_select_cells_filters_by_group_and_by_id(tmp_path: Path) -> None:
    open_dir = tmp_path / "open"
    (open_dir / "props").mkdir(parents=True)
    (open_dir / "props" / "a.toml").write_text(
        '[[prop]]\nid = 0x1100\nclass = "car"\n\n[[prop]]\nid = 0x1101\nclass = "car"\n',
        encoding="utf-8",
    )
    (open_dir / "props" / "b.toml").write_text(
        '[[prop]]\nid = 0x1200\nclass = "other"\n', encoding="utf-8"
    )
    props = prop_sheet.read_props(open_dir)
    cells = prop_sheet.mapped_cells([], props)

    assert {prop.id: prop.group for prop in props} == {0x1100: "a", 0x1101: "a", 0x1200: "b"}
    assert [
        cell.prop_id for cell in prop_sheet.select_cells(cells, props, groups={"a"}, ids=None)
    ] == [0x1100, 0x1101]
    assert [
        cell.prop_id for cell in prop_sheet.select_cells(cells, props, groups=None, ids={0x1200})
    ] == [0x1200]
    assert [
        cell.prop_id
        for cell in prop_sheet.select_cells(cells, props, groups={"a"}, ids={0x1101, 0x1200})
    ] == [0x1101]
    assert prop_sheet.select_cells(cells, props, groups={"missing"}, ids=None) == []
    assert prop_sheet.select_cells(cells, props, groups=None, ids=None) == cells


def test_parse_args_reads_group_and_id_filters() -> None:
    args = prop_sheet.parse_args(["--ids", "0x7f08,0x1100", "--group", "a,b"])

    assert args.ids == {0x7F08, 0x1100}
    assert args.group == {"a", "b"}
    assert prop_sheet.parse_args([]).ids is None
    assert prop_sheet.parse_args([]).group is None
    with pytest.raises(SystemExit):
        prop_sheet.parse_args(["--ids", "0x7f08,nope"])


def test_views_argv_asks_for_open_models_only_for_the_stand_in(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(prop_sheet, "binary_path", lambda: Path("/opt/stuntreel"))
    archive = Path("SUPERSET.ALL")
    standin = prop_sheet.views_argv(
        archive, [0x1100, 0x1101], Path("out/stand-in"), open_models=True
    )
    original = prop_sheet.views_argv(
        archive, [0x1100, 0x1101], Path("out/original"), open_models=False
    )

    assert standin == [
        str(Path("/opt/stuntreel")),
        "shape-views",
        "--archive",
        "SUPERSET.ALL",
        "--shapes",
        "1100,1101",
        "--out",
        str(Path("out/stand-in")),
        "--views",
        "top,side,front",
        "--open-models",
        "--tile",
        "256",
    ]
    assert "--open-models" not in original


def test_main_writes_the_sheet_without_invoking_a_renderer(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    assets, props, archive = _fixture(tmp_path)
    out = tmp_path / "sheet.png"
    calls: list[str] = []

    def fake_render(
        cells: list[prop_sheet.Cell],
        archive: Path,
        work: Path,
        *,
        views: str,
        tile: int | None,
    ) -> list[prop_sheet.RenderedCell]:
        del archive, work, views, tile
        rendered = []
        for cell in cells:
            calls.append(cell.hex_id)
            standin = tmp_path / "renders" / f"{cell.hex_id}-stand-in.png"
            original = tmp_path / "renders" / f"{cell.hex_id}-original.png"
            for png, colour in ((standin, (200, 0, 0)), (original, (0, 0, 200))):
                png.parent.mkdir(parents=True, exist_ok=True)
                Image.new("RGB", (12, 8), colour).save(png)
            rendered.append(prop_sheet.RenderedCell(cell, standin, original))
        return rendered

    monkeypatch.setattr(prop_sheet, "render_cells", fake_render)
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

    code = prop_sheet.main(
        [
            "--out",
            str(out),
            "--no-build",
            "--assets",
            str(assets),
            "--props",
            str(props),
            "--archive",
            str(archive),
        ]
    )

    assert code == 0
    assert calls == [
        f"0x{prop_id:04X}"
        for prop_id in (0x1100, 0x1101, 0x1102, 0x1103, 0x1110, 0x1111, 0x1120, 0x1130, 0x1140)
    ]
    assert out.is_file()
    with Image.open(out) as sheet:
        assert sheet.width > 0
        assert sheet.height > 0


def test_main_a_group_with_no_props_exits_one(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    assets, props, archive = _fixture(tmp_path)

    code = prop_sheet.main(
        [
            "--out",
            str(tmp_path / "sheet.png"),
            "--no-build",
            "--assets",
            str(assets),
            "--props",
            str(props),
            "--archive",
            str(archive),
            "--group",
            "missing",
        ]
    )

    assert code == 1
    assert "prop_sheet: no props" in capsys.readouterr().err


def test_draw_sheet_marks_a_missing_render(tmp_path: Path) -> None:
    cell = prop_sheet.Cell(0x1100, "car", "id", "kenney/Car Kit/Models/GLB format/police.glb")
    out = tmp_path / "sheet.png"
    prop_sheet.draw_sheet([prop_sheet.RenderedCell(cell, None, None)], out)

    assert out.is_file()
    with Image.open(out) as sheet:
        assert sheet.width > 0
        assert sheet.height > 0


def test_an_asset_row_needs_exactly_one_of_id_and_class(tmp_path: Path) -> None:
    path = tmp_path / "prop_assets.toml"
    path.write_text('[[asset]]\nid = 0x1100\nclass = "car"\nmodels = ["a.glb"]\n', encoding="utf-8")
    with pytest.raises(ValueError, match="exactly one"):
        prop_sheet.read_assets(path)


def test_an_ids_row_maps_each_of_its_props(tmp_path: Path) -> None:
    path = tmp_path / "prop_assets.toml"
    path.write_text(
        '[[asset]]\nids = [0x1100, 0x1101]\nsplit = true\nmodels = ["a.glb"]\n', encoding="utf-8"
    )
    rows = prop_sheet.read_assets(path)
    assert [(r.prop_id, r.models) for r in rows] == [(0x1100, ("a.glb",)), (0x1101, ("a.glb",))]


def test_a_composite_row_is_not_a_prop_mapping_and_its_model_names_a_cell(
    tmp_path: Path,
) -> None:
    path = tmp_path / "prop_assets.toml"
    path.write_text(
        '[[composite]]\nname = "tower"\nparts = [{ model = "a.glb", min = [0, 0, 0],'
        ' max = [1, 1, 1] }]\n[[asset]]\nid = 0x1100\nmodels = ["composite:tower"]\n',
        encoding="utf-8",
    )
    rows = prop_sheet.read_assets(path)
    assert [(r.prop_id, r.models) for r in rows] == [(0x1100, ("composite:tower",))]


@pytest.mark.parametrize(
    "row",
    [
        'ids = [0x1100]\nid = 0x1101\nmodels = ["a.glb"]\n',
        'ids = []\nmodels = ["a.glb"]\n',
    ],
)
def test_a_bad_ids_row_is_rejected(tmp_path: Path, row: str) -> None:
    path = tmp_path / "prop_assets.toml"
    path.write_text("[[asset]]\n" + row, encoding="utf-8")
    with pytest.raises(ValueError, match="ids"):
        prop_sheet.read_assets(path)


def test_render_cells_runs_shape_views_once_per_side(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    cells = [
        prop_sheet.Cell(0x1100, "car", "id", "kenney/Car Kit/Models/GLB format/police.glb"),
        prop_sheet.Cell(0x1101, "other", "id", "kenney/Nature Kit/Models/GLTF format/tree_oak.glb"),
    ]
    calls: list[list[str]] = []

    def fake_run(
        argv: list[str], env: dict[str, str] | None = None, timeout: float | None = None
    ) -> tuple[int, str]:
        del env, timeout
        calls.append(argv)
        out = Path(argv[argv.index("--out") + 1])
        out.mkdir(parents=True)
        for shape_id in argv[argv.index("--shapes") + 1].split(","):
            Image.new("RGB", (6, 4), (30, 60, 90)).save(out / f"{shape_id}.png")
        return 0, ""

    monkeypatch.setattr(parity_pipeline, "run_command", fake_run)
    monkeypatch.setattr(prop_sheet, "binary_path", lambda: Path("/opt/stuntreel"))

    rendered = prop_sheet.render_cells(cells, tmp_path / "SUPERSET.ALL", tmp_path / "work")

    assert len(calls) == 2
    assert "--open-models" in calls[0]
    assert "--open-models" not in calls[1]
    assert [argv[argv.index("--shapes") + 1] for argv in calls] == ["1100,1101", "1100,1101"]
    assert all(row.standin is not None and row.original is not None for row in rendered)
