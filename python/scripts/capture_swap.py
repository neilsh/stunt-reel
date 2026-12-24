"""Swap a finished ``--out`` capture into a film's store capture, keeping the one it replaces.

``capture-ref -- --out <dir>`` writes a capture beside the stored one and never replaces it. To
make that capture the film's one, its directory is swapped in here under the store's swap lock
(ADR 0028). The capture it replaces is not removed: it moves to
``<data root>/bench/<film slug>/pinned-<digest8>``, named by the first eight hex digits of its
:func:`stunt_reel.references.capture_digest`, so a rejected candidate can be swapped back. The
run directory is copied, not moved, so the run is left as it was.

Usage: ``mise run capture:pin -- swap vault-ctry <run dir>``. It prints the swap-back command.
"""

from __future__ import annotations

import argparse
import shutil
import sys
from typing import TYPE_CHECKING
lazy from pathlib import Path

from stunt_reel import capture_store, dataroot, parity_layout, references

if TYPE_CHECKING:
    from collections.abc import Sequence


def main(argv: Sequence[str] | None = None, root: Path | None = None) -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("film", help="film slug, e.g. vault-ctry")
    parser.add_argument("run", type=dataroot.data_path_arg, help="the finished capture directory")
    args = parser.parse_args(argv)

    store = dataroot.data_root() if root is None else root
    try:
        slug = parity_layout.require_slug(args.film)
        capture_store.check_outside(args.run, store / parity_layout.capture_root())
    except ValueError as exc:
        parser.error(str(exc))
    if capture_store.current(args.run) is None:
        parser.error(f"{args.run} is not a complete capture (no {capture_store.META_FILE})")

    target = store / parity_layout.frames_path(slug)
    bench = store / parity_layout.bench_path(slug)
    kept: list[Path] = []

    def keep_as(old: Path) -> Path:
        destination = bench / f"pinned-{references.capture_digest(old)[:8]}"
        kept.append(destination)
        return destination

    staged = capture_store.stage(target)
    try:
        shutil.copytree(args.run, staged, dirs_exist_ok=True)
        capture_store.publish(staged, target, keep_as=keep_as)
    except ValueError as exc:
        parser.error(str(exc))
    finally:
        capture_store.discard(staged)

    print(f"swapped {args.run} into {parity_layout.frames_path(slug).as_posix()}")
    if not kept:
        print("no capture was replaced, so none was kept aside")
    else:
        print(f"the replaced capture is kept at {kept[0]}")
        print(f"to swap it back: mise run capture:pin -- swap {slug} {kept[0]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
