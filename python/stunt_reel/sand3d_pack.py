"""The ``sand3d`` shape pack's rules (ADR 0069; ``work/2026-12/2394_shape-packs/plan.md``).

``budget`` is R7's triangle budget for a model standing in for one stock shape; its inputs
are ``data/open/shapes.csv``'s ``tris`` (``stuntreel shape-boxes``) and ``near``
(``mise run island-shapes -- --update-near``) columns, which ``budget_inputs`` reads.

The pack is ``assets/packs/sand3d/``: ``rows.toml`` names each id's program, ``PACK.toml`` the
licence, tool pins and credits, ``glb/`` the baked models and ``HASHES.tsv`` each model's
SHA-256 and :func:`program_hash`, which decides whether a model is stale.
``mise run bake-sand3d`` (``python/scripts/bake_sand3d.py``) writes them.
"""

import ast
import csv
import hashlib
import json
import math
import struct
import tomllib
from dataclasses import dataclass
from typing import Any
lazy from collections.abc import Mapping, Sequence
lazy from pathlib import Path

from stunt_reel import open_props

#: Budget per original triangle.
SCALE = 10
#: Least budget, whatever the original.
FLOOR = 200
#: Most budget, unless the original holds more.
CEILING = 2000
#: Triangles a shape's near island placements share: a heavily placed shape's budget is this
#: over its placement count (D4b, #2406).
SHARE = 100_000
#: Least placement share, whatever the placement count.
SHARE_FLOOR = 60

#: Raised whenever ``tools/bake-sand3d/bake.py`` or :func:`normalise_glb` changes the bytes a
#: bake writes, so every model goes stale.
BAKE_FORMAT = 2
#: SHA-256 of ``tools/bake-sand3d/bake.py``; a test fails when it changes, asking for
#: :data:`BAKE_FORMAT` to be raised if the bytes change.
BAKE_SCRIPT_SHA256 = "f5ed8e018cc085e7ddb7dc3fda289214705bcd05686b97237afa408cfe0f58ba"

#: Markers around the generated credit list in ``NOTICE.md``.
CREDITS_START = "<!-- sand3d-credits:start -->"
CREDITS_END = "<!-- sand3d-credits:end -->"

#: The ``generator`` a bake writes into each GLB's ``asset``.
GENERATOR = "stunt-reel bake-sand3d (sand3d {sand3d}, bpy {bpy})"

_GLB_MAGIC = 0x46546C67
_JSON = 0x4E4F534A
_BIN = 0x004E4942
_THIN = 1e-6
_WIDEN = 0.05


