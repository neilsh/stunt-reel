"""Table of far stand-in shapes and the finer shapes their scene-tree nodes replace them with.

Unpacks ``PLAYONE.EXE``, walks its embedded scene tree and writes one row per far stand-in:
its id, relation to the finer shapes, the distinct finer shape ids and its placement count.
Game-derived functional data (``NOTICE.md``): ids and counts only.

Usage: mise run shape:tables -- far [--exe PLAYONE.EXE] [--out CSV]
"""

from __future__ import annotations

import argparse
import sys
from collections import Counter
from pathlib import Path

from stunt_reel import dataroot, far_shapes, scene_tree, unlzexe
from stunt_reel.dataroot import REPO_ROOT

#: The default executable under the data root.
DEFAULT_EXE = Path("playone-dist") / "PLAYONE.EXE"
#: Where the committed table sits in the checkout.
DEFAULT_OUT = REPO_ROOT / "data/open/far-shapes.csv"
#: What a missing public-assets kit needs fetched.
KIT_FETCH = "mise run public-assets -- fetch"
#: Relation order for the summary line.
RELATIONS = ("one", "copies", "group", "varies", "none")


def parse_args(argv: list[str] | None = None, prog: str | None = None) -> argparse.Namespace:
    """Parse command-line arguments."""
    parser = argparse.ArgumentParser(prog=prog, description=__doc__.splitlines()[0])
    parser.add_argument(
        "--exe",
        type=dataroot.data_path_arg,
        default=None,
        help="LZEXE 0.91 PLAYONE.EXE (default: the data root's playone-dist/PLAYONE.EXE)",
    )
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT, help="far-shapes CSV to write")
    return parser.parse_args(argv)


def main(argv: list[str] | None = None, prog: str | None = None) -> int:
    """Write the CSV and print the stand-in and relation counts; 0 on success."""
    args = parse_args(argv, prog)
    exe = args.exe or dataroot.data_root() / DEFAULT_EXE
    data = dataroot.read_data_file_or_report("far_shapes", exe)
    if data is None:
        print(f"[far-shapes] {KIT_FETCH} gets the file", file=sys.stderr)
        return 2
    try:
        image, _ = unlzexe.unpack(data)
        segment = scene_tree.tree_segment(bytes(image))
        rows = far_shapes.stand_ins(segment)
    except ValueError as exc:
        print(f"[far-shapes] {exc}", file=sys.stderr)
        return 1
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(far_shapes.to_csv(rows), encoding="utf-8", newline="\n")
    counts = Counter(row.relation for row in rows)
    summary = ", ".join(f"{counts[relation]} {relation}" for relation in RELATIONS)
    print(f"{len(rows)} stand-ins ({summary}) -> {args.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
