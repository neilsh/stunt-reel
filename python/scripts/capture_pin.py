#!/usr/bin/env python3
"""Hash a capture for its references.toml pin, or swap one into the store.

``digest`` prints a capture's content hash and the entry that would promote it
(``capture_digest.py``) and ``swap`` puts a finished ``--out`` capture into the film's store
capture (``capture_swap.py``).

Usage: ``mise run capture:pin -- {digest,swap} ARG...``; ``--help`` after a subcommand lists its
arguments.
"""

from __future__ import annotations

import sys
from pathlib import Path

from stunt_reel.subcommands import dispatch

#: Subcommand -> the script in this folder that takes the arguments after it.
SUBCOMMANDS = {"digest": "capture_digest", "swap": "capture_swap"}


def main(argv: list[str] | None = None) -> int:
    """Run the subcommand *argv* starts with; returns its exit code."""
    return dispatch(
        "capture_pin.py", __doc__.splitlines()[0], Path(__file__).parent, SUBCOMMANDS, argv
    )


if __name__ == "__main__":
    sys.exit(main())
