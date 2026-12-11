"""Bake one sand3d pack row to a raw GLB; run by ``python/scripts/bake_sand3d.py`` under bpy.

Usage: ``$BAKE_PYTHON -P -s bake.py PACK PROGRAM ENTRY OUT W L H BUDGET PARAMS_JSON SAND3D BPY``.
Calls ``ENTRY(L=, W=, H=, budget=, **params)`` from ``PACK/PROGRAM`` (millimetres; x W, y L,
z up H; ``budget`` the most triangles the model may hold)
and exports it with ``sand3d.export``; the driver checks and normalises the file.
Runs on Python 3.13 with the bpy wheel, so it imports nothing from ``stunt_reel``.
"""

import importlib.util
import json
import sys

import bpy  # first: the bpy wheel provides what sand3d imports
import sand3d as s3d


def main(argv: list[str]) -> None:
    pack, program, entry, out, w, length, h, budget, params, want_sand3d, want_bpy = argv
    if sys.flags.hash_randomization:
        sys.exit("bake.py: run with PYTHONHASHSEED=0")
    if (s3d.__version__, bpy.app.version_string) != (want_sand3d, want_bpy):
        sys.exit(
            f"bake.py: sand3d {s3d.__version__} and bpy {bpy.app.version_string}; "
            f"PACK.toml pins {want_sand3d} and {want_bpy}"
        )
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sys.path.insert(0, pack)
    spec = importlib.util.spec_from_file_location("sand3d_program", f"{pack}/{program}")
    if spec is None or spec.loader is None:
        sys.exit(f"bake.py: cannot load {program}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    model = getattr(module, entry)(
        L=float(length), W=float(w), H=float(h), budget=int(budget), **json.loads(params)
    )
    s3d.export(model, out)


if __name__ == "__main__":
    main(sys.argv[1:])
