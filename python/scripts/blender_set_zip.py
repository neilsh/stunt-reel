"""Zip the Blender .SET add-on in tools/blender-set to build/stunt_set.zip, on any OS."""

from __future__ import annotations

import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "tools" / "blender-set" / "stunt_set"
OUT = ROOT / "build" / "stunt_set.zip"


def main() -> None:
    """Write the add-on zip, skipping bytecode caches; exit 1 if the source folder is missing."""
    if not SRC.is_dir():
        sys.exit(f"no add-on source at {SRC}")
    OUT.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(OUT, "w", zipfile.ZIP_DEFLATED) as zf:
        # A root directory entry lets Blender's installer find and replace an installed copy.
        zf.writestr(f"{SRC.name}/", "")
        for path in sorted(SRC.rglob("*")):
            if path.is_file() and "__pycache__" not in path.parts:
                zf.write(path, path.relative_to(SRC.parent).as_posix())
    print(OUT)


if __name__ == "__main__":
    if {"-h", "--help"} & set(sys.argv[1:]):
        print(__doc__)
        raise SystemExit(0)
    main()
