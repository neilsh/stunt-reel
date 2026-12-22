"""Time the #2263 pilot spans on this machine's GPU and print the go/no-go figures.

Branch only, not for merge.
Run from the primary checkout:
``mise exec -- uv run --no-project python <this file>``.
"""

import argparse
import csv
import os
import shutil
import statistics
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "build" / "scratch" / "pilot-2263"
SPANS = (100, 3500, 8600, 4300)  # tick 100, dense, densest, sparse
SIZES = {"320x200": (320, 200, ["--viewport-rows", "185"]), "1280x720": (1280, 720, [])}
SKIP = 5  # warm-up frames dropped from each run
GIT = shutil.which("git") or "git"
CARGO = shutil.which("cargo") or "cargo"


def primary_checkout() -> Path:
    """The primary checkout this worktree hangs off."""
    common = subprocess.check_output(  # noqa: S603 - fixed arguments
        [GIT, "rev-parse", "--path-format=absolute", "--git-common-dir"],
        cwd=ROOT,
        text=True,
    )
    return Path(common.strip()).parent


def build(primary: Path) -> Path:
    """Build the release binary of this checkout and return its path.

    The target directory is in the OS temp directory: a build script run from inside a
    checkout labelled Low integrity cannot write temp files (``docs/windows-acl.md``).
    """
    target = Path(tempfile.gettempdir()) / "stunt-reel-pilot-2263-target"
    env = dict(
        os.environ, CARGO_HOME=str(primary / ".cache" / "cargo"), CARGO_TARGET_DIR=str(target)
    )
    subprocess.run(  # noqa: S603 - fixed arguments
        [CARGO, "build", "--release", "--locked", "-p", "stunt-cli", "--bin", "stuntreel"],
        cwd=ROOT,
        env=env,
        check=True,
    )
    return target / "release" / ("stuntreel.exe" if os.name == "nt" else "stuntreel")


def run(
    binary: Path, data: Path, size: str, start: int, args: argparse.Namespace, tag: str
) -> dict:
    """Render one span once and return its per-frame figures."""
    width, height, extra = SIZES[size]
    name = f"{tag}-{size}-t{start}"
    pages = OUT / "pages" / name
    pages.mkdir(parents=True, exist_ok=True)
    table = OUT / f"{name}.csv"
    command = [
        str(binary),
        "--headless", str(data / "corpus/siarchive/Films/MultiFLM/SZilla/SZ3.FLM"),
        "--player", str(data / "builds/patch3/PLAYONE.EXE"),
        "--force-open-models", "--look", "modern", "--scenery-detail", "32",
        "--width", str(width), "--height", str(height), *extra,
        "--at-ticks", ",".join(str(t) for t in range(start, start + args.ticks)),
        "--out-dir", str(pages), "--report-timing", "--report-memory",
    ]  # fmt: skip
    if args.software_only:
        command.append("--software-only")
    done = subprocess.run(  # noqa: S603 - our own binary and fixed arguments
        command,
        cwd=ROOT,  # data/open is read from the working directory, so it must match the build
        check=False,
        env=dict(os.environ, STUNT_PILOT_CSV=str(table)),
        capture_output=True,
        text=True,
        errors="replace",
    )
    log = done.stdout + done.stderr
    (OUT / f"{name}.log").write_text(log, encoding="utf-8")
    for page in pages.glob("*"):
        page.unlink()
    pages.rmdir()
    if done.returncode != 0:
        sys.exit(f"{name} failed:\n{log[-2000:]}")
    adapter = next(line for line in log.splitlines() if line.startswith("[pilot] adapter "))
    if adapter.endswith("(cpu true)") and not args.software_only:
        sys.exit(f"{name} ran on a CPU adapter, not a GPU: {adapter}")
    with table.open(encoding="utf-8", newline="") as handle:
        rows = list(csv.DictReader(handle))[SKIP:]

    def mean(column: str) -> float:
        return statistics.fmean(int(row[column]) for row in rows) / 1e6

    frame, walk, restage = mean("frame_ns"), mean("walk_ns"), mean("restage_ns")
    write, png = mean("write_ns"), mean("sink_ns")
    return {
        "adapter": adapter.removeprefix("[pilot] adapter "),
        "frame": frame,
        "walk": walk,
        "restage": restage,
        "write": write,
        "png": png,
        "share": 100 * (walk + restage) / frame,
        "share_no_png": 100 * (walk + restage) / (frame - png),
        "with_write": 100 * (walk + restage + write) / (frame - png),
    }


def main() -> None:
    """Build, run every span and print the table."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--ticks", type=int, default=100, help="frames per span")
    parser.add_argument("--rounds", type=int, default=3, help="rounds at 320x200")
    parser.add_argument(
        "--software-only", action="store_true", help="lavapipe or WARP, for a dry run"
    )
    args = parser.parse_args()
    if args.ticks <= SKIP:
        parser.error(f"--ticks must be over {SKIP}")

    primary = primary_checkout()
    data = Path(os.environ.get("STUNT_DATA_ROOT") or f"{primary}.data")
    OUT.mkdir(parents=True, exist_ok=True)
    binary = build(primary)

    results: dict[tuple[str, int], list[dict]] = {}
    for size, rounds in (("320x200", args.rounds), ("1280x720", 1)):
        for round_index in range(rounds):
            turn = round_index % len(SPANS)
            for start in SPANS[turn:] + SPANS[:turn]:
                sys.stdout.write(f"round {round_index + 1}: {size}, tick {start}\n")
                sys.stdout.flush()
                result = run(binary, data, size, start, args, f"r{round_index + 1}")
                results.setdefault((size, start), []).append(result)

    commit = subprocess.check_output([GIT, "rev-parse", "--short", "HEAD"], cwd=ROOT, text=True)  # noqa: S603 - fixed arguments
    adapters = sorted({r["adapter"] for runs in results.values() for r in runs})
    lines = [
        f"commit {commit.strip()}; adapter {'; '.join(adapters)}; {args.ticks} ticks a span, detail 32",
        "size      tick  frame  walk  restage  write   png | walk+restage  (no png)  +write (no png)",
    ]
    for (size, start), runs in results.items():
        m = {k: statistics.median(r[k] for r in runs) for k in runs[0] if k != "adapter"}
        lines.append(
            f"{size:9} {start:5} {m['frame']:6.1f} {m['walk']:5.1f} {m['restage']:8.1f} "
            f"{m['write']:6.1f} {m['png']:5.1f} | {m['share']:11.1f}% {m['share_no_png']:8.1f}% "
            f"{m['with_write']:14.1f}%"
        )
    report = "\n".join(lines) + "\n"
    (OUT / "report.txt").write_text(report, encoding="utf-8")
    sys.stdout.write(f"\n{report}\nSaved in {OUT / 'report.txt'} (times in ms a frame).\n")


if __name__ == "__main__":
    main()
