"""Tests for ``stunt_reel.sand3d_pack`` and the committed sand3d pack: budget, hash, bake, credits."""

import csv
import hashlib
import json
import re
import struct
import sys
import tomllib
from pathlib import Path

import pytest

from stunt_reel import sand3d_pack

ROOT = Path(__file__).resolve().parents[1]
PACK = ROOT / "assets/packs/sand3d"
OPEN = ROOT / "data/open"
TABLE = OPEN / "packs/sand3d.toml"
sys.path.insert(0, str(ROOT / "python/scripts"))
import bake_sand3d  # noqa: E402 - a script, beside the tests' path


def test_budget() -> None:
    """Each shared case (Rust's gate reads the same file): ten times the original, clamped to
    200..2,000, cut to the placement share ``max(60, 100000 // near)``, never below the
    original."""
    with (ROOT / "tests/fixtures/sand3d/budget-cases.csv").open(newline="") as f:
        cases = list(csv.DictReader(f))
    assert cases
    for case in cases:
        assert sand3d_pack.budget(int(case["tris"]), int(case["near"])) == int(case["budget"])


def test_budget_inputs_read_from_shapes_csv(tmp_path: Path) -> None:
    """Rows with a triangle count give ``(tris, near)``; a blank row gives none."""
    table = tmp_path / "shapes.csv"
    table.write_text("id,res,tris,near\n0x03A5,GAME,32,1814\n0x0105,GAME,,0\n0x0102,GAME,74,\n")
    assert sand3d_pack.budget_inputs(table) == {0x03A5: (32, 1814), 0x0102: (74, 0)}


def test_committed_shapes_csv_holds_every_input() -> None:
    """Every measured row of ``data/open/shapes.csv`` has a triangle and a placement count."""
    shapes = ROOT / "data/open/shapes.csv"
    inputs = sand3d_pack.budget_inputs(shapes)
    with shapes.open(newline="") as f:
        rows = list(csv.DictReader(f))
    assert {int(r["id"], 16) for r in rows if r["min_x"]} == set(inputs)
    assert all(r["near"] for r in rows)
    assert any(
        sand3d_pack.SHARE // near < sand3d_pack.CEILING for _, near in inputs.values() if near
    )


# --- program hash --------------------------------------------------------------------------


def _pack(tmp_path: Path) -> Path:
    pack = tmp_path / "pack"
    (pack / "oneoffs").mkdir(parents=True)
    (pack / "parts").mkdir()
    (pack / "oneoffs/a.py").write_text("import math\nimport sand3d as s3d\nimport parts.p\n")
    (pack / "parts/__init__.py").write_text("")
    (pack / "parts/p.py").write_text("from parts import q\n")
    (pack / "parts/q.py").write_text("X = 1\n")
    (pack / "parts/r.py").write_text("Y = 1\n")
    return pack


ROW = sand3d_pack.Row(0x3F53, "oneoffs/a.py", "a", {"k": 1}, 0, None)
BOX = (800.0, 1120.0, 400.0)
BUDGET = 2000
TOOLS = {"sand3d": "1.7.0", "bpy": "5.3.1"}


def test_the_program_hash_covers_imported_pack_modules(tmp_path: Path) -> None:
    """Editing an imported module or package ``__init__`` changes the hash; an unimported one
    does not; a relative import raises."""
    pack = _pack(tmp_path)
    assert [p.relative_to(pack).as_posix() for p in sand3d_pack.imported_modules(
        pack / ROW.program, pack
    )] == ["parts/__init__.py", "parts/p.py", "parts/q.py"]  # fmt: skip
    base = sand3d_pack.program_hash(ROW, pack, BOX, BUDGET, TOOLS)
    (pack / "parts/r.py").write_text("Y = 2\n")
    assert sand3d_pack.program_hash(ROW, pack, BOX, BUDGET, TOOLS) == base
    for edited in ("parts/q.py", "parts/__init__.py"):
        before = sand3d_pack.program_hash(ROW, pack, BOX, BUDGET, TOOLS)
        (pack / edited).write_text("Z = 3\n" + (pack / edited).read_text())
        assert sand3d_pack.program_hash(ROW, pack, BOX, BUDGET, TOOLS) != before, edited
    (pack / "parts/p.py").write_text("from . import q\n")
    with pytest.raises(ValueError, match="relative import"):
        sand3d_pack.program_hash(ROW, pack, BOX, BUDGET, TOOLS)


