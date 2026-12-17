#!/usr/bin/env python3
"""Check a checkout's tools and data, one line each, without starting or fetching anything.

Prints ``ok <name>`` or ``missing <name>: <reason>`` for dsh, blender, the lavapipe Vulkan
ICD, uv, cargo and the data root's archives. ``uv`` is always required; ``cargo`` fails only
on Windows when its selected executable cannot use the shared cargo cache's low-integrity
``bin`` shim, in both plain and ``--cloud`` modes, and never fails when cargo is not on
PATH. ``--cloud`` also requires dsh, the ICD and the archives. Without ``--cloud`` blender
and the archives are informational, and so is every other check but uv.

Usage: ``mise run doctor -- [--cloud]``

Exit status: 0 when every required check passes, 1 when one is missing or the shared cargo
shim carries a Low integrity label.
"""

from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
from pathlib import Path

from stunt_reel import dataroot

#: Whether this host is Windows; a seam for tests.
IS_WINDOWS = sys.platform == "win32"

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


def low_mandatory_label(icacls_output: str) -> bool:
    """Whether *icacls_output*, from ``icacls``, reports a Low mandatory label."""
    return any(
        "Mandatory Label\\Low Mandatory Level" in line for line in icacls_output.splitlines()
    )


def _shared_cargo_shim() -> Path | None:
    """The first Low-labelled shim in the shared cache's bin, or ``None``."""
    if not IS_WINDOWS:
        return None
    bin_dir = dataroot.cache_root() / "cargo" / "bin"
    # Mise runs the shared cache's rustup.exe when CARGO_HOME names that cache
    # in mise's own environment, so probe it as well as cargo.exe.
    for name in ("cargo.exe", "rustup.exe"):
        shim = bin_dir / name
        if shim.is_file() and _has_low_label(shim):
            return shim
    return None


def _has_low_label(shim: Path) -> bool:
    """Whether ``icacls`` reports a Low mandatory label on *shim*; an error or no label is not Low."""
    try:
        result = subprocess.run(  # noqa: S603 - fixed argv, icacls resolved from PATH
            ["icacls", str(shim)],  # noqa: S607 - icacls from PATH
            capture_output=True,
            text=True,
            errors="replace",
            check=False,
        )
    except OSError:
        return False
    return result.returncode == 0 and low_mandatory_label(result.stdout)


def check_cargo() -> tuple[bool, str]:
    """Whether the cargo check fails, and its diagnostic line, naming the selected cargo."""
    cargo = shutil.which("cargo")
    if cargo is None:
        return False, "missing cargo: cargo is not on PATH"
    shim = _shared_cargo_shim()
    if shim is not None:
        return True, (
            f"missing cargo: {cargo} cannot use shared shim {shim} "
            "(Mandatory Label\\Low Mandatory Level); repair: docs/windows-acl.md"
        )
    return False, f"ok cargo: {cargo}"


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
    ):
        if reason is None:
            print(f"ok {name}")
            continue
        print(f"missing {name}: {reason}")
        if name in required:
            failed = True
    cargo_failed, cargo_line = check_cargo()
    print(cargo_line)
    failed = failed or cargo_failed
    archives_reason = check_archives()
    if archives_reason is None:
        print("ok archives")
    else:
        print(f"missing archives: {archives_reason}")
        if "archives" in required:
            failed = True
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
