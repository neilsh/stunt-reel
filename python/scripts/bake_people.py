#!/usr/bin/env python3
"""Bake the posed people with Blender, then refresh their lines in the Quaternius HASHES.tsv.

Usage: ``mise run bake-people -- [--ids 0x3B02,..] [--fit]``. Runs
``tools/bake-people/pose_people.py`` under ``$BAKE_PYTHON`` (a Python with the bpy 5.3.1 wheel)
or else ``blender -b``; ``--fit`` only prints pose values and writes nothing.

To set that Python up::

    mise exec -- uv run python python/scripts/bake_env.py
    export BAKE_PYTHON=$PWD/build/bpy-venv/bin/python

Exit status: the bake's; 2 when neither ``$BAKE_PYTHON`` nor ``blender`` is found.

The people go to ``assets/packs/quaternius/posed/<id>.glb``, posed from the Modular rigs by
``data/open/person_poses.toml``.
"""

from __future__ import annotations

import hashlib
import os
import shutil
import subprocess
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
SCRIPT = REPO_ROOT / "tools" / "bake-people" / "pose_people.py"
SPEC = REPO_ROOT / "data" / "open" / "person_poses.toml"
PACKS = REPO_ROOT / "assets" / "packs" / "quaternius"
OUT = PACKS / "posed"


def command(args: list[str]) -> list[str] | None:
    """The bake command line, or None when no Blender is found."""
    tail = [str(SPEC), str(OUT), *args]
    if python := os.environ.get("BAKE_PYTHON"):
        return [python, "-I", str(SCRIPT), *tail]
    if blender := shutil.which("blender"):
        return [blender, "-b", "--python", str(SCRIPT), "--", *tail]
    return None


def refresh_hashes(hashes: Path, packs: Path) -> None:
    """Rewrites the ``posed/`` lines of `hashes` from the files now under `packs`/posed."""
    kept = [
        line for line in hashes.read_text().splitlines() if line and not line.startswith("posed/")
    ]
    kept.extend(
        f"posed/{glb.name}\t{hashlib.sha256(glb.read_bytes()).hexdigest()}"
        for glb in sorted((packs / "posed").glob("*.glb"))
    )
    hashes.write_text("\n".join(sorted(kept)) + "\n")


def main(argv: list[str]) -> int:
    if "-h" in argv or "--help" in argv:
        print(__doc__)
        return 0
    cmd = command(argv)
    if cmd is None:
        print(
            "bake-people: set BAKE_PYTHON to a python with bpy 5.3.1, or put blender on PATH "
            "(python/scripts/bake_env.py makes build/bpy-venv/bin/python)"
        )
        return 2
    code = subprocess.run(cmd, check=False).returncode  # noqa: S603 - our own script and Blender
    if code == 0 and "--fit" not in argv:
        refresh_hashes(PACKS / "HASHES.tsv", PACKS)
    return code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
