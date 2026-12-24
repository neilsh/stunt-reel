"""Write ``SHA256SUMS`` at the root of the built site (#2611).

Covers every file under the site directory except ``SHA256SUMS`` itself, in ``sha256sum``
format with paths relative to the site root and sorted by path.

Exit status: 0 written, 1 the directory is missing or the manifest could not be written.

Usage: ``mise run site-checksums -- [DIR]`` (default ``site/dist``)
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from stunt_reel.site_checksums import write_manifest


def main(argv: list[str] | None = None) -> int:
    """Command-line entry point; returns the exit code."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument(
        "directory",
        nargs="?",
        type=Path,
        default=Path("site/dist"),
        help="the built site directory [site/dist]",
    )
    args = parser.parse_args(argv)
    try:
        target, count = write_manifest(args.directory)
    except OSError as err:
        print(f"site-checksums: {err}", file=sys.stderr)
        return 1
    print(f"wrote {count} checksums -> {target}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
