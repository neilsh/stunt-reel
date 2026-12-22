"""Refresh or check ``fuzz/Cargo.lock``, the committed lockfile of the fuzz workspace.

``mise run fuzz-lock`` (no flag) seeds it from the root ``Cargo.lock``, so a crate both graphs
hold starts at the root's version, then has cargo drop what the fuzz graph does not use and add
what only it needs. ``--check``, a command of ``mise run deny``, exits non-zero and names that task
when cargo cannot use the lockfile with ``--locked``.
"""

from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

REFRESH = "mise run fuzz-lock"


def check(root: Path) -> int:
    """Return 0 when cargo can load *root*'s fuzz graph from its lockfile as written."""
    done = subprocess.run(
        ["cargo", "metadata", "--locked", "--format-version", "1"],  # noqa: S607
        cwd=root / "fuzz",
        stdout=subprocess.DEVNULL,
        check=False,
    )
    if done.returncode:
        print(
            "fuzz-lock: cargo could not use fuzz/Cargo.lock as written (its error is above). "
            f"If it is stale, run `{REFRESH}` and commit the file.",
            file=sys.stderr,
        )
    return done.returncode


def refresh(root: Path) -> int:
    """Rewrite *root*'s ``fuzz/Cargo.lock`` from its ``Cargo.lock``; on failure keep the old one."""
    lock = root / "fuzz" / "Cargo.lock"
    old = lock.read_bytes() if lock.exists() else None
    shutil.copyfile(root / "Cargo.lock", lock)
    done = subprocess.run(
        ["cargo", "update", "--workspace"],  # noqa: S607
        cwd=root / "fuzz",
        check=False,
    )
    if done.returncode:
        if old is None:
            lock.unlink()
        else:
            lock.write_bytes(old)
    return done.returncode


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--check", action="store_true", help="check instead of rewriting")
    args = parser.parse_args(argv)
    return check(ROOT) if args.check else refresh(ROOT)


if __name__ == "__main__":
    sys.exit(main())
