"""Generate the Quantico Bold letter glyphs that `letter:<token>` props draw as (#2110).

Writes one .glb per token of `letters.rs` `LETTER_NAMES` into
`assets/packs/quantico-letters/Models/`: the glyph extruded straight with no bevel, burgundy front
and back faces, white sides, flat shaded, fitted to the unit box the block glyph fills.
Arrows are drawn here, as Quantico has none.

Runs itself again under Blender's `bpy` in `build/bpy-venv` (Python 3.13), made on first use
from the wheel whose SHA-256 `assets/packs/sand3d/PACK.toml` pins; the font is downloaded to
`build/fonts/` and checked against its pinned SHA-256.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import re
import subprocess
import sys
import tomllib
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LETTERS_RS = ROOT / "crates/stunt-core/src/world/open_model_gen/letters.rs"
PACK = ROOT / "assets/packs/quantico-letters"
BAKE_PACK = ROOT / "assets/packs/sand3d/PACK.toml"
VENV = ROOT / "build/bpy-venv"
FONT = ROOT / "build/fonts/Quantico-Bold.ttf"
FONT_URL = "https://raw.githubusercontent.com/google/fonts/main/ofl/quantico/Quantico-Bold.ttf"
BUDGET_BYTES = 4_000_000

# sRGB base colours, read by `load_glb` as sRGB and snapped to the island palette.
BURGUNDY = (0.50, 0.05, 0.14)
WHITE = (0.92, 0.92, 0.90)

SYMBOLS = {
    "excl": "!",
    "hash": "#",
    "dollar": "$",
    "percent": "%",
    "amp": "&",
    "lparen": "(",
    "rparen": ")",
    "star": "*",
    "plus": "+",
    "comma": ",",
    "minus": "-",
    "period": ".",
    "slash": "/",
    "colon": ":",
    "semicolon": ";",
    "less": "<",
    "equals": "=",
    "greater": ">",
    "question": "?",
    "at": "@",
    "backslash": "\\",
    "underscore": "_",
    "lbrace": "{",
    "rbrace": "}",
}

# Squared arrows pointing up, as (x, y) outlines in a unit square; the others turn this one.
ARROW_UP = [
    (0.35, 0.0),
    (0.65, 0.0),
    (0.65, 0.55),
    (0.95, 0.55),
    (0.5, 1.0),
    (0.05, 0.55),
    (0.35, 0.55),
]
ARROW_TURNS = {"arrow_up": 0, "arrow_left": 1, "arrow_down": 2, "arrow_right": 3}


def tokens() -> list[str]:
    """Every `letter:` token of `letters.rs`, in its order."""
    text = LETTERS_RS.read_text(encoding="utf-8")
    names = text.split("LETTER_NAMES", 1)[1].split("];", 1)[0]
    return re.findall(r'"letter:([^"]+)"', names)


def file_name(token: str) -> str:
    """The token's .glb name, distinct on a case-insensitive file system (`upper-A`, `lower-a`)."""
    if len(token) == 1 and token.isalpha():
        return f"{'upper' if token.isupper() else 'lower'}-{token}.glb"
    if len(token) == 1 and token.isdigit():
        return f"digit-{token}.glb"
    return f"{token}.glb"


def character(token: str) -> str | None:
    """The font character the token draws, or `None` for an arrow drawn here."""
    if token in ARROW_TURNS:
        return None
    return token if len(token) == 1 else SYMBOLS[token]


def snap(v: float) -> float:
    """`v` with float noise at the unit box's faces removed, so the box is exactly [0, 1]: the
    long-axis test that turns a model to its prop's box compares x and z extents exactly."""
    return 0.0 if abs(v) < 1e-5 else 1.0 if abs(v - 1.0) < 1e-5 else v


def download_font() -> bytes:
    """The pinned font's bytes from :data:`FONT_URL`."""
    with urllib.request.urlopen(FONT_URL) as response:
        return bytes(response.read())


def _fetch_font() -> None:
    """Writes a fresh download of the font to :data:`FONT`."""
    FONT.parent.mkdir(parents=True, exist_ok=True)
    FONT.write_bytes(download_font())


def _font_problem(pinned: str) -> str | None:
    """The hash error for :data:`FONT`, or ``None`` when its bytes match *pinned*."""
    digest = hashlib.sha256(FONT.read_bytes()).hexdigest()
    if digest == pinned:
        return None
    return f"{FONT}: sha256 {digest}, PACK.toml pins {pinned}"


def ensure_font() -> None:
    """Downloads the pinned font; a mismatched cached or fresh file is deleted and fetched once more."""
    pinned = tomllib.loads((PACK / "PACK.toml").read_text(encoding="utf-8"))["font"]["sha256"]
    if not FONT.is_file():
        _fetch_font()
    error = _font_problem(pinned)
    if error is not None:
        FONT.unlink(missing_ok=True)
        _fetch_font()
        error = _font_problem(pinned)
        if error is not None:
            FONT.unlink(missing_ok=True)
            sys.exit(error)


def ensure_venv() -> Path:
    """The bpy venv's Python, made with uv from the verified pinned wheel on first use."""
    # --in-bpy re-execs in build/bpy-venv, which has no stunt_reel package.
    from stunt_reel import bake_env  # noqa: PLC0415

    return bake_env.ensure_bpy_venv(VENV, BAKE_PACK)


