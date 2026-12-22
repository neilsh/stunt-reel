#!/usr/bin/env python3
"""Read one part of PLAYONE.EXE's scene tree, one subcommand per tool.

``ground`` compares its Ground polygons with ``MAP.BIN`` (``scene_ground.py``), ``patches`` looks
for other routes to the patches it lacks (``scene_patches.py``), ``walk`` replays a film slot
through the scenery draw walk (``scene_walk.py``) and ``polygons`` lists the ``GVPOLY`` polygons
in a debug-x log (``gvpoly_stream.py``).

Usage: ``mise run exe:scene -- {ground,patches,walk,polygons} ARG...``; ``--help`` after a
subcommand lists its arguments.
"""

from __future__ import annotations

import sys
from pathlib import Path

from stunt_reel.subcommands import dispatch

#: Subcommand -> the script in this folder that takes the arguments after it.
SUBCOMMANDS = {
    "ground": "scene_ground",
    "patches": "scene_patches",
    "walk": "scene_walk",
    "polygons": "gvpoly_stream",
}


def main(argv: list[str] | None = None) -> int:
    """Run the subcommand *argv* starts with; returns its exit code."""
    return dispatch(
        "exe_scene.py", __doc__.splitlines()[0], Path(__file__).parent, SUBCOMMANDS, argv
    )


if __name__ == "__main__":
    sys.exit(main())
