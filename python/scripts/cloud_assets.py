"""Pack, upload or fetch the game archives Claude Code cloud sessions use (ADR 0039).

``pack`` builds each archive from the data root into ``target/cloud-assets/`` and rewrites its
pin in ``manifests/cloud-assets.toml``; commit that file. ``upload`` puts the packed archives
in the bucket with the owner's ``wrangler login``. ``stage`` puts packed archives a cloud session
made in the staging bucket with ``R2_STAGING_ACCESS_KEY_ID`` and ``R2_STAGING_SECRET_ACCESS_KEY``,
and ``promote`` copies them from there into the bucket with the owner's login (ADR 0071); both
need names. ``fetch`` downloads and unpacks each archive
its folder does not hold yet (ADR 0042), with the R2 key pair from ``R2_ACCOUNT_ID``, ``R2_ACCESS_KEY_ID`` and
``R2_SECRET_ACCESS_KEY``. ``status`` shows each pin, folder and packed file. ``verify`` downloads each pinned archive
into a temporary directory, checks its sha256 and unpacks it, never touching the data root, and
exits 1 if any fails. The others take archive
names, all by default except archives marked ``on_demand`` in the manifest, which only a name covers.

Exit status: 0 done, 1 an archive could not be handled or verified, 2 the R2 variables are unset.

Usage: ``mise run cloud-assets -- [--data-root DIR] pack|upload|stage|promote|fetch|status|verify
[ARCHIVE...]
[--replace-unmarked]``
"""

from __future__ import annotations

import argparse
import fnmatch
import os
import sys
from pathlib import Path

from stunt_reel import cloud_assets
from stunt_reel.dataroot import REPO_ROOT, data_root_flag
from stunt_reel.references import ReferenceCaptureError

#: Where ``pack`` writes and ``upload``, ``stage``, ``promote`` and ``status`` read the archives.
OUT_DIR = REPO_ROOT / "target" / "cloud-assets"


def _pack(manifest: cloud_assets.Manifest, names: list[str], root: Path) -> list[str]:
    """Packs *names* (all when empty) into OUT_DIR, rewriting the manifest after each; one line each."""
    lines = []
    for name in names or cloud_assets.default_names(manifest):
        before = cloud_assets.archive_named(manifest, name).bytes
        archive = cloud_assets.pack(manifest, name, root, OUT_DIR)
        manifest = cloud_assets.with_archive(manifest, archive)
        # Written after each archive, so a later failure keeps the pins already made.
        cloud_assets.MANIFEST_PATH.write_text(
            cloud_assets.manifest_text(manifest), encoding="utf-8", newline="\n"
        )
        size = archive.bytes or 0
        change = "new" if before is None else f"{size - before:+,} bytes"
        lines.append(f"packed {name}: {size:,} bytes ({change}) -> {archive.key}")
    return lines


def expand_names(manifest: cloud_assets.Manifest, patterns: list[str]) -> list[str]:
    """Each archive name *patterns* name, in manifest order; a pattern may hold ``*``, ``?`` or ``[``.

    Raises:
        CloudAssetsError: a pattern matches no archive, or a plain name is unknown.
    """
    names: list[str] = []
    for pattern in patterns:
        if not any(ch in pattern for ch in "*?["):
            cloud_assets.archive_named(manifest, pattern)  # refuses a typo before any work
            matched = [pattern]
        else:
            matched = [n for n in manifest.archives if fnmatch.fnmatchcase(n, pattern)]
            if not matched:
                raise cloud_assets.CloudAssetsError(f"no archive matches {pattern!r}")
        names += [n for n in matched if n not in names]
    return names


def main(argv: list[str] | None = None) -> int:
    """Command-line entry point; returns the exit code."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--data-root", type=Path, help="data root [STUNT_DATA_ROOT]")
    parser.add_argument(
        "command", choices=("pack", "upload", "stage", "promote", "fetch", "status", "verify")
    )
    parser.add_argument(
        "archives", nargs="*", help="archive names or patterns, e.g. 'captures-*' [all]"
    )
    parser.add_argument(
        "--replace-unmarked",
        action="store_true",
        help="fetch: also replace folders fetch did not write; a cloud session's data root only",
    )
    args = parser.parse_args(argv)
    try:
        failed = False
        root = data_root_flag(args.data_root)
        manifest = cloud_assets.read_manifest()
        args.archives = expand_names(manifest, args.archives)
        match args.command:
            case "pack":
                lines = _pack(manifest, args.archives, root)
            case "upload":
                lines = cloud_assets.upload(manifest, args.archives, OUT_DIR)
            case "stage" | "promote" if not args.archives:
                raise cloud_assets.CloudAssetsError(f"{args.command} needs archive names")
            case "stage":
                lines = cloud_assets.stage(manifest, args.archives, OUT_DIR, os.environ)
            case "promote":
                lines = cloud_assets.promote(manifest, args.archives, OUT_DIR)
            case "fetch":
                lines = cloud_assets.fetch(
                    manifest,
                    args.archives,
                    root,
                    os.environ,
                    replace_unmarked=args.replace_unmarked,
                )
            case "verify":
                lines, verified = cloud_assets.verify(manifest, args.archives, os.environ)
                failed = not verified
            case _:
                lines = cloud_assets.status(manifest, root, OUT_DIR)
    except cloud_assets.MissingCredentials as exc:
        print(f"cloud-assets: {exc}", file=sys.stderr)
        return 2
    except (cloud_assets.CloudAssetsError, ReferenceCaptureError, OSError) as exc:
        print(f"cloud-assets: {exc}", file=sys.stderr)
        return 1
    for line in lines:
        print(f"cloud-assets: {line}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
