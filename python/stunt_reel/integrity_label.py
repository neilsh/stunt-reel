"""Whether a path carries a Low mandatory integrity label, read with ``icacls``.

No third-party imports, so plain-Python callers such as ``mise run init`` and ``ensure`` can use
it before any environment exists (``docs/windows-acl.md``). It reads labels and changes none.
"""

from __future__ import annotations

import subprocess
from typing import TYPE_CHECKING

from stunt_reel.dataroot import CACHE_DIRNAME, VENV_DIRNAME

if TYPE_CHECKING:
    from collections.abc import Iterable
    from pathlib import Path

#: Seconds to wait for ``icacls`` before treating the label as unknown.
ICACLS_TIMEOUT = 10


def low_mandatory_label(icacls_output: str) -> bool:
    """Whether *icacls_output*, from ``icacls``, reports a Low mandatory label."""
    return any(
        "Mandatory Label\\Low Mandatory Level" in line for line in icacls_output.splitlines()
    )


def has_low_label(path: Path) -> bool:
    """Whether ``icacls`` reports a Low mandatory label on *path*; an error, timeout or no label is not Low."""
    try:
        result = subprocess.run(  # noqa: S603 - fixed argv, icacls resolved from PATH
            ["icacls", str(path)],  # noqa: S607 - icacls from PATH
            capture_output=True,
            text=True,
            errors="replace",
            check=False,
            timeout=ICACLS_TIMEOUT,
        )
    except OSError, subprocess.TimeoutExpired:
        return False
    return result.returncode == 0 and low_mandatory_label(result.stdout)


def checkout_label_paths(primary: Path, checkout: Path) -> tuple[Path, ...]:
    """The paths a Low label breaks ``uv sync`` through, in probe order."""
    return (primary, primary / CACHE_DIRNAME / "uv", checkout / VENV_DIRNAME)


def shared_shim_paths(cache: Path) -> tuple[Path, ...]:
    """The shared cargo cache's shims a Low label stops cargo from using, in probe order.

    Mise runs the cache's ``rustup.exe`` when ``CARGO_HOME`` names that cache, so it is
    probed with ``cargo.exe``.
    """
    bin_dir = cache / "cargo" / "bin"
    return (bin_dir / "cargo.exe", bin_dir / "rustup.exe")


def first_low_label(paths: Iterable[Path]) -> Path | None:
    """The first of *paths* that exists and carries a Low label, or ``None``."""
    for path in paths:
        if path.exists() and has_low_label(path):
            return path
    return None


def low_label_message(path: Path) -> str:
    """The line naming *path* as Low-labelled, with where the owner repair is."""
    return (
        f"{path} carries Mandatory Label\\Low Mandatory Level; "
        "see docs/windows-acl.md (owner repair)"
    )
