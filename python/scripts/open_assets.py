"""Build the web player's open-assets zip into the site (#2136, ADR 0068).

Reads the file list ``stunt-open-assets`` printed (``--files``), builds the checked, credited zip
with :mod:`stunt_reel.open_assets`, writes it as ``<out>/open-assets-<sha256[:16]>.zip`` (removing
older ones there) and writes ``--manifest``, the JSON the player page reads at build: the zip's
name, sha256 and size, and the credits its licences page lists.

Exit status: 0 built, 1 a file is unlicensed, unpinned or missing.

Usage: ``mise run open-assets`` (runs ``stunt-open-assets`` first)
"""

from __future__ import annotations

import argparse
import dataclasses
import json
import sys
from pathlib import Path

from stunt_reel.open_assets import OpenAssetsError, build


def main(argv: list[str] | None = None) -> int:
    """Command-line entry point; returns the exit code."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", type=Path, default=Path(), help="the checkout")
    parser.add_argument("--files", type=Path, required=True, help="stunt-open-assets' list")
    parser.add_argument("--out", type=Path, required=True, help="the site folder for the zip")
    parser.add_argument("--manifest", type=Path, required=True, help="the JSON to write")
    args = parser.parse_args(argv)
    files = [line for line in args.files.read_text(encoding="utf-8").splitlines() if line]
    try:
        built = build(args.root, files)
    except OpenAssetsError as err:
        print(f"open-assets: {err}", file=sys.stderr)
        return 1
    args.out.mkdir(parents=True, exist_ok=True)
    for old in args.out.glob("open-assets-*.zip"):
        if old.name != built.name:
            old.unlink()
    (args.out / built.name).write_bytes(built.data)
    manifest = {
        "name": built.name,
        "sha256": built.sha256,
        "bytes": len(built.data),
        "files": len(built.members),
        "credits": [dataclasses.asdict(c) for c in built.credits],
    }
    args.manifest.parent.mkdir(parents=True, exist_ok=True)
    args.manifest.write_text(json.dumps(manifest, indent=1) + "\n", encoding="utf-8", newline="\n")
    print(
        f"open-assets: {len(built.members)} files, {len(built.data):,} bytes -> {args.out / built.name}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
