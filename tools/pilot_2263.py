"""Time the #2263 instancing pilot, switch off against on, on this machine's GPU.

Each span renders with the switch off and on, alternating which goes first; the report gives
the frame times, compares the two runs' pages and states each go/no-go line.

Branch only, not for merge.
Run from the primary checkout:
``mise exec -- uv run --no-project python <this file>``.
"""

import argparse
import csv
import hashlib
import os
import shutil
import statistics
import struct
import subprocess
import sys
import tempfile
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "build" / "scratch" / "pilot-2263"
SPANS = (100, 3500, 8600, 4300, 4508)  # tick 100, dense, densest, sparse, light
DENSE = (100, 3500, 8600)  # must get faster; the others must not get slower
MIN_GAIN = 30.0  # percent off a dense span's mean frame without the PNG
MAX_LOSS_MS = 0.2  # on a light or sparse span
MAX_PROP_BYTES = 64_000_000  # arena plus instance buffer
MAX_OPEN_RISE_MS = 100.0
ARMS = ("off", "on")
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


def png_pixels(path: Path) -> tuple[int, bytes]:
    """The channel count and pixel bytes of an 8-bit, non-interlaced RGB or RGBA PNG."""
    data = path.read_bytes()
    at, idat, width, channels = 8, b"", 0, 0
    while at < len(data):
        length, kind = struct.unpack(">I4s", data[at : at + 8])
        body = data[at + 8 : at + 8 + length]
        if kind == b"IHDR":
            width, _, depth, colour, _, _, interlace = struct.unpack(">IIBBBBB", body)
            if depth != 8 or colour not in (2, 6) or interlace:
                sys.exit(f"{path}: not an 8-bit non-interlaced RGB or RGBA PNG")
            channels = 3 if colour == 2 else 4
        elif kind == b"IDAT":
            idat += body
        at += length + 12
    raw, stride = zlib.decompress(idat), width * channels
    out, above = bytearray(), bytearray(stride)
    for start in range(0, len(raw), stride + 1):
        method, row = raw[start], bytearray(raw[start + 1 : start + 1 + stride])
        if method == 2:
            row = bytearray((v + b) & 255 for v, b in zip(row, above, strict=True))
        elif method:
            for i in range(stride):
                left = row[i - channels] if i >= channels else 0
                up, corner = above[i], above[i - channels] if i >= channels else 0
                if method == 1:
                    guess = left
                elif method == 3:
                    guess = (left + up) // 2
                else:
                    p = left + up - corner
                    pa, pb, pc = abs(p - left), abs(p - up), abs(p - corner)
                    guess = left if pa <= pb and pa <= pc else up if pb <= pc else corner
                row[i] = (row[i] + guess) & 255
        out += row
        above = row
    return channels, bytes(out)


def compare_pages(off: Path, on: Path, pages: dict) -> None:
    """Add one pair of page directories to *pages*, keep the worst differing pair, delete both."""
    names = sorted(p.name for p in off.glob("*.png"))
    if not names or names != sorted(p.name for p in on.glob("*.png")):
        sys.exit(f"{off.name}: the two runs wrote different page sets")
    for name in names:
        pair = (off / name, on / name)
        pages["compared"] += 1
        first, second = (hashlib.sha256(p.read_bytes()).digest() for p in pair)
        if first == second:
            continue
        (channels, a), (_, b) = (png_pixels(p) for p in pair)
        if len(a) != len(b):
            sys.exit(f"{off.name}/{name}: the two pages differ in size")
        moved = [
            max(abs(x - y) for x, y in zip(a[i : i + channels], b[i : i + channels], strict=True))
            for i in range(0, len(a), channels)
            if a[i : i + channels] != b[i : i + channels]
        ]
        if not moved:
            continue
        pages["differ"] += 1
        pages["pixels"] += len(moved)
        pages["channel"] = max(pages["channel"], *moved)
        if (len(moved), max(moved)) > pages["worst"]:
            pages["worst"] = (len(moved), max(moved))
            pages["worst_name"] = f"{off.name.removesuffix('-off')}/{name}"
            worst = OUT / "worst"
            worst.mkdir(exist_ok=True)
            for arm, page in zip(ARMS, pair, strict=True):
                shutil.copyfile(page, worst / f"{arm}.png")
    shutil.rmtree(off)
    shutil.rmtree(on)


