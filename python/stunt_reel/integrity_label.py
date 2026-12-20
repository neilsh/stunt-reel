"""Whether a path carries a Low mandatory integrity label, read with ``icacls``.

Standard library only, so plain-Python callers such as ``mise run init`` can use it
before any environment exists (``docs/windows-acl.md``).
"""

from __future__ import annotations

import subprocess
lazy from pathlib import Path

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
