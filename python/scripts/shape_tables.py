#!/usr/bin/env python3
"""Rewrite a committed shape table, one subcommand per tool.

``created`` rewrites the ``films_create`` column of ``shapes.csv`` (``films_create.py``), ``far``
the far stand-in table (``far_shapes.py``) and ``island`` the island placement census
(``island_shapes.py``), which with ``--update-near`` also rewrites ``shapes.csv``'s ``near``
column.

Usage: ``mise run shape:tables -- {created,far,island} ARG...``; ``--help`` after a subcommand
lists its arguments.
"""

from __future__ import annotations

import sys
from pathlib import Path

from stunt_reel.subcommands import dispatch

#: Subcommand -> the script in this folder that takes the arguments after it.
SUBCOMMANDS = {
    "created": "films_create",
    "far": "far_shapes",
    "island": "island_shapes",
}


def main(argv: list[str] | None = None) -> int:
    """Run the subcommand *argv* starts with; returns its exit code."""
    return dispatch(
        "shape_tables.py", __doc__.splitlines()[0], Path(__file__).parent, SUBCOMMANDS, argv
    )


if __name__ == "__main__":
    sys.exit(main())
