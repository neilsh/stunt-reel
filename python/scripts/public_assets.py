"""Build, fetch or stage the handbook's free PLAYONE kit zip the project site serves (ADR 0067).

``build`` makes the zip from ``<data root>/corpus/stisldem`` and ``data/playone-dist/README.md``
into ``target/public-assets/``, rewrites the pin in ``manifests/public-assets.toml`` and prints
the owner's wrangler upload command to the private bucket; commit the manifest. ``fetch``
downloads the pinned zip, from the private bucket when ``R2_ACCOUNT_ID`` is set and from the
site with no credentials otherwise, re-verifies every recorded extracted-file sha256 before
skipping its folder, replaces a folder whose cache fails or lacks the record, and unpacks it
into ``<data root>/playone-dist/``. ``stage DIR`` writes the zip from the private bucket to
``DIR/<key>`` for the Pages deploy. ``status`` shows the pin and whether the data root holds
it.

Exit status: 0 done, 1 the kit could not be built, fetched or staged, 2 the R2 variables are
half set.

Usage: ``mise run public-assets -- [--data-root DIR] build|fetch|status|stage DIR``
"""

from __future__ import annotations

import argparse
import dataclasses
import hashlib
import os
import sys
from pathlib import Path, PurePosixPath

from stunt_reel import public_assets
from stunt_reel.cloud_assets import WRANGLER_VERSION, CloudAssetsError, MissingCredentials
from stunt_reel.dataroot import REPO_ROOT, corpus_root, data_root_flag

#: Where ``build`` writes the zip.
OUT_DIR = REPO_ROOT / "target" / "public-assets"


def main(argv: list[str] | None = None) -> int:
    """Command-line entry point; returns the exit code."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--data-root", type=Path, help="data root [STUNT_DATA_ROOT]")
    parser.add_argument("command", choices=("build", "fetch", "status", "stage"))
    parser.add_argument("dir", nargs="?", type=Path, help="stage: the site folder to write into")
    args = parser.parse_args(argv)
    if (args.command == "stage") != (args.dir is not None):
        parser.error("stage takes a DIR, and only stage does")
    root = data_root_flag(args.data_root)
    try:
        pin = public_assets.read_pin()
        if args.command == "build":
            data = public_assets.build_zip(corpus_root() / "stisldem")
            key = public_assets.key_for(data)
            out = OUT_DIR / PurePosixPath(key).name
            out.parent.mkdir(parents=True, exist_ok=True)
            out.write_bytes(data)
            pin = dataclasses.replace(
                pin, key=key, sha256=hashlib.sha256(data).hexdigest(), bytes=len(data)
            )
            public_assets.MANIFEST_PATH.write_text(
                public_assets.manifest_text(pin), encoding="utf-8", newline="\n"
            )
            print(f"built playone-dist: {len(data):,} bytes -> {out}")
            print(
                f"upload: npx wrangler@{WRANGLER_VERSION} r2 object put {pin.bucket}/{key} "
                f'--file "{out}" --content-type application/zip '
                "--remote"
            )
        elif args.command == "fetch":
            print(public_assets.fetch(pin, root, os.environ))
        elif args.command == "stage":
            if not os.environ.get("R2_ACCOUNT_ID"):
                print(
                    "public-assets: stage reads the private bucket; set R2_ACCOUNT_ID",
                    file=sys.stderr,
                )
                return 2
            out = args.dir / pin.key
            out.parent.mkdir(parents=True, exist_ok=True)
            out.write_bytes(public_assets.download(pin, args.dir, os.environ))
            print(f"staged playone-dist -> {out}")
        else:
            print(f"pin: {pin.key} ({pin.bytes:,} bytes) at {pin.url}")
            held = root / public_assets.INTO / public_assets.PIN_FILE
            print(f"data root: {held.read_text().strip() if held.is_file() else 'not fetched'}")
    except MissingCredentials as err:
        print(f"public-assets: {err}", file=sys.stderr)
        return 2
    except CloudAssetsError as err:
        print(f"public-assets: {err}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
