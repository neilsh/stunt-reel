"""Offline tests for `python/scripts/prop_sheet.py` (tiny TOML fixtures, no renderers)."""

from __future__ import annotations

import sys
from pathlib import Path

import pytest
from PIL import Image, ImageDraw

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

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

EXPECTED_LABELS = [
    "0x1100 | kenney/Car Kit/Models/GLB format/police.glb | car | picks",
    "0x1101 | kenney/Nature Kit/Models/GLTF format/tree_oak.glb | other | picks",
    "0x1102 | kenney/Car Kit/Models/GLB format/sedan.glb | car | kenney",
    "0x1103 | kenney/Car Kit/Models/GLB format/van.glb | car | kenney",
    "0x1110 | kenney/city/building-a.glb | building | kenney",
    "0x1111 | kenney/city/building-a.glb | building | kenney",
    "0x1120 | vehicle:locomotive:olive | train | generator:vehicle:locomotive:olive",
    "0x1130 | jet | other | plane:jet",
    "0x1140 | box | other | box",
]


def _fixture(tmp_path: Path) -> tuple[Path, Path, Path]:
    """The pack folder, the open model folder holding the props and a stand-in archive file."""
    packs = tmp_path / "packs"
    packs.mkdir()
    (packs / "picks.toml").write_text(PICKS_TOML, encoding="utf-8")
    (packs / "kenney.toml").write_text(KENNEY_TOML, encoding="utf-8")
    (packs / "stunt-gen").mkdir()
    (packs / "stunt-gen" / "pack.toml").write_text("", encoding="utf-8")
    (packs / "people.toml").write_text("", encoding="utf-8")
    (tmp_path / "props.toml").write_text(PROPS_TOML, encoding="utf-8")
    props = tmp_path
    archive = tmp_path / "SUPERSET.ALL"
    archive.write_bytes(b"")
    return packs, props, archive


def test_mapped_cells_labels_every_prop_and_expands_an_ids_row(tmp_path: Path) -> None:
    packs, props, _ = _fixture(tmp_path)
    cells = prop_sheet.mapped_cells(
        prop_sheet.read_packs(packs, prop_sheet.DEFAULT_PACKS), prop_sheet.read_props(props)
    )

    assert [cell.label() for cell in cells] == EXPECTED_LABELS
    assert [cell.prop_id for cell in cells] == sorted(cell.prop_id for cell in cells)
    # The ids rows reach their car and building props, picking by id.
    assert {cell.prop_id for cell in cells if cell.source == "kenney"} == {
        0x1102,
        0x1103,
        0x1110,
        0x1111,
    }
    # The first pack with a row names the source, ahead of generated.
    assert next(cell for cell in cells if cell.prop_id == 0x1100).source == "picks"
    assert (
        next(cell for cell in cells if cell.prop_id == 0x1120).source
        == "generator:vehicle:locomotive:olive"
    )
    # A prop with no pack still gets its own plane shape, or the box fallback.
    assert next(cell for cell in cells if cell.prop_id == 0x1130).source == "plane:jet"
    assert next(cell for cell in cells if cell.prop_id == 0x1140).source == "box"
    assert all("district" not in cell.model for cell in cells)


def test_a_table_pack_before_generated_takes_a_generator_prop(tmp_path: Path) -> None:
    packs_dir, props, _ = _fixture(tmp_path)
    props_list = prop_sheet.read_props(props)
    train = "kenney/Train Kit/Models/GLB format/train-a.glb"

    before = prop_sheet.mapped_cells(
        prop_sheet.read_packs(packs_dir, ["picks", "kenney", "generated"]), props_list
    )
    after = prop_sheet.mapped_cells(
        prop_sheet.read_packs(packs_dir, ["picks", "generated", "kenney"]), props_list
    )

    cell = next(cell for cell in before if cell.prop_id == 0x1120)
    assert (cell.model, cell.source) == (train, "kenney")
    cell = next(cell for cell in after if cell.prop_id == 0x1120)
    assert cell.source == "generator:vehicle:locomotive:olive"


def test_read_packs_keeps_the_order_and_gives_generated_no_rows(tmp_path: Path) -> None:
    packs_dir, _, _ = _fixture(tmp_path)

    packs = prop_sheet.read_packs(packs_dir, ["generated", "picks"])

    assert [name for name, _ in packs] == ["generated", "picks"]
    assert packs[0] == ("generated", [])
    assert [(row.prop_id, row.models) for row in packs[1][1]] == [
        (0x1100, ("kenney/Car Kit/Models/GLB format/police.glb",)),
        (0x1101, ("kenney/Nature Kit/Models/GLTF format/tree_oak.glb",)),
    ]


