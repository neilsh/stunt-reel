"""Write the Rust workspace's merged CycloneDX JSON SBOM to the built site (#2611).

Runs the pinned ``cargo-sbom`` over the workspace, checks the document is CycloneDX JSON listing
every workspace package, and writes it to the site root as ``sbom.cdx.json``.

Exit status: 0 written, 1 cargo-sbom failed or emitted an invalid SBOM.

Usage: ``mise run site-sbom -- [OUT]`` (default ``site/dist/sbom.cdx.json``)
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from stunt_reel.site_sbom import SbomError, write_sbom

#: The checkout root, from this script's path (python/scripts/site_sbom.py).
REPO_ROOT = Path(__file__).resolve().parents[2]


def main(argv: list[str] | None = None) -> int:
    """Command-line entry point; returns the exit code."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument(
        "out",
        nargs="?",
        type=Path,
        default=REPO_ROOT / "site" / "dist" / "sbom.cdx.json",
        help="the SBOM path to write [site/dist/sbom.cdx.json]",
    )
    parser.add_argument(
        "--project",
        type=Path,
        default=REPO_ROOT,
        help="the Cargo workspace directory [the checkout root]",
    )
    args = parser.parse_args(argv)
    try:
        document = write_sbom(args.project, args.out)
    except (SbomError, OSError) as err:
        print(f"site-sbom: {err}", file=sys.stderr)
        return 1
    components = len(document.get("components", []))
    print(f"wrote {components} components -> {args.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
