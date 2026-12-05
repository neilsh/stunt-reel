"""Zip the Blender .SET add-on in tools/blender-set to build/stunt_set.zip, on any OS."""

from __future__ import annotations

import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "tools" / "blender-set" / "stunt_set"
OUT = ROOT / "build" / "stunt_set.zip"


def main() -> None:
    """Write the add-on zip, skipping bytecode caches."""
    OUT.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(OUT, "w", zipfile.ZIP_DEFLATED) as zf:
        for path in sorted(SRC.rglob("*")):
            if path.is_file() and "__pycache__" not in path.parts:
                zf.write(path, path.relative_to(SRC.parent).as_posix())
    print(OUT)


if __name__ == "__main__":
    main()
