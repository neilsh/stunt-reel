"""Count the standard instruction-count spans on a baseline and a new build, in parallel.

Usage::

    mise run icount -- --suite --out work/2026-11/<issue>_<slug> \\
        --baseline build/old --new build/new [--repeats 3] [--jobs 3]

Runs ``mise run icount``'s counting (``python/scripts/icount.py``) on each span of :data:`SPANS`,
one thread a span so the spans run at once, then prints per span the change outside glibc's
allocator against the baseline's repeat range and the measured spread, and a verdict
(``docs/howto/count-a-renders-instructions.md`` § 2). Exit 0 when every run counted and the
stores match, 1 on a failed run or a store that differs, 2 on a refusal.

The spans are LOCATION 3680..=3709, INTRO 2500..=2529 and INTRO 1350..=1379. This is the
standard cloud check for a CPU-side performance change.
"""

from __future__ import annotations

import argparse
import csv
import statistics
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from pathlib import Path

from stunt_reel import dataroot

#: The suite's multiple of the larger of a span's baseline repeat range and its measured spread.
THRESHOLD_MULTIPLE = 3.0


@dataclass(frozen=True)
class Span:
    """One standard span: its film, its ticks and the larger of two six-run outside-allocator spreads (research/render-perf/lavapipe-instruction-counts.md § 7)."""

    film: str
    ticks: str
    spread_pct: float


SPANS = (
    Span("LOCATION", "3680..=3709", 0.006),
    Span("INTRO", "2500..=2529", 0.026),
    Span("INTRO", "1350..=1379", 0.027),
)


def verdict(base: list[int], new: list[int], spread_pct: float) -> str:
    """``moved`` or ``inside the threshold``: the median change against the larger noise estimate."""
    base_median = statistics.median(base)
    floor = base_median * spread_pct / 100
    limit = THRESHOLD_MULTIPLE * max(max(base) - min(base), floor)
    change = statistics.median(new) - base_median
    if abs(change) > limit:
        return "moved " + ("down" if change < 0 else "up")
    return "inside the threshold"


def _outside(csv_path: Path) -> dict[str, list[int]]:
    with csv_path.open(encoding="utf-8") as f:
        rows = list(csv.DictReader(f))
    out: dict[str, list[int]] = {}
    for row in rows:
        out.setdefault(row["variant"], []).append(int(row["ir_outside_allocator"]))
    return out


def report(span: Span, counts: dict[str, list[int]]) -> str:
    """One line for *span*: the change, the baseline's range and the verdict."""
    base, new = counts["base"], counts["new"]
    median = statistics.median(base)
    change = statistics.median(new) - median
    spread = max(base) - min(base)
    return (
        f"{span.film} {span.ticks}: outside the allocator {change:+,.0f} "
        f"({change / median * 100:+.4f}%), baseline range {spread:,} "
        f"({spread / median * 100:.4f}%), measured spread {span.spread_pct}%: "
        f"{verdict(base, new, span.spread_pct)}"
    )


def _parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--out", type=dataroot.data_path_arg, help="the work folder to write into")
    parser.add_argument("--baseline", type=dataroot.data_path_arg, help="the baseline binary")
    parser.add_argument("--new", type=dataroot.data_path_arg, help="the binary under test")
    parser.add_argument("--repeats", type=int, default=3, help="counted runs of each build a span")
    parser.add_argument("--jobs", type=int, default=3, help="spans counted at once")
    parser.add_argument("--data-root", type=dataroot.data_path_arg)
    return parser


ICOUNT = Path(__file__).with_name("icount.py")


def _span_name(span: Span) -> str:
    return f"{span.film.lower()}-{span.ticks.split('..')[0]}"


def _span_argv(span: Span, args: argparse.Namespace, root: Path) -> list[str]:
    film = span.film
    return [
        sys.executable, str(ICOUNT),
        "--out", str(args.out),
        "--name", _span_name(span),
        "--variant", f"base binary={args.baseline}",
        "--variant", f"new binary={args.new}",
        "--span", span.ticks,
        "--repeats", str(args.repeats),
        "--film", str(root / "builds" / "patch3" / "VAULT" / f"{film}.FLM"),
        "--all", str(root / "captures" / f"vault-{film.lower()}" / "archives" / f"{film}.ALL"),
        "--data-root", str(root),
    ]  # fmt: skip


def _count(argv: list[str]) -> int:
    # The caller's working directory, so relative --out, --baseline and --new resolve as given.
    return subprocess.run(argv, check=False).returncode  # noqa: S603 - the sibling icount script, fixed argv


def run(args: argparse.Namespace, root: Path) -> int:
    """The suite *args* name; returns the exit code."""
    if args.out is None or args.baseline is None or args.new is None:
        print("icount-suite: name --out, --baseline and --new", file=sys.stderr)
        return 2
    jobs = [_span_argv(span, args, root) for span in SPANS]
    with ThreadPoolExecutor(max_workers=max(1, args.jobs)) as pool:
        codes = list(pool.map(_count, jobs))
    for span, code in zip(SPANS, codes, strict=True):
        csv_path = args.out / f"{_span_name(span)}.csv"
        counts = _outside(csv_path) if csv_path.is_file() else {}
        if (
            code in (0, 1)
            and {"base", "new"} <= counts.keys()
            and min(map(len, counts.values())) >= args.repeats
        ):
            print(report(span, counts))
        else:
            print(
                f"{span.film} {span.ticks}: stopped (exit {code}) before {args.repeats} repeats of each build"
            )
    return max(codes)


def main(argv: list[str] | None = None) -> int:
    args = _parser().parse_args(argv)
    return run(args, dataroot.data_root_flag(args.data_root))


if __name__ == "__main__":
    sys.exit(main())
