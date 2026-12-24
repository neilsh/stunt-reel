"""Stage or check the community film scripts the project site serves (ADR 0070).

``stage DIR`` fetches the pinned ``corpus-community-films`` archive from the private bucket into
the data root (``R2_ACCOUNT_ID`` must be set) and writes each film ``data/films/catalogue.csv``
hosts and ``data/films/held.toml`` does not hold to ``DIR/films/v1/<id>.flm.gz``, checked by
hash. ``check URL`` fetches each of those objects from the site at ``URL`` and checks it
inflates to its hash. ``list`` prints how many films are hosted and held.

Exit status: 0 done, 1 a hosting rule broke, a file was missing or the site does not serve a
film intact, 2 the R2 variables are unset or half set.

Usage: ``mise run film-hosting -- [--data-root DIR] stage DIR|check URL|list``
"""

from __future__ import annotations

import argparse
import os
import sys
from pathlib import Path

from stunt_reel import cloud_assets, film_hosting
from stunt_reel.cloud_assets import CloudAssetsError, MissingCredentials
from stunt_reel.dataroot import data_root_flag


def main(argv: list[str] | None = None) -> int:
    """Command-line entry point; returns the exit code."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--data-root", type=Path, help="data root [STUNT_DATA_ROOT]")
    parser.add_argument("command", choices=("stage", "check", "list"))
    parser.add_argument("target", nargs="?", help="stage: the site folder; check: the site URL")
    args = parser.parse_args(argv)
    if (args.command == "list") != (args.target is None):
        parser.error("stage and check take one argument; list takes none")
    try:
        films = film_hosting.hosted_films()
        if args.command == "list":
            held = film_hosting.read_held()
            print(f"{len(films)} films hosted, {len(held)} on the held list")
        elif args.command == "stage":
            if not os.environ.get("R2_ACCOUNT_ID"):
                print(
                    "film-hosting: stage reads the private bucket; set R2_ACCOUNT_ID",
                    file=sys.stderr,
                )
                return 2
            root = data_root_flag(args.data_root)
            manifest = cloud_assets.read_manifest()
            archive = cloud_assets.archive_named(manifest, film_hosting.ARCHIVE)
            for line in cloud_assets.fetch(manifest, [archive.name], root, os.environ):
                print(line)
            count, size = film_hosting.stage(films, root / archive.into, Path(args.target))
            print(
                f"staged {count} films, {size:,} bytes gzipped -> "
                f"{Path(args.target) / film_hosting.OBJECT_DIR}"
            )
        else:
            problems = film_hosting.check_site(films, args.target)
            for line in problems:
                print(line, file=sys.stderr)
            if problems:
                print(
                    f"film-hosting: {len(problems)} of {len(films)} films not served intact",
                    file=sys.stderr,
                )
                return 1
            print(f"checked {len(films)} films at {args.target}: all intact")
    except MissingCredentials as err:
        print(f"film-hosting: {err}", file=sys.stderr)
        return 2
    except (CloudAssetsError, film_hosting.FilmHostingError) as err:
        print(f"film-hosting: {err}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