def run(
    binary: Path, data: Path, size: str, start: int, args: argparse.Namespace, tag: str, arm: str
) -> tuple[dict, Path]:
    """Render one span once with the switch *arm*; return its figures and its pages."""
    width, height, extra = SIZES[size]
    name = f"{tag}-{size}-t{start}-{arm}"
    pages = OUT / "pages" / name
    shutil.rmtree(pages, ignore_errors=True)
    pages.mkdir(parents=True)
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
    env = dict(os.environ, STUNT_PILOT_CSV=str(table))
    env.pop("STUNT_PILOT_INSTANCING", None)
    env.pop("STUNT_PILOT_COUNT", None)  # the per-slice counters cost time inside the timers
    if arm == "on":
        env["STUNT_PILOT_INSTANCING"] = "1"
    done = subprocess.run(  # noqa: S603 - our own binary and fixed arguments
        command,
        cwd=ROOT,  # data/open is read from the working directory, so it must match the build
        check=False,
        env=env,
        capture_output=True,
        text=True,
        errors="replace",
    )
    log = done.stdout + done.stderr
    (OUT / f"{name}.log").write_text(log, encoding="utf-8")
    if done.returncode != 0:
        sys.exit(f"{name} failed:\n{log[-2000:]}")
    adapter = next(line for line in log.splitlines() if line.startswith("[pilot] adapter "))
    if adapter.endswith("(cpu true)") and not args.software_only:
        sys.exit(f"{name} ran on a CPU adapter, not a GPU: {adapter}")
    with table.open(encoding="utf-8", newline="") as handle:
        rows = list(csv.DictReader(handle))[SKIP:]

    def mean(column: str) -> float:
        return statistics.fmean(int(row[column]) for row in rows)

    def logged(label: str) -> float:
        line = next(line for line in log.splitlines() if line.startswith(f"[stuntreel] {label} "))
        return float(line.removeprefix(f"[stuntreel] {label} ").split()[0])

    frames = [(int(row["frame_ns"]) - int(row["sink_ns"])) / 1e6 for row in rows]
    result = {
        "adapter": adapter.removeprefix("[pilot] adapter "),
        "mean": statistics.fmean(frames),
        "p50": statistics.median(frames),
        "p95": statistics.quantiles(frames, n=20, method="inclusive")[18],
        "with_png": mean("frame_ns") / 1e6,
        "walk": mean("walk_ns") / 1e6,
        "restage": mean("restage_ns") / 1e6,
        "write": mean("write_ns") / 1e6,
        "partition": mean("partition_ns") / 1e6,
        "nodes": mean("instanced_nodes"),
        "meshes": mean("instanced_meshes"),
        "arena": max(int(row["arena_bytes"]) for row in rows),
        "instance": max(int(row["instance_bytes"]) for row in rows),
        "open": logged("timing renderer_open"),
        "rss": logged("memory peak"),
    }
    return result, pages


