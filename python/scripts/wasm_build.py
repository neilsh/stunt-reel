"""Build one wasm crate and run wasm-bindgen over it, checking the CLI pin first (#2610).

Reads the exact ``wasm-bindgen`` version pinned in the workspace ``Cargo.toml`` and compares
it with ``wasm-bindgen --version`` on PATH before invoking the CLI (a mismatch fails with the
pinned install command).
With ``--reproducible`` (the film player only) the cargo build also gets a
``SOURCE_DATE_EPOCH`` derived from the ``HEAD`` commit and ``--remap-path-prefix`` flags for
the checkout and cargo home, so a clean build's bytes do not name where it was built.
The built wasm is found under ``CARGO_TARGET_DIR`` when set, else ``<root>/target``.

Exit status: 0 built, 1 a pin mismatch, a missing epoch source, or a failed build step.

Usage: ``mise run wasm-player`` / ``mise run wasm-plane``
"""

from __future__ import annotations

import argparse
import os
import subprocess
import sys
from pathlib import Path

from stunt_reel.wasm_build import (
    WasmBuildError,
    check_bindgen_cli,
    pinned_version,
    reproducible_env,
)


def _run(command: list[str], root: Path, env: dict[str, str]) -> None:
    """Run *command* in *root* with *env* over the process environment; raise on failure."""
    done = subprocess.run(command, cwd=root, env=env, check=False)  # noqa: S603 - our own cargo/bindgen
    if done.returncode != 0:
        raise WasmBuildError(f"{' '.join(command)}: exited {done.returncode}")


def main(argv: list[str] | None = None) -> int:
    """Command-line entry point; returns the exit code."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--root", type=Path, default=Path(), help="the checkout")
    parser.add_argument(
        "--package", required=True, help="the crate to build, e.g. stunt-player-wasm"
    )
    parser.add_argument(
        "--wasm", required=True, help="the built file name, e.g. stunt_player_wasm.wasm"
    )
    parser.add_argument("--out-dir", type=Path, required=True, help="wasm-bindgen's output folder")
    parser.add_argument(
        "--reproducible",
        action="store_true",
        help="set SOURCE_DATE_EPOCH from HEAD and remap checkout paths (the film player)",
    )
    args = parser.parse_args(argv)
    root = args.root.resolve()
    try:
        check_bindgen_cli(pinned_version(root / "Cargo.toml"))
        env = dict(os.environ)
        if args.reproducible:
            env.update(reproducible_env(root, env, subprocess.run))
            print(
                f"wasm-build: SOURCE_DATE_EPOCH={env['SOURCE_DATE_EPOCH']} RUSTFLAGS={env['RUSTFLAGS']}"
            )
        _run(
            [
                "cargo",
                "build",
                "--locked",
                "--release",
                "-p",
                args.package,
                "--target",
                "wasm32-unknown-unknown",
            ],
            root,
            env,
        )
        target = Path(env["CARGO_TARGET_DIR"]) if env.get("CARGO_TARGET_DIR") else root / "target"
        if not target.is_absolute():
            target = (root / target).resolve()
        built = target / "wasm32-unknown-unknown" / "release" / args.wasm
        out_dir = args.out_dir if args.out_dir.is_absolute() else root / args.out_dir
        _run(
            ["wasm-bindgen", "--target", "web", "--out-dir", str(out_dir), str(built)],
            root,
            env,
        )
    except WasmBuildError as err:
        print(f"wasm-build: {err}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
