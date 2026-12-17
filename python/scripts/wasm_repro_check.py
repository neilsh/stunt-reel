"""Compare two clean player builds' shipped artifacts byte for byte (#2610).

Hashes the film-player artifacts of each build — the post-bindgen wasm and JS glue under
``site/src/wasm/player``, every generated ``open-*.zip`` and ``open-assets.json`` — prints
both hash lists, and fails naming each artifact that differs or exists in one build only.
The compare covers the film player only; the plane toy carries no reproducibility claim.

Exit status: 0 identical, 1 a difference, a missing artifact tree, or a bad argument.

Usage: ``python python/scripts/wasm_repro_check.py <build A root> <build B root>``
"""

from __future__ import annotations

import sys
from pathlib import Path

from stunt_reel.wasm_build import WasmBuildError, artifact_hashes, compare_artifacts, hash_report


def main(argv: list[str] | None = None) -> int:
    """Command-line entry point; returns the exit code."""
    args = list(sys.argv[1:] if argv is None else argv)
    if len(args) != 2:
        print("wasm-repro-check: expected exactly two build roots", file=sys.stderr)
        return 1
    first_root, second_root = Path(args[0]), Path(args[1])
    try:
        first = artifact_hashes(first_root)
        second = artifact_hashes(second_root)
    except WasmBuildError as err:
        print(f"wasm-repro-check: {err}", file=sys.stderr)
        return 1
    print(hash_report("first:", first))
    print(hash_report("second:", second))
    problems = compare_artifacts(first, second)
    if problems:
        print("wasm-repro-check: builds differ:", file=sys.stderr)
        for problem in problems:
            print(f"  {problem}", file=sys.stderr)
        return 1
    print(f"wasm-repro-check: {len(first)} artifacts identical across both builds")
    return 0


if __name__ == "__main__":
    sys.exit(main())
