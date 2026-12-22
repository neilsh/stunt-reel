"""One part of the Rust test coverage run, for a CI matrix (issue #1967).

``STUNT_GPU_PART=k/n`` names the part as ``test_rust.py`` reads it: ``0/n`` runs
``cargo test --workspace`` and ``k/n`` (``k >= 1``) runs the ``k``-th deal of the ``gpu`` tests.
This instruments that run with ``cargo llvm-cov show-env`` and writes the part's tracefile to
``target/coverage/lcov-part-<k>.info``; ``lcov_merge.py`` sums the parts into ``lcov.info``.
Unsharded local runs use ``mise run cov-rust`` instead.

Usage: ``python python/scripts/cov_rust_part.py`` (run by ``mise run cov-rust-part``).
"""

from __future__ import annotations

import os
import shlex
import shutil
import subprocess
import sys
from pathlib import Path

PART_ENV = "STUNT_GPU_PART"  # test_rust.py validates it

TARGET_DIR = Path("target") / "llvm-cov-target"
OUT_DIR = Path("target") / "coverage"
LLVM_COV = [shutil.which("cargo") or "cargo", "llvm-cov", "--locked"]
# As in the cov-rust task: drop integration test files and registry sources.
IGNORE = "crates.[a-z-]+.tests.|.registry.src."


def parse_env(text: str) -> dict[str, str]:
    """The ``KEY=value`` pairs of ``cargo llvm-cov show-env`` output, quotes removed."""
    env: dict[str, str] = {}
    for line in text.splitlines():
        key, sep, value = line.partition("=")
        if sep and key.strip():
            parts = shlex.split(value)
            env[key.strip()] = parts[0] if parts else ""
    return env


def main() -> int:
    if {"-h", "--help"} & set(sys.argv[1:]):
        print(__doc__)
        return 0
    part = os.environ.get(PART_ENV, "").strip().partition("/")[0]
    if not part.isdigit():
        raise SystemExit(f"{PART_ENV} is not k/n: use `mise run cov-rust` for a whole run")
    base = {**os.environ, "CARGO_TARGET_DIR": str(TARGET_DIR.resolve())}
    shown = subprocess.run(  # noqa: S603 - fixed cargo arguments
        [*LLVM_COV, "show-env"], env=base, capture_output=True, text=True, check=True
    )
    env = {**base, **parse_env(shown.stdout)}
    subprocess.run([*LLVM_COV, "clean", "--workspace"], env=env, check=True)  # noqa: S603
    test = subprocess.run(  # noqa: S603 - this repository's runner
        [sys.executable, str(Path(__file__).resolve().parent / "test_rust.py")],
        env=env,
        check=False,
    )
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    out = OUT_DIR / f"lcov-part-{part}.info"
    out.unlink(missing_ok=True)
    report = subprocess.run(  # noqa: S603 - fixed cargo arguments
        [
            *LLVM_COV,
            "report",
            "--ignore-filename-regex",
            IGNORE,
            "--lcov",
            "--output-path",
            str(out),
        ],
        env=env,
        check=False,
    )
    return test.returncode or report.returncode


if __name__ == "__main__":
    sys.exit(main())
