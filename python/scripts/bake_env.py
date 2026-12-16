#!/usr/bin/env python3
"""Set up build/bpy-venv with the verified bpy and sand3d wheels for the asset bakes (#2606).

Reads the version pins and wheel SHA-256s from assets/packs/sand3d/PACK.toml, checks both
downloads before uv runs, and creates build/bpy-venv when it is missing. Set
BAKE_PYTHON=$PWD/build/bpy-venv/bin/python after it (docs/howto/bake-the-sand3d-pack.md).
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from stunt_reel import bake_env

ROOT = Path(__file__).resolve().parents[2]
PACK_TOML = ROOT / "assets/packs/sand3d/PACK.toml"
VENV = ROOT / "build/bpy-venv"


def main() -> int:
    """Installs the pinned bpy and sand3d wheels into the venv; the exit status."""
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--venv", type=Path, default=VENV, help="the bake virtualenv")
    args = parser.parse_args()
    try:
        python = bake_env.install_venv(args.venv, PACK_TOML, sand3d=True)
    except bake_env.DigestMismatchError as error:
        sys.exit(f"bake_env: {error}")
    print(f"bake environment ready: {python}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