def report_lines(results: dict, pages: dict, args: argparse.Namespace) -> list[str]:
    """The tables and the go/no-go lines, each figure the median of its rounds."""
    medians = {
        key: {k: statistics.median(r[k] for r in runs) for k in runs[0] if k != "adapter"}
        for key, runs in results.items()
    }
    keys = sorted(
        {(size, start) for size, start, _ in medians}, key=lambda k: (k[0] != "320x200", k)
    )
    times_head = (
        "size      tick |  off mean    p50    p95 |   on mean    p50    p95 |  mean chg  "
        "with png off/on"
    )
    parts_head = (
        "size      tick arm |  walk partition restage  write |    nodes  meshes  arena B "
        "instance B  open ms  peak MiB"
    )
    lines = [
        "frame time without the PNG, ms",
        times_head,
    ]
    for size, start in keys:
        off, on = (medians[size, start, arm] for arm in ARMS)
        lines.append(
            f"{size:9} {start:5} | {off['mean']:9.2f} {off['p50']:6.2f} {off['p95']:6.2f} | "
            f"{on['mean']:9.2f} {on['p50']:6.2f} {on['p95']:6.2f} | "
            f"{100 * (on['mean'] / off['mean'] - 1):+8.1f}% {off['with_png']:8.2f}/"
            f"{on['with_png']:.2f}"
        )
    lines += [
        "",
        "parts, mean ms a frame, and what was instanced",
        parts_head,
    ]
    for size, start in keys:
        for arm in ARMS:
            m = medians[size, start, arm]
            lines.append(
                f"{size:9} {start:5} {arm:3} | {m['walk']:5.2f} {m['partition']:9.2f} "
                f"{m['restage']:7.2f} {m['write']:6.2f} | {m['nodes']:8.0f} {m['meshes']:7.0f} "
                f"{m['arena']:8.0f} {m['instance']:10.0f} {m['open']:8.0f} {m['rss']:9.1f}"
            )

    def pairs(wanted: tuple[int, ...]) -> list[tuple[str, dict, dict]]:
        return [
            (f"{size} t{start}", medians[size, start, "off"], medians[size, start, "on"])
            for size, start in keys
            if start in wanted
        ]

    def verdict(text: str, failed: list[str]) -> str:
        return f"{'FAIL' if failed else 'pass'}  {text}" + (
            f": {', '.join(failed)}" if failed else ""
        )

    counted = (
        f"pages compared {pages['compared']}, differing {pages['differ']}, differing pixels "
        f"{pages['pixels']}, largest channel difference {pages['channel']}"
    )
    every = pairs(SPANS)
    light = tuple(start for start in SPANS if start not in DENSE)
    lines += [
        "",
        "go/no-go"
        + (" (software adapter: the times decide nothing)" if args.software_only else ""),
        verdict(
            f"dense spans' mean falls by at least {MIN_GAIN:.0f}%",
            [n for n, off, on in pairs(DENSE) if on["mean"] > off["mean"] * (1 - MIN_GAIN / 100)],
        ),
        verdict(
            "dense spans' p95 does not rise",
            [n for n, off, on in pairs(DENSE) if on["p95"] > off["p95"]],
        ),
        verdict(
            f"light and sparse spans are at most {MAX_LOSS_MS} ms slower",
            [n for n, off, on in pairs(light) if on["mean"] > off["mean"] + MAX_LOSS_MS],
        ),
        verdict(
            f"arena plus instance buffer is at most {MAX_PROP_BYTES / 1e6:.0f} MB",
            [n for n, _, on in every if on["arena"] + on["instance"] > MAX_PROP_BYTES],
        ),
        verdict(
            "peak RSS does not rise",
            [
                f"{n} {on['rss'] - off['rss']:+.1f} MiB"
                for n, off, on in every
                if on["rss"] > off["rss"]
            ],
        ),
        verdict(
            f"renderer_open rises by at most {MAX_OPEN_RISE_MS:.0f} ms",
            [
                f"{n} {on['open'] - off['open']:+.0f} ms"
                for n, off, on in every
                if on["open"] > off["open"] + MAX_OPEN_RISE_MS
            ],
        ),
        verdict(
            "the pages match",
            [f"{pages['differ']} differ"] if pages["differ"] else [],
        ),
        "",
        counted,
    ]
    if pages["differ"]:
        lines.append(f"worst pair {pages['worst_name']}, saved in {OUT / 'worst'}")
    return lines


def main() -> None:
    """Build, run every span and print the table."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--ticks", type=int, default=100, help="frames per span")
    parser.add_argument("--rounds", type=int, default=3, help="rounds at each size")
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

    results: dict[tuple[str, int, str], list[dict]] = {}
    pages = {"compared": 0, "differ": 0, "pixels": 0, "channel": 0, "worst": (0, 0)}
    shutil.rmtree(OUT / "worst", ignore_errors=True)
    for round_index in range(args.rounds):
        turn = round_index % len(SPANS)
        for size in SIZES:
            for start in SPANS[turn:] + SPANS[:turn]:
                # Which arm goes first flips every round and between neighbouring spans.
                order = ARMS if (round_index + SPANS.index(start)) % 2 == 0 else ARMS[::-1]
                dirs = {}
                for arm in order:
                    sys.stdout.write(f"round {round_index + 1}: {size}, tick {start}, {arm}\n")
                    sys.stdout.flush()
                    tag = f"r{round_index + 1}"
                    result, dirs[arm] = run(binary, data, size, start, args, tag, arm)
                    results.setdefault((size, start, arm), []).append(result)
                compare_pages(dirs["off"], dirs["on"], pages)

    commit = subprocess.check_output([GIT, "rev-parse", "--short", "HEAD"], cwd=ROOT, text=True)  # noqa: S603 - fixed arguments
    adapters = sorted({r["adapter"] for runs in results.values() for r in runs})
    head = (
        f"commit {commit.strip()}; adapter {'; '.join(adapters)}; {args.ticks} ticks a span, "
        f"{args.rounds} rounds, detail 32"
    )
    report = "\n".join([head, "", *report_lines(results, pages, args)]) + "\n"
    (OUT / "report.txt").write_text(report, encoding="utf-8")
    sys.stdout.write(f"\n{report}\nSaved in {OUT / 'report.txt'}.\n")


if __name__ == "__main__":
    main()