def test_the_program_hash_covers_params_box_yaw_and_tools(tmp_path: Path) -> None:
    """Each input a bake reads, the budget included, changes the hash."""
    pack = _pack(tmp_path)
    base = sand3d_pack.program_hash(ROW, pack, BOX, BUDGET, TOOLS)
    others = [
        sand3d_pack.program_hash(
            ROW.__class__(**{**ROW.__dict__, "params": {"k": 2}}), pack, BOX, BUDGET, TOOLS
        ),
        sand3d_pack.program_hash(
            ROW.__class__(**{**ROW.__dict__, "yaw": 2}), pack, BOX, BUDGET, TOOLS
        ),
        sand3d_pack.program_hash(ROW, pack, (800.0, 1120.0, 400.1), BUDGET, TOOLS),
        sand3d_pack.program_hash(ROW, pack, BOX, 1000, TOOLS),
        sand3d_pack.program_hash(ROW, pack, BOX, BUDGET, {**TOOLS, "bpy": "5.3.2"}),
    ]
    assert base not in others
    assert len(set(others)) == len(others)


def test_box_mm_follows_the_loader_box_rule(tmp_path: Path) -> None:
    """A row's own box wins; else ``shapes.csv``'s, lift ignored and a thin axis widened; a plane
    row without its own box raises."""
    (tmp_path / "props").mkdir()
    (tmp_path / "props/a.toml").write_text(
        "[[prop]]\nid = 0x0001\nmin = [-1.0, 0.0, -2.0]\nmax = [1.0, 0.5, 2.0]\n"
        "[[prop]]\nid = 0x0002\ngenerator = 'fence:rail'\n"
        "[[prop]]\nid = 0x0003\nplane = 'prop'\n"
    )
    (tmp_path / "shapes.csv").write_text(
        "id,res,min_x,min_y,min_z,max_x,max_y,max_z,lift\n"
        "0x0002,GAME,-0.40,0.00,-0.56,0.40,0.00,0.56,0.20\n"
        "0x0003,GAME,-1,0,-1,1,1,1,0\n"
    )
    assert sand3d_pack.box_mm(0x0001, tmp_path) == (2000.0, 4000.0, 500.0)
    assert sand3d_pack.box_mm(0x0002, tmp_path) == (800.0, 1120.0, 100.0)
    with pytest.raises(ValueError, match="plane"):
        sand3d_pack.box_mm(0x0003, tmp_path)
    with pytest.raises(ValueError, match="no row"):
        sand3d_pack.box_mm(0x0004, tmp_path)


def test_read_rows_reads_the_rows_folder_in_name_order(tmp_path: Path) -> None:
    """``rows.toml`` first, then ``rows/*.toml`` by file name."""
    pack = tmp_path / "pack"
    (pack / "rows").mkdir(parents=True)
    (pack / "rows.toml").write_text("[[row]]\nid = 0x0001\nprogram = 'a.py'\nentry = 'a'\n")
    (pack / "rows/b.toml").write_text("[[row]]\nid = 0x0003\nprogram = 'c.py'\nentry = 'c'\n")
    (pack / "rows/a.toml").write_text("[[row]]\nid = 0x0002\nprogram = 'b.py'\nentry = 'b'\n")
    assert [row.id for row in sand3d_pack.read_rows(pack)] == [0x0001, 0x0002, 0x0003]


def test_read_rows_rejects_an_id_repeated_across_files(tmp_path: Path) -> None:
    """The same id in ``rows.toml`` and a ``rows/`` file names both files."""
    pack = tmp_path / "pack"
    (pack / "rows").mkdir(parents=True)
    row = "[[row]]\nid = 0x0001\nprogram = 'a.py'\nentry = 'a'\n"
    (pack / "rows.toml").write_text(row)
    (pack / "rows/car.toml").write_text(row)
    with pytest.raises(ValueError, match=r"rows.toml, rows/car.toml"):
        sand3d_pack.read_rows(pack)


