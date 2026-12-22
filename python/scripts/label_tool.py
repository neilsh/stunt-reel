#!/usr/bin/env python3
"""Audit or sync the GitHub issue labels, one subcommand per tool.

``audit`` reports open issues whose labels drift from the triage invariants (``label_audit.py``)
and ``sync`` creates and updates the canonical labels (``label_sync.py``).
``labels.py`` in this folder is the label catalogue, hence this script's name.

Usage: ``mise run labels -- {audit,sync} ARG...``; ``--help`` after a subcommand lists its
arguments.
"""

from __future__ import annotations

import sys
from pathlib import Path

from stunt_reel.subcommands import dispatch

#: Subcommand -> the script in this folder that takes the arguments after it.
SUBCOMMANDS = {"audit": "label_audit", "sync": "label_sync"}


def main(argv: list[str] | None = None) -> int:
    """Run the subcommand *argv* starts with; returns its exit code."""
    return dispatch(
        "label_tool.py", __doc__.splitlines()[0], Path(__file__).parent, SUBCOMMANDS, argv
    )


if __name__ == "__main__":
    sys.exit(main())
