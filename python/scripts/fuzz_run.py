"""Run the `fuzz/` cargo-fuzz targets on the stunt-core byte parsers for a fixed time each.

Each target's corpus starts as a copy of its synthetic seed fixtures from ``tests/fixtures/``
in ``target/fuzz/inputs/<target>/``; libFuzzer adds what it finds there, and a crashing input
lands in ``target/fuzz/artifacts/<target>/``. Nothing here is committed. Targets build with
debug assertions, so an arithmetic overflow panics as it does under ``cargo test``.

Needs a nightly toolchain and ``cargo-fuzz``; never part of CI or the gate (``docs/toolchain.md``).
Exits non-zero when a target crashes or the tools are missing.

Usage: ``mise run fuzz -- [--seconds 60] [--targets set,font]``
"""

from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ROOT / "tests" / "fixtures"
WORK = ROOT / "target" / "fuzz"

#: Each target in ``fuzz/fuzz_targets/`` and the synthetic fixtures that seed its corpus.
SEEDS: dict[str, tuple[str, ...]] = {
    "vfs": ("synthetic_minimal.res", "synthetic_minimal.all", "link_scen.res", "link_film.all"),
    "sod": (
        "synthetic_minimal.sod",
        "synthetic_block.sod",
        "synthetic_sphere.sod",
        "synthetic_tap.sod",
    ),
    "flm": (
        "synthetic_minimal.flm",
        "synthetic_timeline.flm",
        "synthetic_view_turn.flm",
        "link_film.flm",
    ),
    "set": ("synthetic_minimal.set", "synthetic_prop_gap.set"),
    "font": ("synthetic_pfont.bin",),
    "sprite": ("synthetic_sprite.bin",),
    "anchor": ("synthetic_anchors.bin",),
    "collision": ("synthetic_collision.sod",),
    "scenery": ("synthetic_cyclic.scn", "synthetic_walk_tree.bin", "synthetic_scenery.bin"),
    "regions": ("synthetic_minimal.res", "link_scen.res", "synthetic_minimal.all", "link_film.all"),
}


def seed_corpus(target: str) -> Path:
    """Copy ``target``'s seed fixtures into its corpus directory and return that directory."""
    corpus = WORK / "inputs" / target
    corpus.mkdir(parents=True, exist_ok=True)
    for name in SEEDS[target]:
        shutil.copyfile(FIXTURES / name, corpus / f"seed-{name}")
    return corpus


def fuzz_command(target: str, corpus: Path, seconds: int) -> list[str]:
    """The ``cargo +nightly fuzz run`` command for one time-boxed run of ``target``."""
    artifacts = WORK / "artifacts" / target
    artifacts.mkdir(parents=True, exist_ok=True)
    return [
        "cargo",
        "+nightly",
        "fuzz",
        "run",
        "--fuzz-dir",
        str(ROOT / "fuzz"),
        "--target-dir",
        str(WORK / "build"),
        "--sanitizer",
        "none",
        "--debug-assertions",
        target,
        str(corpus),
        "--",
        f"-max_total_time={seconds}",
        f"-artifact_prefix={artifacts}/",
    ]


def tools_missing() -> str | None:
    """Say what is missing when nightly or ``cargo-fuzz`` is not installed."""
    if shutil.which("cargo") is None:
        return "cargo is not on PATH"
    probe = subprocess.run(
        ["cargo", "+nightly", "fuzz", "--version"],  # noqa: S607 - cargo from PATH, as every task
        capture_output=True,
        text=True,
        check=False,
    )
    if probe.returncode != 0:
        return (
            "cargo-fuzz on a nightly toolchain is missing: run "
            "`rustup toolchain install nightly --profile minimal` and "
            "`cargo +nightly install cargo-fuzz --locked`"
        )
    return None


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--seconds", type=int, default=60, help="fuzzing time per target")
    parser.add_argument(
        "--targets", default=",".join(SEEDS), help="comma-separated targets (default: all)"
    )
    args = parser.parse_args(argv)
    targets = [t for t in args.targets.split(",") if t]
    unknown = [t for t in targets if t not in SEEDS]
    if unknown:
        print(
            f"fuzz: unknown target(s) {', '.join(unknown)}; known: {', '.join(SEEDS)}",
            file=sys.stderr,
        )
        return 2
    missing = tools_missing()
    if missing:
        print(f"fuzz: {missing}", file=sys.stderr)
        return 2
    crashed = []
    for target in targets:
        print(f"[fuzz] {target}: {args.seconds} s", flush=True)
        run = subprocess.run(  # noqa: S603 - fixed argv, known target
            fuzz_command(target, seed_corpus(target), args.seconds), check=False
        )
        if run.returncode != 0:
            crashed.append(target)
    if crashed:
        print(
            f"fuzz: crashed: {', '.join(crashed)}; inputs in {WORK / 'artifacts'}", file=sys.stderr
        )
        return 1
    print(f"fuzz: {len(targets)} target(s) ran {args.seconds} s each without a crash")
    return 0


if __name__ == "__main__":
    sys.exit(main())
