"""Run one of several scripts as a subcommand of one command."""

from __future__ import annotations

import argparse
import subprocess
import sys
lazy from collections.abc import Mapping, Sequence
lazy from pathlib import Path


def run_script(script: Path, args: Sequence[str]) -> int:
    """Run *script* in its own process, since no script imports another (ADR 0061).

    Ctrl-C reaches both processes, so this waits for the script to finish its own cleanup.
    """
    with subprocess.Popen([sys.executable, str(script), *args]) as child:  # noqa: S603
        while True:
            try:
                return child.wait()
            except KeyboardInterrupt:
                continue


def dispatch(
    prog: str,
    description: str,
    folder: Path,
    scripts: Mapping[str, str],
    argv: Sequence[str] | None,
) -> int:
    """Run ``folder/<scripts[argv[0]]>.py`` with ``argv[1:]`` and return its exit code.

    argparse exits 2 on a missing or unknown subcommand.
    """
    args = list(sys.argv[1:] if argv is None else argv)
    parser = argparse.ArgumentParser(
        prog=prog, description=description, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("command", choices=scripts)
    script = folder / f"{scripts[parser.parse_args(args[:1]).command]}.py"
    return run_script(script, args[1:])
