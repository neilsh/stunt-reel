#!/usr/bin/env python3
"""Set up build/bpy-venv with the verified bpy wheel for the asset bakes (#2606).

Reads the bpy pin and wheel SHA-256 from assets/packs/quantico-letters/PACK.toml, checks the
download before uv runs, and creates build/bpy-venv when it is missing. Set
BAKE_PYTHON=$PWD/build/bpy-venv/bin/python after it.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from stunt_reel import bake_env

ROOT = Path(__file__).resolve().parents[2]
PACK_TOML = ROOT / "assets/packs/quantico-letters/PACK.toml"
VENV = ROOT / "build/bpy-venv"


def main() -> int:
    """Installs the pinned bpy wheel into the venv; the exit status."""
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--venv", type=Path, default=VENV, help="the bake virtualenv")
    args = parser.parse_args()
    try:
        python = bake_env.install_venv(args.venv, PACK_TOML)
    except bake_env.DigestMismatchError as error:
        sys.exit(f"bake_env: {error}")
    print(f"bake environment ready: {python}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