def test_read_rows_needs_no_rows_folder(tmp_path: Path) -> None:
    """``rows.toml`` alone gives its rows."""
    (tmp_path / "rows.toml").write_text("[[row]]\nid = 0x0001\nprogram = 'a.py'\nentry = 'a'\n")
    assert [row.id for row in sand3d_pack.read_rows(tmp_path)] == [0x0001]


# --- GLB -----------------------------------------------------------------------------------


def _glb(nodes: list[dict[str, object]], scene: list[int], positions: list[tuple[float, float, float]],
         color: list[float] | None = None) -> bytes:  # fmt: skip
    binary = b"".join(struct.pack("<3f", *p) for p in positions)
    doc = {
        "asset": {"version": "2.0", "generator": "test", "extras": {"t": 1}, "copyright": "c"},
        "scene": 0,
        "scenes": [{"nodes": scene}],
        "nodes": nodes,
        "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "material": 0}]}],
        "materials": [{"pbrMetallicRoughness": {"baseColorFactor": color or [1, 1, 1, 1]}}],
        "accessors": [
            {"bufferView": 0, "componentType": 5126, "count": len(positions), "type": "VEC3"}
        ],
        "bufferViews": [{"buffer": 0, "byteLength": len(binary)}],
        "buffers": [{"byteLength": len(binary)}],
    }
    text = json.dumps(doc).encode()
    text += b" " * (-len(text) % 4)
    body = struct.pack("<II", len(text), 0x4E4F534A) + text
    body += struct.pack("<II", len(binary), 0x004E4942) + binary
    return struct.pack("<III", 0x46546C67, 2, 12 + len(body)) + body


def _close(a: tuple[float, ...], b: tuple[float, ...]) -> bool:
    return all(abs(x - y) < 1e-6 for x, y in zip(a, b, strict=True))


def test_glb_extent_applies_node_transforms() -> None:
    """A parent's scale and a child's quarter turn and translation (TRS), or a matrix, move the
    vertices before the extent is taken."""
    quarter = [0.0, 0.70710678, 0.0, 0.70710678]  # +90 degrees about y: x -> -z
    trs = _glb(
        [
            {"children": [1], "scale": [2, 2, 2]},
            {"mesh": 0, "rotation": quarter, "translation": [0, 1, 0]},
        ],
        [0],
        [(0, 0, 0), (1, 0.5, 0)],
    )
    lo, hi = sand3d_pack.glb_extent(trs)
    assert _close(lo, (0, 2, -2))
    assert _close(hi, (0, 3, 0))
    matrix = [2, 0, 0, 0, 0, 2, 0, 0, 0, 0, 2, 0, 5, 0, 0, 1]
    lo, hi = sand3d_pack.glb_extent(
        _glb([{"mesh": 0, "matrix": matrix}], [0], [(0, 0, 0), (1, 1, 1)])
    )
    assert _close(lo, (5, 0, 0))
    assert _close(hi, (7, 2, 2))


def test_normalise_glb_quantises_colours_and_scales_millimetres() -> None:
    """Colours go linear to sRGB in steps of 1/255, alpha kept; a scale other than 1 wraps the
    roots; the asset keeps only its version and the new generator."""
    raw = _glb([{"mesh": 0}], [0], [(0, 0, 0), (1000, 500, 250)], [0.2158, 0.0, 1.0, 0.5])
    out = sand3d_pack.normalise_glb(raw, 0.001, "gen")
    jl = struct.unpack_from("<I", out, 12)[0]
    doc = json.loads(out[20 : 20 + jl])
    assert doc["materials"][0]["pbrMetallicRoughness"]["baseColorFactor"] == [128 / 255, 0, 1, 0.5]
    assert doc["asset"] == {"version": "2.0", "generator": "gen"}
    _, hi = sand3d_pack.glb_extent(out)
    assert _close(hi, (1, 0.5, 0.25))
    assert len(doc["nodes"]) == 2  # the root wrapped once