def test_read_assets_labels_recipe_rows_by_their_recipe(tmp_path: Path) -> None:
    path = tmp_path / "stunt-gen.toml"
    path.write_text(
        "[pack]\nkeep_orientation = true\n\n[[recipe]]\nid = 0x021E\n"
        'recipe = "tree"\nparams = { species = "round", leaf = "#647718" }\n',
        encoding="utf-8",
    )

    rows = prop_sheet.read_assets(path)

    assert [(row.prop_id, row.models) for row in rows] == [(0x021E, ("recipe:tree",))]


def test_read_packs_rejects_a_missing_table(tmp_path: Path) -> None:
    with pytest.raises(ValueError, match="kenney"):
        prop_sheet.read_packs(tmp_path, ["kenney"])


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


def test_parse_args_reads_the_pack_order() -> None:
    args = prop_sheet.parse_args(["--packs", "kenney, generated"])

    assert args.packs == ["kenney", "generated"]
    # Left out, the binary keeps stunt_scene's lenient default order (ADR 0069).
    assert prop_sheet.parse_args([]).packs is None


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


def test_views_argv_passes_the_pack_order_only_for_the_stand_in(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(prop_sheet, "binary_path", lambda: Path("/opt/stuntreel"))
    archive = Path("SUPERSET.ALL")

    standin = prop_sheet.views_argv(
        archive, [0x1100], Path("out/stand-in"), open_models=True, packs=["generated", "kenney"]
    )
    original = prop_sheet.views_argv(
        archive, [0x1100], Path("out/original"), open_models=False, packs=["generated", "kenney"]
    )
    default = prop_sheet.views_argv(archive, [0x1100], Path("out/stand-in"), open_models=True)

    at = standin.index("--packs")
    assert standin[at : at + 2] == ["--packs", "generated,kenney"]
    assert at > standin.index("--open-models")
    assert "--packs" not in original
    assert "--packs" not in default


def test_views_argv_passes_the_look_only_when_it_is_not_the_default(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(prop_sheet, "binary_path", lambda: Path("/opt/stuntreel"))
    archive = Path("SUPERSET.ALL")
    modern = prop_sheet.views_argv(
        archive, [0x1100], Path("out/stand-in"), open_models=True, look="modern"
    )
    default = prop_sheet.views_argv(archive, [0x1100], Path("out/stand-in"), open_models=True)

    at = modern.index("--look")
    assert modern[at : at + 2] == ["--look", "modern"]
    assert "--look" not in default


def test_views_argv_passes_sidata_to_both_runs_only_when_set(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(prop_sheet, "binary_path", lambda: Path("/opt/stuntreel"))
    archive = Path("SUPERSET.ALL")
    sidata = Path("SIDATA")
    standin = prop_sheet.views_argv(
        archive, [0x1100], Path("out/stand-in"), open_models=True, sidata=sidata
    )
    original = prop_sheet.views_argv(
        archive, [0x1100], Path("out/original"), open_models=False, sidata=sidata
    )
    default_standin = prop_sheet.views_argv(
        archive, [0x1100], Path("out/stand-in"), open_models=True
    )
    default_original = prop_sheet.views_argv(
        archive, [0x1100], Path("out/original"), open_models=False
    )

    for argv in (standin, original):
        at = argv.index("--sidata")
        assert argv[at : at + 2] == ["--sidata", str(sidata)]
    assert "--sidata" not in default_standin
    assert "--sidata" not in default_original


@pytest.mark.parametrize(
    ("look_args", "expected_look"), [([], "mode13h"), (["--look", "modern"], "modern")]
)
def test_main_writes_the_sheet_without_invoking_a_renderer(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    look_args: list[str],
    expected_look: str,
) -> None:
    packs, props, archive = _fixture(tmp_path)
    out = tmp_path / "sheet.png"
    calls: list[str] = []
    looks: list[str] = []

    def fake_render(
        cells: list[prop_sheet.Cell],
        archive: Path,
        work: Path,
        *,
        views: str,
        tile: int | None,
        packs: list[str] | None = None,
        sidata: Path | None = None,
        look: str,
    ) -> list[prop_sheet.RenderedCell]:
        del archive, work, packs, views, tile, sidata
        looks.append(look)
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
            "--packs-dir",
            str(packs),
            "--props",
            str(props),
            "--archive",
            str(archive),
            *look_args,
        ]
    )

    assert code == 0
    assert looks == [expected_look]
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
    packs, props, archive = _fixture(tmp_path)

    code = prop_sheet.main(
        [
            "--out",
            str(tmp_path / "sheet.png"),
            "--no-build",
            "--packs-dir",
            str(packs),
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


def test_draw_sheet_puts_the_original_left_of_ours(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    columns: dict[str, int] = {}

    def record_text(
        _self: object, xy: tuple[int, int], text: str, *_args: object, **_kwargs: object
    ) -> None:
        columns[text] = xy[0]

    monkeypatch.setattr(ImageDraw.ImageDraw, "text", record_text)
    ours, original = tmp_path / "ours.png", tmp_path / "original.png"
    Image.new("RGB", (12, 8), (200, 0, 0)).save(ours)
    Image.new("RGB", (12, 8), (0, 0, 200)).save(original)
    cell = prop_sheet.Cell(0x1100, "car", "picks", "model.glb")
    out = tmp_path / "sheet.png"
    prop_sheet.draw_sheet([prop_sheet.RenderedCell(cell, ours, original)], out)

    top = prop_sheet.TITLE_HEIGHT + prop_sheet.LABEL_HEIGHT
    with Image.open(out) as sheet:
        assert sheet.getpixel((prop_sheet.MARGIN, top)) == (0, 0, 200)
        assert sheet.getpixel((prop_sheet.MARGIN + 12 + prop_sheet.GAP, top)) == (200, 0, 0)
    assert columns["original game"] == prop_sheet.MARGIN
    assert columns["ours"] == prop_sheet.MARGIN + 12 + prop_sheet.GAP


def test_draw_sheet_marks_a_missing_render(tmp_path: Path) -> None:
    cell = prop_sheet.Cell(0x1100, "car", "picks", "kenney/Car Kit/Models/GLB format/police.glb")
    out = tmp_path / "sheet.png"
    prop_sheet.draw_sheet([prop_sheet.RenderedCell(cell, None, None)], out)

    assert out.is_file()
    with Image.open(out) as sheet:
        assert sheet.width > 0
        assert sheet.height > 0


def test_a_class_key_is_rejected(tmp_path: Path) -> None:
    path = tmp_path / "picks.toml"
    path.write_text('[[asset]]\nclass = "car"\nmodels = ["a.glb"]\n', encoding="utf-8")
    with pytest.raises(ValueError, match="exactly one of id or ids"):
        prop_sheet.read_assets(path)


def test_a_dress_row_is_not_a_mapping(tmp_path: Path) -> None:
    path = tmp_path / "prop_assets.toml"
    path.write_text('[[asset]]\nid = 0x1100\ndress = true\nmodels = ["a.glb"]\n', encoding="utf-8")
    assert prop_sheet.read_assets(path) == []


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
        '[[composite]]\nname = "tower"\nplacements = [{ model = "a.glb", min = [0, 0, 0],'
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


def test_render_cells_forwards_the_look_to_both_sides(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    cells = [prop_sheet.Cell(0x1100, "car", "picks", "police.glb")]
    looks: list[str] = []

    def fake_run(
        argv: list[str], env: dict[str, str] | None = None, timeout: float | None = None
    ) -> tuple[int, str]:
        del env, timeout
        looks.append(argv[argv.index("--look") + 1])
        return 0, ""

    monkeypatch.setattr(parity_pipeline, "run_command", fake_run)
    monkeypatch.setattr(prop_sheet, "binary_path", lambda: Path("/opt/stuntreel"))

    prop_sheet.render_cells(cells, tmp_path / "SUPERSET.ALL", tmp_path / "work", look="modern")

    assert looks == ["modern", "modern"]


def test_render_cells_runs_shape_views_once_per_side(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    cells = [
        prop_sheet.Cell(0x1100, "car", "picks", "kenney/Car Kit/Models/GLB format/police.glb"),
        prop_sheet.Cell(
            0x1101, "other", "picks", "kenney/Nature Kit/Models/GLTF format/tree_oak.glb"
        ),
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
