"""Build the web player's open-assets zips into the site (#2136, ADR 0068, #2491).

Reads the file list ``stunt-open-assets`` printed (``--files``), builds the checked, credited base
zip with :mod:`stunt_reel.open_assets` and writes it as ``<out>/open-assets-<sha256[:16]>.zip``.
Each ``--lazy PACK=LIST`` names a pack the player fetches only for a film that needs it and the
list of the full fit's files: the files in it but not in ``--files`` go in
``<out>/open-<PACK>-<sha256[:16]>.zip``. Older zips in ``<out>`` are removed. ``--manifest`` is
the JSON the player pages read at build: each zip's name, sha256 and size, the credits the
licences page lists, and each lazy zip's prop ids.

Exit status: 0 built, 1 a file is unlicensed, unpinned or missing.

Usage: ``mise run open-assets`` (runs ``stunt-open-assets`` first)
"""

from __future__ import annotations

import argparse
import dataclasses
import json
import sys
from pathlib import Path
from typing import TYPE_CHECKING, Any

from stunt_reel.open_assets import OpenAssetsError, build, pack_ids

if TYPE_CHECKING:
    from stunt_reel.open_assets import OpenAssetsZip


def _lines(path: Path) -> list[str]:
    return [line for line in path.read_text(encoding="utf-8").splitlines() if line]


def _entry(built: OpenAssetsZip) -> dict[str, Any]:
    return {
        "name": built.name,
        "sha256": built.sha256,
        "bytes": len(built.data),
        "files": len(built.members),
        "credits": [dataclasses.asdict(c) for c in built.credits],
    }


def _lazy(root: Path, spec: str, in_base: set[str]) -> tuple[str, OpenAssetsZip, list[int]]:
    """The pack ``--lazy`` *spec* names, its zip of the listed files not in *in_base*, its ids."""
    pack, _, listing = spec.partition("=")
    if not pack or not listing:
        raise OpenAssetsError(f"--lazy {spec!r} is not PACK=LIST")
    only = [f for f in _lines(Path(listing)) if f not in in_base]
    return pack, build(root, only, f"open-{pack}"), pack_ids(root, pack)


def main(argv: list[str] | None = None) -> int:
    """Command-line entry point; returns the exit code."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", type=Path, default=Path(), help="the checkout")
    parser.add_argument("--files", type=Path, required=True, help="the base fit's file list")
    parser.add_argument(
        "--lazy",
        action="append",
        default=[],
        metavar="PACK=LIST",
        help="a lazily fetched pack and the full fit's file list",
    )
    parser.add_argument("--out", type=Path, required=True, help="the site folder for the zips")
    parser.add_argument("--manifest", type=Path, required=True, help="the JSON to write")
    args = parser.parse_args(argv)
    base_files = _lines(args.files)
    in_base = set(base_files)
    try:
        built = build(args.root, base_files)
        lazy = [_lazy(args.root, spec, in_base) for spec in args.lazy]
    except OpenAssetsError as err:
        print(f"open-assets: {err}", file=sys.stderr)
        return 1
    zips = [built, *(z for _, z, _ in lazy)]
    args.out.mkdir(parents=True, exist_ok=True)
    for old in args.out.glob("open-*.zip"):
        if old.name not in {z.name for z in zips}:
            old.unlink()
    for z in zips:
        (args.out / z.name).write_bytes(z.data)
    manifest = _entry(built) | {
        "lazy": [_entry(z) | {"pack": pack, "ids": ids} for pack, z, ids in lazy]
    }
    args.manifest.parent.mkdir(parents=True, exist_ok=True)
    args.manifest.write_text(json.dumps(manifest, indent=1) + "\n", encoding="utf-8", newline="\n")
    for z in zips:
        print(f"open-assets: {len(z.members)} files, {len(z.data):,} bytes -> {args.out / z.name}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
