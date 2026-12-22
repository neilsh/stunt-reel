"""Run one of several scripts as a subcommand of one command."""

from __future__ import annotations

import argparse
import importlib
import sys
lazy from collections.abc import Mapping, Sequence


def dispatch(
    prog: str, description: str, scripts: Mapping[str, str], argv: Sequence[str] | None
) -> int:
    """Run ``scripts[argv[0]].main(argv[1:], prog=...)`` and return its exit code.

    *scripts* maps each subcommand to a script importable by name; argparse exits 2 on a
    missing or unknown subcommand.
    """
    args = list(sys.argv[1:] if argv is None else argv)
    parser = argparse.ArgumentParser(prog=prog, description=description)
    parser.add_argument("command", choices=scripts)
    command = parser.parse_args(args[:1]).command
    # Imported on demand, so one subcommand does not load what another needs.
    script = importlib.import_module(scripts[command])
    code: int = script.main(args[1:], prog=f"{prog} {command}")
    return code
