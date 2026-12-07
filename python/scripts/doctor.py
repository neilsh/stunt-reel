#!/usr/bin/env python3
"""Check a checkout's tools and data, one line each, without starting or fetching anything.

Prints ``ok <name>`` or ``missing <name>: <reason>`` for dsh, blender, the lavapipe Vulkan
ICD, uv, and the data root's archives. ``uv`` is always required; ``--cloud`` also requires
dsh, the ICD and the archives. Without ``--cloud`` blender and the archives are
informational, and so is every other check but uv.

Usage: ``mise run doctor -- [--cloud]``

Exit status: 0 when every required check passes, 1 when one is missing.
"""

from __future__ import annotations

import argparse
import os
import shutil
import sys
from pathlib import Path

from stunt_reel import dataroot

#: The directories where Mesa installs its Vulkan ICD manifests, most local last.
ICD_DIRS = (
    Path("/usr/share/vulkan/icd.d"),
    Path("/etc/vulkan/icd.d"),
    Path("/usr/local/share/vulkan/icd.d"),
    Path.home() / ".local/share/vulkan/icd.d",
)


def find_icd() -> Path | None:
    """The lavapipe ICD manifest named by VK_ICD_FILENAMES or found under a usual Mesa path."""
    named = os.environ.get("VK_ICD_FILENAMES", "")
    for item in named.split(os.pathsep):
        candidate = Path(item)
        if candidate.is_file():
            return candidate
    for directory in ICD_DIRS:
        for candidate in sorted(directory.glob("lvp_icd*.json")):
            if candidate.is_file():
                return candidate
    return None


def check_executable(name: str) -> str | None:
    """Why executable *name* is missing from PATH, or ``None`` when it is there."""
    return None if shutil.which(name) is not None else f"{name} is not on PATH"


def check_icd() -> str | None:
    """Why the lavapipe ICD is missing, or ``None`` when :func:`find_icd` found one."""
    if find_icd() is not None:
        return None
    directories = ", ".join(str(directory) for directory in ICD_DIRS)
    return f"no lvp_icd*.json under {directories}, and VK_ICD_FILENAMES names none"


def check_archives() -> str | None:
    """Why the data root's archives are missing, or ``None`` when it exists and is not empty."""
    root = dataroot.data_root()
    try:
        if not root.is_dir():
            return f"{root} is missing"
        if not any(root.iterdir()):
            return f"{root} is empty"
    except OSError as err:
        return f"{root} cannot be read: {err}"
    return None


def main(argv: list[str] | None = None) -> int:
    """Print one line per check and return 1 when a required one is missing."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--cloud",
        action="store_true",
        help="require dsh, the lavapipe ICD and the archives, as a cloud session does",
    )
    args = parser.parse_args(argv)
    required = {"uv"}
    if args.cloud:
        required |= {"dsh", "vulkan-icd", "archives"}
    failed = False
    for name, reason in (
        ("dsh", check_executable("dsh")),
        ("blender", check_executable("blender")),
        ("vulkan-icd", check_icd()),
        ("uv", check_executable("uv")),
        ("archives", check_archives()),
    ):
        if reason is None:
            print(f"ok {name}")
            continue
        print(f"missing {name}: {reason}")
        if name in required:
            failed = True
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