# --- the committed pack ----------------------------------------------------------------------


def test_every_glb_is_fresh_against_its_program_hash() -> None:
    """``HASHES.tsv`` names every GLB, each SHA-256 matches its file and each program hash is
    the one its row, box and tools give now; a stale one is rebaked with ``mise run
    bake-sand3d``."""
    hashes = sand3d_pack.read_hashes(PACK / "HASHES.tsv")
    assert set(hashes) == {f"glb/{p.name}" for p in (PACK / "glb").glob("*.glb")}
    tools = sand3d_pack.read_pack(PACK)["tools"]
    rows = {row.glb: row for row in sand3d_pack.read_rows(PACK)}
    inputs = sand3d_pack.budget_inputs(OPEN / "shapes.csv")
    for model, (sha, program) in hashes.items():
        assert hashlib.sha256((PACK / model).read_bytes()).hexdigest() == sha, model
        row = rows[model]
        box = sand3d_pack.box_mm(row.id, OPEN)
        budget = sand3d_pack.budget(*inputs[row.id])
        assert sand3d_pack.program_hash(row, PACK, box, budget, tools) == program, (
            f"{model} is stale: run mise run bake-sand3d"
        )


def test_rows_and_table_name_the_same_ids() -> None:
    """``rows.toml``, the table and ``glb/`` hold the same ids; each model is its id's GLB."""
    rows = sand3d_pack.read_rows(PACK)
    table = tomllib.loads(TABLE.read_text(encoding="utf-8"))["asset"]
    glbs = {int(p.stem, 16) for p in (PACK / "glb").glob("*.glb")}
    assert rows
    assert {r.id for r in rows} == {a["id"] for a in table} == glbs
    for asset in table:
        assert asset["models"] == [f"sand3d/glb/{asset['id']:04x}.glb"]
        assert asset.get("yaw", 0) in {0, 2}
    assert TABLE.read_text(encoding="utf-8") == sand3d_pack.table_text(rows)


CREDIT_FIELDS = {
    "title", "author", "url", "licence", "dataset", "dataset_url", "object", "dataset_licence",
    "changes", "read",
}  # fmt: skip


def test_adapted_rows_are_credited_everywhere() -> None:
    """Each adapted row has a full ``[credits.<id>]`` and each credit a row; licences are CC0-1.0
    or CC-BY-4.0, datasets CC-BY-4.0; ``NOTICE.md`` and ``CREDITS.md`` hold the generated list."""
    pack = sand3d_pack.read_pack(PACK)
    credited = {int(k, 16): v for k, v in pack.get("credits", {}).items()}
    adapted = {r.id: r for r in sand3d_pack.read_rows(PACK) if r.adapted_from}
    assert set(credited) == set(adapted)
    for ident, credit in credited.items():
        assert set(credit) == CREDIT_FIELDS, f"{ident:#06x}"
        assert credit["object"] == adapted[ident].adapted_from
        assert credit["licence"] in {"CC0-1.0", "CC-BY-4.0"}
        assert credit["dataset_licence"] == "CC-BY-4.0"
    notice = (ROOT / "NOTICE.md").read_text(encoding="utf-8")
    block = notice.split(sand3d_pack.CREDITS_START, 1)[1].split(sand3d_pack.CREDITS_END, 1)[0]
    want = sand3d_pack.credits_markdown(pack, sand3d_pack.NOTICE_INDENT)
    assert block == f"\n{want}{sand3d_pack.NOTICE_INDENT}", "run mise run bake-sand3d -- --credits"
    page = (ROOT / "assets/packs/CREDITS.md").read_text(encoding="utf-8")
    assert page == f"{sand3d_pack.CREDITS_HEADER}\n\n{sand3d_pack.credits_markdown(pack)}"