def build(only: list[str]) -> None:
    """Writes the glyphs of `only` (every token when empty); runs inside bpy."""
    bpy = importlib.import_module("bpy")  # Blender's module, only in build/bpy-venv

    bmesh = importlib.import_module("bmesh")  # only importable once bpy is

    out = PACK / "Models"
    out.mkdir(parents=True, exist_ok=True)
    for token in only or tokens():
        bpy.ops.wm.read_factory_settings(use_empty=True)
        scene = bpy.context.scene
        materials = []
        for name, rgb in (("front", BURGUNDY), ("side", WHITE)):
            m = bpy.data.materials.new(name)
            bsdf = m.node_tree.nodes["Principled BSDF"]
            bsdf.inputs["Base Color"].default_value = (*rgb, 1.0)
            bsdf.inputs["Roughness"].default_value = 1.0
            materials.append(m)
        char = character(token)
        if char is None:
            curve = bpy.data.curves.new(token, "CURVE")
            curve.dimensions = "2D"
            curve.fill_mode = "BOTH"
            spline = curve.splines.new("POLY")
            turns = ARROW_TURNS[token]
            points = ARROW_UP
            for _ in range(turns):
                points = [(1.0 - y, x) for x, y in points]
            spline.points.add(len(points) - 1)
            for p, (x, y) in zip(spline.points, points, strict=True):
                p.co = (x, y, 0.0, 1.0)
            spline.use_cyclic_u = True
        else:
            curve = bpy.data.curves.new(token, "FONT")
            curve.body = char
            curve.font = bpy.data.fonts.load(str(FONT))
        curve.extrude = 0.1
        curve.bevel_depth = 0.0
        curve.resolution_u = 3
        obj = bpy.data.objects.new(token, curve)
        scene.collection.objects.link(obj)
        bpy.context.view_layer.objects.active = obj
        obj.select_set(True)
        bpy.ops.object.convert(target="MESH")
        obj = bpy.context.object
        me = obj.data
        bm = bmesh.new()
        bm.from_mesh(me)
        bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
        bmesh.ops.triangulate(bm, faces=bm.faces)
        # Fit to the unit box: glyph x and y to [0, 1], the extrusion to z in [0, 1].
        xs = [v.co.x for v in bm.verts]
        ys = [v.co.y for v in bm.verts]
        zs = [v.co.z for v in bm.verts]
        lo = (min(xs), min(ys), min(zs))
        span = tuple(
            max(h - low, 1e-6) for low, h in zip(lo, (max(xs), max(ys), max(zs)), strict=True)
        )
        bm.normal_update()
        for f in bm.faces:
            f.material_index = 0 if abs(f.normal.z) > 0.9 else 1
            f.smooth = False
        for v in bm.verts:
            x, y, depth = (snap((c - low) / s) for c, low, s in zip(v.co, lo, span, strict=True))
            # Blender's (x, y, z) is the glTF's (x, z, -y): the glyph stands up, extruded on z.
            v.co = (x, -depth, y)
        bm.normal_update()
        me.materials.clear()
        for m in materials:
            me.materials.append(m)
        bm.to_mesh(me)
        bm.free()
        bpy.ops.export_scene.gltf(
            filepath=str(out / file_name(token)),
            use_selection=True,
            export_apply=True,
            export_texcoords=False,
            export_normals=True,
            export_materials="EXPORT",
            export_extras=False,
        )


def write_hashes() -> None:
    """Rewrites the pack's `HASHES.tsv`: a SHA-256 per file but itself and `PACK.toml`."""
    files = sorted(
        p.relative_to(PACK).as_posix()
        for p in PACK.rglob("*")
        if p.is_file() and p.name not in {"HASHES.tsv", "PACK.toml"}
    )
    lines = [f"{f}\t{hashlib.sha256((PACK / f).read_bytes()).hexdigest()}\n" for f in files]
    (PACK / "HASHES.tsv").write_text("".join(lines), encoding="utf-8")


def main() -> None:
    """Parses arguments, sets up bpy and the font, then builds or checks the pack."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--only", default="", help="comma-separated tokens, e.g. A,g,arrow_up")
    size = parser.add_argument(
        "--check-size",
        "--check",
        dest="check",
        action="store_true",
        help="only check the pack's total size",
    )
    # --help shows only the new spelling. No stunt_reel.cli_args here: --in-bpy runs without it.
    size.option_strings = ["--check-size"]
    parser.add_argument("--in-bpy", action="store_true", help=argparse.SUPPRESS)
    args = parser.parse_args()
    only = [t for t in args.only.split(",") if t]
    if not args.check:
        if args.in_bpy:
            build(only)
        else:
            ensure_font()
            # Keep stunt_reel out of the --in-bpy branch, which runs in build/bpy-venv.
            from stunt_reel import bake_env  # noqa: PLC0415

            try:
                python = ensure_venv()
            except bake_env.DigestMismatchError as error:
                sys.exit(f"letter_glbs: {error}")
            subprocess.run([str(python), __file__, "--in-bpy", "--only", args.only], check=True)  # noqa: S603 - fixed arguments
            write_hashes()
    total = sum(p.stat().st_size for p in (PACK / "Models").glob("*.glb"))
    print(f"{PACK / 'Models'}: {total} bytes")
    if total > BUDGET_BYTES:
        sys.exit(f"over the {BUDGET_BYTES}-byte budget")


if __name__ == "__main__":
    main()
