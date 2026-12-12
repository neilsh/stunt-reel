#!/usr/bin/env python3
"""Shrink the Kenney smoke-particles PNGs so their longer side is at most 128 px.

Usage: ``python python/scripts/resize_smoke.py SRC_DIR DST_DIR``. Every ``*.png`` in SRC_DIR
(the upstream pack files, as downloaded) is written to DST_DIR at the same name, aspect kept,
with Pillow's ``thumbnail`` (Lanczos) and an optimised PNG. The committed bytes in
``assets/packs/kenney/smoke-particles/`` are this script's output, pinned in ``HASHES.tsv``
(#2490, #2448). The island draws 64 px cels, so 128 px keeps a 2x margin.
"""

from __future__ import annotations

import argparse
from pathlib import Path

from PIL import Image

SIDE = 128


def resize(src: Path, dst: Path, side: int = SIDE) -> None:
    """Write *src* to *dst* with its longer side at most *side* px, aspect kept."""
    with Image.open(src) as opened:
        rgba = opened.convert("RGBA")
    rgba.thumbnail((side, side), Image.Resampling.LANCZOS)
    rgba.save(dst, format="PNG", optimize=True)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("src", type=Path, help="directory of upstream PNGs")
    parser.add_argument("dst", type=Path, help="directory to write the resized PNGs to")
    args = parser.parse_args(argv)
    args.dst.mkdir(parents=True, exist_ok=True)
    for src in sorted(args.src.glob("*.png")):
        resize(src, args.dst / src.name)
        print(f"{src.name}: {args.dst / src.name}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