def test_credits_markdown_formats_a_credit() -> None:
    """One bullet per credit, ids ascending, naming both licence layers."""
    credit = {
        "title": "T", "author": "A", "url": "https://u", "licence": "CC0-1.0",
        "dataset": "Sandflow/sand3d-x", "dataset_url": "https://d", "object": "o",
        "dataset_licence": "CC-BY-4.0", "changes": "c", "read": "2026-12-11",
    }  # fmt: skip
    pack = {"credits": {"0x0102": credit, "0x0010": {**credit, "title": "U"}}}
    assert sand3d_pack.credits_markdown(pack) == (
        '- `0x0010` (`sand3d/glb/0010.glb`): adapted from "U" by A (<https://u>), CC0-1.0, through'
        " the sand3d program `o` of Sandflow's sand3d-x (<https://d>), CC-BY-4.0; modified: c.\n"
        '- `0x0102` (`sand3d/glb/0102.glb`): adapted from "T" by A (<https://u>), CC0-1.0, through'
        " the sand3d program `o` of Sandflow's sand3d-x (<https://d>), CC-BY-4.0; modified: c.\n"
    )
    with pytest.raises(ValueError, match="sand3d-credits:end"):
        sand3d_pack.replace_marked_block(f"{sand3d_pack.CREDITS_START}\n", "")


def test_pack_programs_run_on_python_3_13() -> None:
    """The pack's programs and the bake script use no ``lazy`` import and never import
    ``stunt_reel``: they run on the bpy wheel's Python 3.13."""
    files = [*PACK.rglob("*.py"), *(ROOT / "tools/bake-sand3d").rglob("*.py")]
    assert files
    bad = re.compile(r"^\s*(lazy\s+(from|import)\b|(from|import)\s+stunt_reel\b)", re.MULTILINE)
    for path in files:
        assert not bad.search(path.read_text(encoding="utf-8")), path


def test_bake_format_pins_the_bake_script() -> None:
    """``bake.py`` is the one :data:`BAKE_SCRIPT_SHA256` pins."""
    digest = hashlib.sha256((ROOT / "tools/bake-sand3d/bake.py").read_bytes()).hexdigest()
    assert digest == sand3d_pack.BAKE_SCRIPT_SHA256, (
        "raise BAKE_FORMAT if the bytes change, then update BAKE_SCRIPT_SHA256"
    )


# --- the bake driver -----------------------------------------------------------------------


def test_bake_skips_an_unchanged_row(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    """An unchanged row is not baked; a changed parameter bakes it once, as ``--force`` does."""
    pack = tmp_path / "pack"
    (pack / "oneoffs").mkdir(parents=True)
    (pack / "oneoffs/t.py").write_text("def t(L, W, H): pass\n")
    (pack / "PACK.toml").write_text("[tools]\nsand3d = '1.7.0'\nbpy = '5.3.1'\n")
    rows = "[[row]]\nid = 0x3F53\nprogram = 'oneoffs/t.py'\nentry = 't'\nparams = {{ k = {k} }}\n"
    (pack / "rows.toml").write_text(rows.format(k=1))
    raw = _glb([{"mesh": 0}], [0], [(-0.4, 0, -0.56), (0.4, 0.4, 0.56)])
    calls = []

    def stub(
        _python: str, row: sand3d_pack.Row, _box: tuple[float, ...], _budget: int, out: Path
    ) -> None:
        calls.append(row.id)
        out.write_bytes(raw)

    monkeypatch.setattr(bake_sand3d, "run_bake", stub)
    monkeypatch.setattr(bake_sand3d, "PACK", pack)
    monkeypatch.setattr(bake_sand3d, "TABLE", tmp_path / "sand3d.toml")
    monkeypatch.setattr(bake_sand3d, "SCRATCH", tmp_path / "scratch")
    monkeypatch.setattr(sand3d_pack, "write_credits", lambda _root: None)
    monkeypatch.setenv("BAKE_PYTHON", "python")

    assert bake_sand3d.main([]) == 0
    assert calls == [0x3F53]
    assert bake_sand3d.main([]) == 0
    assert calls == [0x3F53]
    (pack / "rows.toml").write_text(rows.format(k=2))
    assert bake_sand3d.main([]) == 0
    assert calls == [0x3F53] * 2
    assert bake_sand3d.main(["--force"]) == 0
    assert calls == [0x3F53] * 3
