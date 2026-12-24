"""Write the player release zip into the built site (#2428).

Packs the already-built player pages and the files they need into
``site/dist/player/stunt-reel-player-<sha256[:16]>.zip``, rewritten so a copy
served from any static host at any path runs, fetching the kit, the catalogue
and the films from the remote base; the deployed player page's release link
is pointed at the zip. Runs after ``mise run site`` and before
``mise run site-checksums``, which covers the zip too.

Exit status: 0 written, 1 a check failed or the zip could not be written.

Usage: ``mise run player-release [--dist DIR] [--base BASE] [--site-url URL] [--remote URL]``
"""

from __future__ import annotations

import argparse
import sys
import zipfile
from pathlib import Path

from stunt_reel.player_release import DEFAULT_BASE, DEFAULT_REMOTE, DEFAULT_SITE_URL, build


def main(argv: list[str] | None = None) -> int:
    """Command-line entry point; returns the exit code."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument(
        "--dist", type=Path, default=Path("site/dist"), help="the built site directory [site/dist]"
    )
    parser.add_argument("--base", default=DEFAULT_BASE, help="the site's base path [/stunt-reel/]")
    parser.add_argument(
        "--site-url",
        default=DEFAULT_SITE_URL,
        help="our site's URL [https://neilsh.github.io/stunt-reel/]",
    )
    parser.add_argument(
        "--remote", default=DEFAULT_REMOTE, help="where a copy fetches the kit and films from"
    )
    args = parser.parse_args(argv)
    repo = Path(__file__).resolve().parents[2]
    try:
        target = build(args.dist, repo, base=args.base, site_url=args.site_url, remote=args.remote)
    except (ValueError, OSError) as err:
        print(f"player-release: {err}", file=sys.stderr)
        return 1
    print(
        f"wrote {target} ({target.stat().st_size} bytes, {len(zipfile.ZipFile(target).namelist())} files)"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
