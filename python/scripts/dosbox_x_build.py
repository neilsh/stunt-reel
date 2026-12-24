"""Build the pinned DOSBox-X for Linux, with its debugger, into the tool cache for `debug-x`.

`mise run dosbox-x-build [-- --force]` clones the release tag, checks it is the pinned commit,
runs upstream's `build-debug` (SDL1 and SDL_net built from the tree, `--enable-debug=heavy`)
and installs `src/dosbox-x` at `<cache>/dosbox-x/<version>/dosbox-x`, where
`stunt_reel.dbx.boot.dosbox_x_exe` finds it. It skips the build when that binary is there and
its stamp names the pinned commit. Upstream publishes no Linux binary to pin by checksum, so
the tag's commit is the pin. Exits 0 when the binary is in place, 1 when a step failed.

A build takes about 6 minutes on 4 CPUs.
"""

from __future__ import annotations

import argparse
import platform
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from stunt_reel import dataroot
from stunt_reel.dbx.boot import DOSBOX_X_VERSION, LINUX_BUILD_DIR

REPO: str = "https://github.com/joncampbell123/dosbox-x"
TAG: str = f"dosbox-x-v{DOSBOX_X_VERSION}"
#: The commit `TAG` named when it was pinned; a moved tag fails the build.
COMMIT: str = "b6abbd5980a885f5f310a4088c59a8688d1b116c"
STAMP: str = ".commit"


def install_dir() -> Path:
    """Where the built binary and its stamp go."""
    return dataroot.cache_root() / LINUX_BUILD_DIR


def is_current(directory: Path) -> bool:
    """Whether *directory* holds a binary built from `COMMIT`."""
    stamp = directory / STAMP
    return (
        (directory / "dosbox-x").is_file()
        and stamp.is_file()
        and (stamp.read_text(encoding="utf-8").strip() == COMMIT)
    )


def build(out: Path) -> None:
    """Clone, verify, build and install into *out*; raises `CalledProcessError` or `RuntimeError`."""
    with tempfile.TemporaryDirectory(prefix="dosbox-x-") as tmp:
        src = Path(tmp) / "src"
        git = shutil.which("git")
        if git is None:
            msg = "git is not on PATH"
            raise RuntimeError(msg)
        subprocess.run(  # noqa: S603 - fixed argv
            [git, "clone", "--depth", "1", "--branch", TAG, REPO, str(src)], check=True
        )
        head = subprocess.run(  # noqa: S603 - fixed argv
            [git, "-C", str(src), "rev-parse", "HEAD"],
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()
        if head != COMMIT:
            msg = f"{TAG} is {head}, not the pinned {COMMIT}"
            raise RuntimeError(msg)
        subprocess.run(["bash", "./build-debug"], cwd=src, check=True)  # noqa: S607 - bash from PATH
        out.mkdir(parents=True, exist_ok=True)
        shutil.copy2(src / "src" / "dosbox-x", out / "dosbox-x")
        (out / STAMP).write_text(COMMIT + "\n", encoding="utf-8")


def main(argv: list[str] | None = None) -> int:
    """Build unless current; see the module docstring for the exit codes."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--force", action="store_true", help="rebuild even when current")
    args = parser.parse_args(sys.argv[1:] if argv is None else argv)
    if platform.system() != "Linux":
        print("dosbox-x-build: Linux only; Windows uses mise's pinned release", file=sys.stderr)
        return 1
    out = install_dir()
    if is_current(out) and not args.force:
        print(f"{out / 'dosbox-x'} is current ({COMMIT[:12]})")
        return 0
    try:
        build(out)
    except (OSError, RuntimeError, subprocess.CalledProcessError) as exc:
        print(f"dosbox-x-build: {exc}", file=sys.stderr)
        return 1
    print(out / "dosbox-x")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
