#!/usr/bin/env python3
"""Make or edit a film's `.ALL` archive, one subcommand per tool.

``make`` runs ``MAKEONE.EXE`` (``make_all.py``), ``pad`` adds chunks (``pad_all.py``),
``superset`` builds the archive of every stock shape (``superset_all.py``) and ``stub-sounds``
stubs the sound samples (``stub_sound_samples.py``).

Usage: ``mise run film:archive -- {make,pad,superset,stub-sounds} ARG...``; ``--help`` after a
subcommand lists its arguments.
"""

from __future__ import annotations

import sys
from pathlib import Path

from stunt_reel.subcommands import dispatch

#: Subcommand -> the script in this folder that takes the arguments after it.
SUBCOMMANDS = {
    "make": "make_all",
    "pad": "pad_all",
    "superset": "superset_all",
    "stub-sounds": "stub_sound_samples",
}


def main(argv: list[str] | None = None) -> int:
    """Run the subcommand *argv* starts with; returns its exit code."""
    return dispatch(
        "film_archive.py", __doc__.splitlines()[0], Path(__file__).parent, SUBCOMMANDS, argv
    )


if __name__ == "__main__":
    sys.exit(main())
