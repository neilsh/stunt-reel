"""Build the web player's open-assets zips into the site (#2136, ADR 0068, #2491, #2403).

Runs ``stunt-open-assets`` for the default fit, the fit of each pack alone and of each ``--lazy``
(film) pack's absence, divides the files with :func:`stunt_reel.open_assets.split` and writes
``<out>/open-assets-<sha256[:16]>.zip`` (the base), ``<out>/open-<PACK>-<sha256[:16]>.zip`` for
each film pack (fetched only for a film naming one of its ids) and
``<out>/open-<PACK>-order-<sha256[:16]>.zip`` for each pack that has files of its own to fetch
when the visitor orders the packs otherwise. Older zips in ``<out>`` are removed.
``--manifest`` is the JSON the player pages read at build: each zip's name, sha256 and size,
the credits the licences page lists, each film zip's prop ids (``lazy``) and the order zips
(``order``) and the packs the build has (``packs``).

Exit status: 0 built, 1 a file is unlicensed, unpinned or missing.

Usage: ``mise run open-assets``
"""

from __future__ import annotations

import argparse
import dataclasses
import json
import sys
from pathlib import Path
from typing import TYPE_CHECKING, Any

from stunt_reel.open_assets import OpenAssetsError, build, pack_ids, split_checkout, table_packs

if TYPE_CHECKING:
    from stunt_reel.open_assets import OpenAssetsZip


def _entry(built: OpenAssetsZip) -> dict[str, Any]:
    return {
        "name": built.name,
        "sha256": built.sha256,
        "bytes": len(built.data),
        "files": len(built.members),
        "credits": [dataclasses.asdict(c) for c in built.credits],
    }


def main(argv: list[str] | None = None) -> int:
    """Command-line entry point; returns the exit code."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--root", type=Path, default=Path(), help="the checkout")
    parser.add_argument(
        "--lazy",
        action="append",
        default=[],
        metavar="PACK",
        help="a film pack: its own zip, fetched only for a film naming one of its ids",
    )
    parser.add_argument("--out", type=Path, required=True, help="the site folder for the zips")
    parser.add_argument("--manifest", type=Path, required=True, help="the JSON to write")
    args = parser.parse_args(argv)
    try:
        parts = split_checkout(args.root, args.lazy)
        built = build(args.root, parts.base)
        lazy = [
            (pack, build(args.root, files, f"open-{pack}"), pack_ids(args.root, pack))
            for pack, files in parts.film.items()
        ]
        order = [
            (pack, build(args.root, files, f"open-{pack}-order"))
            for pack, files in parts.order.items()
        ]
    except OpenAssetsError as err:
        print(f"open-assets: {err}", file=sys.stderr)
        return 1
    zips = [built, *(z for _, z, _ in lazy), *(z for _, z in order)]
    args.out.mkdir(parents=True, exist_ok=True)
    for old in args.out.glob("open-*.zip"):
        if old.name not in {z.name for z in zips}:
            old.unlink()
    for z in zips:
        (args.out / z.name).write_bytes(z.data)
    manifest = _entry(built) | {
        "lazy": [_entry(z) | {"pack": pack, "ids": ids} for pack, z, ids in lazy],
        "order": [_entry(z) | {"pack": pack} for pack, z in order],
        "packs": ["generated", *table_packs(args.root)],
    }
    args.manifest.parent.mkdir(parents=True, exist_ok=True)
    args.manifest.write_text(json.dumps(manifest, indent=1) + "\n", encoding="utf-8", newline="\n")
    for z in zips:
        print(f"open-assets: {len(z.members)} files, {len(z.data):,} bytes -> {args.out / z.name}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
