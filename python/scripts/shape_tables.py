#!/usr/bin/env python3
"""Rewrite one committed shape table, one subcommand per tool.

``created`` rewrites the ``films_create`` column of ``shapes.csv`` (``films_create.py``), ``far``
the far stand-in table (``far_shapes.py``) and ``island`` the island placement census
(``island_shapes.py``), which with ``--update-near`` also rewrites ``shapes.csv``'s ``near``
column.

Usage: ``mise run shape:tables -- {created,far,island} ARG...``; ``--help`` after a subcommand
lists its arguments.
"""

from __future__ import annotations

import sys

from stunt_reel.subcommands import dispatch

#: Subcommand -> the script in this folder whose ``main`` takes the arguments that follow it.
SUBCOMMANDS = {
    "created": "films_create",
    "far": "far_shapes",
    "island": "island_shapes",
}


def main(argv: list[str] | None = None) -> int:
    """Run the subcommand *argv* starts with; returns its exit code."""
    return dispatch("shape_tables.py", __doc__.splitlines()[0], SUBCOMMANDS, argv)


if __name__ == "__main__":
    sys.exit(main())