def budget(tris: int, near: int) -> int:
    """Most triangles a model of a shape with `tris` triangles and `near` placements may hold.

    ``clamp(10 x tris, 200, 2000)``, cut to the placement share ``max(60, 100000 // near)``
    when `near` is not 0; never below `tris`. A shape of lines and dots alone (`tris` 0) gets
    the floor, or its share.
    """
    full = min(max(SCALE * tris, FLOOR), CEILING)
    if near:
        full = min(full, max(SHARE_FLOOR, SHARE // near))
    return max(full, tris)


def budget_inputs(shapes_csv: Path) -> dict[int, tuple[int, int]]:
    """``(tris, near)`` by shape id from `shapes_csv`, for every row with a ``tris`` count."""
    with shapes_csv.open(newline="") as f:
        return {
            int(row["id"], 16): (int(row["tris"]), int(row["near"] or 0))
            for row in csv.DictReader(f)
            if row["tris"]
        }


@dataclass(frozen=True)
class Row:
    """One ``rows.toml`` row: the program drawing prop `id` and how to call it."""

    id: int
    #: Pack-relative path of the program, such as ``oneoffs/picnic_table.py``.
    program: str
    #: The program's function, called as ``entry(L=, W=, H=, budget=, **params)``.
    entry: str
    params: dict[str, Any]
    #: Quarter turns about up, the only turn the loader gives a sand3d model: 0 or 2.
    yaw: int
    #: The dataset object the program was adapted from, if any.
    adapted_from: str | None

    @property
    def glb(self) -> str:
        """The model's pack-relative path, ``glb/<id>.glb`` in lower-case hex."""
        return f"glb/{self.id:04x}.glb"


def read_rows(pack: Path) -> list[Row]:
    """`pack`'s rows: ``rows.toml``, then its ``rows/*.toml`` in file-name order.

    Raises:
        ValueError: when a row's yaw is not 0 or 2, or an id is given twice.
    """
    sources = [pack / "rows.toml"]
    rows_dir = pack / "rows"
    if rows_dir.is_dir():
        sources += sorted(rows_dir.glob("*.toml"), key=lambda path: path.name)
    rows: list[Row] = []
    seen: dict[int, str] = {}
    for path in sources:
        name = path.relative_to(pack).as_posix()
        for raw in tomllib.loads(path.read_text(encoding="utf-8")).get("row", []):
            row = Row(
                id=raw["id"],
                program=raw["program"],
                entry=raw["entry"],
                params=dict(raw.get("params", {})),
                yaw=raw.get("yaw", 0),
                adapted_from=raw.get("adapted_from"),
            )
            if row.yaw not in {0, 2}:
                raise ValueError(f"row {row.id:#06x}: yaw {row.yaw} is not 0 or 2")
            if row.id in seen:
                first = seen[row.id]
                if first == name:
                    raise ValueError(f"row {row.id:#06x} is given twice ({name})")
                raise ValueError(f"row {row.id:#06x} is given twice ({first}, {name})")
            seen[row.id] = name
            rows.append(row)
    return rows


def read_pack(pack: Path) -> dict[str, Any]:
    """`pack`'s ``PACK.toml``."""
    return tomllib.loads((pack / "PACK.toml").read_text(encoding="utf-8"))


def _sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def _imported_names(program: Path) -> list[str]:
    names: list[str] = []
    for node in ast.walk(ast.parse(program.read_bytes(), filename=str(program))):
        if isinstance(node, ast.Import):
            names.extend(alias.name for alias in node.names)
        elif isinstance(node, ast.ImportFrom):
            if node.level:
                raise ValueError(f"{program}: relative import; import from the pack root")
            module = node.module or ""  # level 0 always names a module
            names.append(module)
            names.extend(f"{module}.{alias.name}" for alias in node.names)
    return names


def imported_modules(program: Path, pack: Path) -> list[Path]:
    """The files of `pack` that `program` imports, transitively, with their packages' ``__init__``.

    A dotted name is tried as ``<dotted>.py`` and ``<dotted>/__init__.py`` under `pack`; a
    name outside the pack (``sand3d``, ``math``) is skipped.

    Raises:
        ValueError: on a relative import.
    """
    found: set[Path] = set()
    todo = [program]
    while todo:
        for name in _imported_names(todo.pop()):
            parts = name.split(".")
            candidates = [pack.joinpath(*parts[:i], "__init__.py") for i in range(1, len(parts))]
            candidates += [pack.joinpath(*parts).with_suffix(".py")]
            candidates += [pack.joinpath(*parts, "__init__.py")]
            for path in candidates:
                if path.is_file() and path not in found and path != program:
                    found.add(path)
                    todo.append(path)
    return sorted(found)


def box_mm(prop_id: int, open_dir: Path) -> tuple[float, float, float]:
    """Prop `prop_id`'s box as ``(W, L, H)`` millimetres, rounded to 0.1 mm, as the loader takes it.

    W is the box's x extent, L its z and H its y: the row's ``min``/``max`` when it has them,
    else its ``shapes.csv`` box with an axis thinner than 1e-6 m widened by 0.05 m each side
    (``island_features.rs`` ``default_box``; ``lift`` moves the box but keeps its size).

    Raises:
        ValueError: when the prop has no row, is a plane without its own box, or has no box.
    """
    rows = [row for _, row in open_props.read_rows(open_dir) if row.get("id") == prop_id]
    if not rows:
        raise ValueError(f"prop {prop_id:#06x} has no row under {open_dir}")
    row = rows[0]
    if "min" in row and "max" in row:
        lo, hi = row["min"], row["max"]
    elif "plane" in row:
        raise ValueError(f"prop {prop_id:#06x}: a plane row needs its own min and max")
    else:
        shape = open_props.read_shapes(open_dir).get(prop_id)
        if shape is None or not shape["min_x"]:
            raise ValueError(f"prop {prop_id:#06x}: no min/max and no shapes.csv box")
        lo = [float(shape[f"min_{a}"]) for a in "xyz"]
        hi = [float(shape[f"max_{a}"]) for a in "xyz"]
    spans = [b - a for a, b in zip(lo, hi, strict=True)]
    size = [s if s >= _THIN else s + 2 * _WIDEN for s in spans]
    return (round(size[0] * 1000, 1), round(size[2] * 1000, 1), round(size[1] * 1000, 1))


def program_hash(
    row: Row, pack: Path, box: tuple[float, float, float], budget: int, tools: Mapping[str, str]
) -> str:
    """SHA-256 hex over what a bake of `row` depends on.

    The program's path and bytes, each pack module it imports (:func:`imported_modules`), its
    entry, parameters and yaw, the box ``(W, L, H)`` mm, the triangle `budget` the bake hands
    it, the tool pins `tools` and :data:`BAKE_FORMAT`.
    """
    program = pack / row.program

    def entry(path: Path) -> list[str]:
        return [path.relative_to(pack).as_posix(), _sha256(path)]

    payload = {
        "program": entry(program),
        "modules": [entry(p) for p in imported_modules(program, pack)],
        "entry": row.entry,
        "params": row.params,
        "yaw": row.yaw,
        "box": [round(v, 1) for v in box],
        "budget": budget,
        "tools": {**tools, "bake_format": BAKE_FORMAT},
    }
    text = json.dumps(payload, sort_keys=True, separators=(",", ":"), ensure_ascii=True)
    return hashlib.sha256(text.encode()).hexdigest()


def read_hashes(path: Path) -> dict[str, tuple[str, str]]:
    """``HASHES.tsv`` as ``{model path: (sha256, program hash)}``; none when it is missing."""
    if not path.exists():
        return {}
    out = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        model, sha, program = line.split("\t")
        out[model] = (sha, program)
    return out


def write_hashes(path: Path, rows: Mapping[str, tuple[str, str]]) -> None:
    """Writes `rows` as ``HASHES.tsv``: sorted, tab-separated, LF, no header."""
    path.write_text(
        "".join(f"{m}\t{sha}\t{prog}\n" for m, (sha, prog) in sorted(rows.items())),
        encoding="utf-8",
        newline="\n",
    )


def _chunks(data: bytes) -> tuple[dict[str, Any], bytes]:
    magic, version, _ = struct.unpack_from("<III", data, 0)
    if magic != _GLB_MAGIC or version != 2:
        raise ValueError("not a glTF 2.0 binary")
    json_len, json_type = struct.unpack_from("<II", data, 12)
    if json_type != _JSON:
        raise ValueError("the first GLB chunk is not JSON")
    doc = json.loads(data[20 : 20 + json_len])
    rest = data[20 + json_len :]
    binary = b""
    if rest:
        bin_len, bin_type = struct.unpack_from("<II", rest, 0)
        if bin_type != _BIN:
            raise ValueError("the second GLB chunk is not BIN")
        binary = rest[8 : 8 + bin_len]
    return doc, binary


def _glb(doc: dict[str, Any], binary: bytes) -> bytes:
    text = json.dumps(doc, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    body = struct.pack("<II", len(text), _JSON) + text
    if binary:
        padded = binary + b"\0" * (-len(binary) % 4)
        body += struct.pack("<II", len(padded), _BIN) + padded
    return struct.pack("<III", _GLB_MAGIC, 2, 12 + len(body)) + body


Matrix = list[float]  # 4x4, column-major as glTF


def _mul(a: Matrix, b: Matrix) -> Matrix:
    return [sum(a[k * 4 + r] * b[c * 4 + k] for k in range(4)) for c in range(4) for r in range(4)]


def _local(node: Mapping[str, Any]) -> Matrix:
    if "matrix" in node:
        return [float(v) for v in node["matrix"]]
    tx, ty, tz = node.get("translation", [0.0, 0.0, 0.0])
    x, y, z, w = node.get("rotation", [0.0, 0.0, 0.0, 1.0])
    sx, sy, sz = node.get("scale", [1.0, 1.0, 1.0])
    rot = [
        1 - 2 * (y * y + z * z), 2 * (x * y + z * w), 2 * (x * z - y * w),
        2 * (x * y - z * w), 1 - 2 * (x * x + z * z), 2 * (y * z + x * w),
        2 * (x * z + y * w), 2 * (y * z - x * w), 1 - 2 * (x * x + y * y),
    ]  # fmt: skip
    cols = [rot[0:3], rot[3:6], rot[6:9]]
    m = []
    for col, s in zip(cols, (sx, sy, sz), strict=True):
        m += [v * s for v in col] + [0.0]
    return [*m, tx, ty, tz, 1.0]


def _positions(doc: Mapping[str, Any], binary: bytes, accessor: int) -> list[tuple[float, ...]]:
    acc = doc["accessors"][accessor]
    if acc.get("componentType") != 5126 or acc.get("type") != "VEC3":
        raise ValueError(f"accessor {accessor}: POSITION is not float VEC3")
    view = doc["bufferViews"][acc["bufferView"]]
    start = view.get("byteOffset", 0) + acc.get("byteOffset", 0)
    stride = view.get("byteStride", 12)
    return [struct.unpack_from("<3f", binary, start + i * stride) for i in range(acc["count"])]


def glb_extent(data: bytes) -> tuple[tuple[float, float, float], tuple[float, float, float]]:
    """The least and greatest corner of every ``POSITION`` of the GLB's default scene, in its
    node transforms (TRS or ``matrix``).

    Raises:
        ValueError: when the file is not a GLB or holds no vertex.
    """
    doc, binary = _chunks(data)
    lo = [math.inf] * 3
    hi = [-math.inf] * 3
    identity = [1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 1.0]
    todo = [(n, identity) for n in doc["scenes"][doc.get("scene", 0)]["nodes"]]
    while todo:
        index, parent = todo.pop()
        node = doc["nodes"][index]
        world = _mul(parent, _local(node))
        todo.extend((child, world) for child in node.get("children", []))
        if "mesh" not in node:
            continue
        for prim in doc["meshes"][node["mesh"]]["primitives"]:
            for x, y, z in _positions(doc, binary, prim["attributes"]["POSITION"]):
                p = [
                    world[r] * x + world[4 + r] * y + world[8 + r] * z + world[12 + r]
                    for r in range(3)
                ]
                lo = [min(a, b) for a, b in zip(lo, p, strict=True)]
                hi = [max(a, b) for a, b in zip(hi, p, strict=True)]
    if lo[0] == math.inf:
        raise ValueError("the GLB holds no vertex")
    return (lo[0], lo[1], lo[2]), (hi[0], hi[1], hi[2])


def _srgb(c: float) -> float:
    encoded = 12.92 * c if c <= 0.0031308 else 1.055 * c ** (1 / 2.4) - 0.055
    return round(min(max(encoded, 0.0), 1.0) * 255) / 255


def normalise_glb(data: bytes, scale: float, generator: str) -> bytes:
    """`data` as the pack commits it: each ``baseColorFactor`` RGB from linear to sRGB (our loader
    reads sRGB) quantised to 1/255, alpha kept; the scene roots under one node scaled by `scale`
    unless it is 1; ``asset.generator`` set to `generator`, ``asset.extras`` and
    ``asset.copyright`` dropped; the JSON compact in its own key order; BIN unchanged.
    """
    doc, binary = _chunks(data)
    for material in doc.get("materials", []):
        pbr = material.get("pbrMetallicRoughness", {})
        if "baseColorFactor" in pbr:
            rgba = pbr["baseColorFactor"]
            pbr["baseColorFactor"] = [_srgb(c) for c in rgba[:3]] + rgba[3:]
    if scale != 1:
        scene = doc["scenes"][doc.get("scene", 0)]
        doc["nodes"].append({"children": scene["nodes"], "name": "box", "scale": [scale] * 3})
        scene["nodes"] = [len(doc["nodes"]) - 1]
    asset = doc["asset"]
    asset.pop("extras", None)
    asset.pop("copyright", None)
    asset["generator"] = generator
    return _glb(doc, binary)


def table_text(rows: Sequence[Row]) -> str:
    """``data/open/packs/sand3d.toml``: one ``[[asset]]`` row per id, ascending."""
    out = [
        "# The sand3d pack's table (ADR 0069), after parts in the default pack order.",
        "# Written by `mise run bake-sand3d`; edit `assets/packs/sand3d/rows.toml` and `rows/`.",
        "",
        "# Each model is built in its box's orientation: only a row's yaw turns it.",
        "[pack]",
        "keep_orientation = true",
    ]
    for row in sorted(rows, key=lambda r: r.id):
        out += ["", "[[asset]]", f"id = {_hex(row.id)}"]
        out.append(f'models = ["sand3d/{row.glb}"]')
        if row.yaw:
            out.append(f"yaw = {row.yaw}")
    return "\n".join(out) + "\n"


def credits_lines(pack: Mapping[str, Any]) -> list[str]:
    """One Markdown bullet per ``[credits.<id>]`` of `pack` (``PACK.toml``), ids ascending."""
    lines = []
    table = pack.get("credits", {})
    for key in sorted(table, key=lambda k: int(k, 16)):
        c = table[key]
        ident = int(key, 16)
        lines.append(
            f'- `{_hex(ident)}` (`sand3d/glb/{ident:04x}.glb`): adapted from "{c["title"]}" by {c["author"]}'
            f" (<{c['url']}>), {c['licence']}, through the sand3d program `{c['object']}` of"
            f" Sandflow's {c['dataset'].split('/')[-1]} (<{c['dataset_url']}>),"
            f" {c['dataset_licence']}; modified: {c['changes']}."
        )
    return lines


def _hex(ident: int) -> str:
    return f"0x{ident:04X}"


def credits_markdown(pack: Mapping[str, Any], indent: str = "") -> str:
    """:func:`credits_lines`, each after `indent` and ending in a newline."""
    return "".join(f"{indent}{line}\n" for line in credits_lines(pack))


#: The indent of the credit list in ``NOTICE.md``, nested under the pack's bullet.
NOTICE_INDENT = "  "


def replace_marked_block(
    text: str, block: str, start: str = CREDITS_START, end: str = CREDITS_END
) -> str:
    """`text` with what lies between the lines `start` and `end` replaced by `block`.

    Raises:
        ValueError: naming a marker `text` lacks.
    """
    for marker in (start, end):
        if text.count(marker) != 1:
            raise ValueError(f"expected one {marker!r} line")
    head, rest = text.split(start, 1)
    inside, tail = rest.split(end, 1)
    indent = inside.rsplit("\n", 1)[-1]  # the end marker's own indent, kept
    return f"{head}{start}\n{block}{indent}{end}{tail}"


#: The first line of ``assets/packs/CREDITS.md``.
CREDITS_HEADER = (
    "<!-- Written by mise run bake-sand3d -- --credits from assets/packs/sand3d/PACK.toml;"
    " do not edit. -->"
)


def write_credits(root: Path) -> None:
    """Rewrites the sand3d credits in `root`'s ``NOTICE.md`` block and ``assets/packs/CREDITS.md``."""
    pack = read_pack(root / "assets/packs/sand3d")
    notice = root / "NOTICE.md"
    text = notice.read_text(encoding="utf-8")
    notice.write_text(replace_marked_block(text, credits_markdown(pack, NOTICE_INDENT)), "utf-8")
    page = f"{CREDITS_HEADER}\n\n{credits_markdown(pack)}"
    (root / "assets/packs/CREDITS.md").write_text(page, "utf-8")
