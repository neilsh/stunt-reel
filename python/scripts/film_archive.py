#!/usr/bin/env python3
"""Make or edit a film's `.ALL` archive, one subcommand per tool.

``make`` runs ``MAKEONE.EXE`` (``make_all.py``), ``pad`` adds chunks (``pad_all.py``),
``superset`` builds the archive of every stock shape (``superset_all.py``) and ``stub-sounds``
stubs the sound samples (``stub_sound_samples.py``).

Usage: ``mise run film:archive -- {make,pad,superset,stub-sounds} ARG...``; ``--help`` after a
subcommand lists its arguments.
"""

from __future__ import annotations

import argparse
import importlib
import sys

#: Subcommand -> the script in this folder whose ``main`` takes the arguments that follow it.
SUBCOMMANDS = {
    "make": "make_all",
    "pad": "pad_all",
    "superset": "superset_all",
    "stub-sounds": "stub_sound_samples",
}


def main(argv: list[str] | None = None) -> int:
    """Run the subcommand *argv* starts with; returns its exit code."""
    args = list(sys.argv[1:] if argv is None else argv)
    parser = argparse.ArgumentParser(prog="film_archive.py", description=__doc__.splitlines()[0])
    parser.add_argument("command", choices=SUBCOMMANDS)
    command = parser.parse_args(args[:1]).command
    # Imported on demand: `make` pulls in the emulator stack, which the others do not need.
    script = importlib.import_module(SUBCOMMANDS[command])
    code: int = script.main(args[1:], prog=f"film_archive.py {command}")
    return code


if __name__ == "__main__":
    sys.exit(main())
