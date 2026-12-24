"""Time the modern look per reference film, with defaults and with each effect switched.

Usage::

    mise run modern-bench -- --out DIR [--films ctry,land] [--variants defaults,clouds]
        [--rounds 3] [--warmup 1] [--adapter lavapipe|gpu] [--baseline FILE] [--margin 0.20]
    mise run modern-bench -- --compare FILE --baseline FILE [--margin 0.20]

Each film in ``research/parity/references.toml`` (or ``--films``) renders a 300-tick span
centred in its capture's ticks with ``--look modern`` and each variant's flags
(:data:`stunt_reel.modern_bench.VARIANTS`), as stills to a scratch folder, ``--rounds`` times per
variant in rotating order after ``--warmup`` untimed rounds. Writes ``<out>/figures.json`` (every
run's loop time and the median ms/frame per film and variant) and ``<out>/table.md``, refusing
to overwrite either. Like ``mise run ab`` it refuses to start while a ``stuntreel``, ``cargo`` or
``rustc`` runs and waits before each timed run until the machine is at most ``--max-load`` busy;
``--allow-busy`` skips both. A failed render is run once more, and ``figures.json`` lists it under
``retries``. With ``--baseline`` a cell whose ms/frame rose past ``--margin`` over the
baseline's is a regression. Build the release binary first. Exit 0, 1 on a failed run or a
regression, 2 on a refusal or bad arguments.
"""

from __future__ import annotations

import argparse
import contextlib
import json
import math
import platform
import shutil
import subprocess
import sys
from typing import TYPE_CHECKING

from stunt_reel import (
    ab_timing,
    all_archive,
    cli_args,
    dataroot,
    modern_bench,
    process_tree,
    references,
)
from stunt_reel.dataroot import REPO_ROOT
from stunt_reel.link import binary_path
from stunt_reel.parity_artifacts import read_capture
from stunt_reel.parity_pipeline import RENDER_FLAGS, SIDATA, reference_job

if TYPE_CHECKING:
    from collections.abc import Sequence
    from pathlib import Path

SCRATCH = REPO_ROOT / "build" / "scratch" / "modern-bench"


def _parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--out", type=dataroot.data_path_arg, help="folder to write into")
    parser.add_argument("--films", default="", help="comma-separated references.toml rows")
    parser.add_argument("--variants", default="", help="comma-separated variant names")
    parser.add_argument("--rounds", type=int, default=3, help="timed runs per variant")
    parser.add_argument("--warmup", type=int, default=1, help="untimed rounds first")
    parser.add_argument("--adapter", choices=("lavapipe", "gpu"), default="lavapipe")
    parser.add_argument("--max-load", type=float, default=ab_timing.MAX_LOAD)
    cli_args.add_renamed(
        parser,
        "--allow-busy",
        old="--force",
        dest="force",
        action="store_true",
        help="skip the quiet-machine checks",
    )
    parser.add_argument("--baseline", type=dataroot.data_path_arg, help="figures to compare to")
    parser.add_argument("--margin", type=float, default=modern_bench.DEFAULT_MARGIN)
    parser.add_argument("--compare", type=dataroot.data_path_arg, help="figures to check only")
    parser.add_argument("--data-root", type=dataroot.data_path_arg)
    return parser


def _timed(argv: list[str]) -> tuple[float, float]:
    """One render's loop ms and other processes' CPU share; raises ``ab_timing.RunError``."""
    with process_tree.spawn(argv, cwd=REPO_ROOT) as proc:
        meter = None
        with contextlib.suppress(OSError):
            meter = ab_timing.OtherLoad(proc.pid)
        if meter is None:
            code, output = process_tree.wait(proc, ab_timing.RUN_TIMEOUT_S)
            load = math.nan
        else:
            with meter:
                code, output = process_tree.wait(proc, ab_timing.RUN_TIMEOUT_S)
            load = meter.share
    if code != 0:
        tail = "\n".join(output.strip().splitlines()[-6:])
        raise ab_timing.RunError(f"stuntreel exited {code}: {tail}")
    try:
        return ab_timing.parse_loop_ms(output), load
    except ValueError as err:
        raise ab_timing.RunError(str(err)) from err


def _check(baseline: Path, current: dict[str, object], margin: float) -> int:
    try:
        base = modern_bench.read_figures(baseline.read_text(encoding="utf-8"))
    except (OSError, ValueError) as err:
        print(f"modern-bench: {err}", file=sys.stderr)
        return 2
    found = modern_bench.regressions(base, current, margin)
    for line in found:
        print(f"modern-bench: regression: {line}", file=sys.stderr)
    if not found:
        print(f"modern-bench: no cell past the {margin:.0%} margin over {baseline}")
    return 1 if found else 0


def _machine(adapter: str) -> dict[str, str]:
    git = shutil.which("git")
    head = (
        subprocess.run(  # noqa: S603 - a fixed git command
            [git, "rev-parse", "HEAD"], cwd=REPO_ROOT, capture_output=True, text=True, check=False
        ).stdout.strip()
        if git
        else "unknown"
    )
    return {
        "host": platform.node(),
        "system": platform.platform(),
        "processor": platform.processor() or platform.machine(),
        "adapter": adapter,
        "commit": head,
    }


def run(args: argparse.Namespace, root: Path) -> int:
    """The bench *args* name; returns the exit code."""
    try:
        variants = modern_bench.pick_variants([v for v in args.variants.split(",") if v])
    except ValueError as err:
        print(f"modern-bench: {err}", file=sys.stderr)
        return 2
    films = [f for f in args.films.split(",") if f] or list(references.reference_films(root))
    problems = []
    if args.out is None:
        problems.append("name the folder to write into with --out")
    else:
        problems += [
            f"{args.out / n} exists; figures are never overwritten"
            for n in ("figures.json", "table.md")
            if (args.out / n).exists()
        ]
    if args.rounds < 1 or args.warmup < 0:
        problems.append("--rounds must be at least 1 and --warmup at least 0")
    if not binary_path().is_file():
        problems.append(f"missing {binary_path()} (cargo build --release -p stunt-cli first)")
    if not args.force and (found := ab_timing.busy_processes(process_tree.process_names())):
        problems.append(f"{', '.join(found)} running: a timing needs a quiet machine")
    if problems:
        print("\n".join(f"modern-bench: {p}" for p in problems), file=sys.stderr)
        return 2
    spans: dict[str, tuple[int, int]] = {}
    runs: dict[str, dict[str, list[float]]] = {}
    retries: list[str] = []
    link_build = all_archive.link_build_in(REPO_ROOT, build=False)
    for film in films:
        try:
            with reference_job(root, film) as job:
                span = modern_bench.span_of(f.render_tick for f in read_capture(job.capture).frames)
                archive = all_archive.resolve_all(
                    job.flm,
                    REPO_ROOT,
                    job.slug,
                    link_build=link_build,
                    pinned=job.all_sha256,
                    data=root,
                )
        except (OSError, ValueError, RuntimeError) as err:
            print(f"modern-bench: {film}: {err}", file=sys.stderr)
            return 2
        spans[film] = span
        runs[film] = {v.name: [] for v in variants}
        out_dir = SCRATCH / film
        ticks = ",".join(str(t) for t in range(span[0], span[1] + 1))
        base = [
            str(binary_path()), "--headless", str(job.flm), "--all", str(archive),
            "--at-ticks", ticks, "--sidata", str(dataroot.corpus_of(root) / SIDATA),
            "--out-dir", str(out_dir), *RENDER_FLAGS, "--look", "modern", "--report-timing",
        ]  # fmt: skip
        if args.adapter == "lavapipe":
            base.append("--software-only")
        for index in range(args.warmup + args.rounds):
            order = ab_timing.round_order(len(variants), index, "rotate")
            for variant in (variants[i] for i in order):
                where = f"{film} {variant.name} round {index - args.warmup}"
                if (
                    not args.force
                    and (load := ab_timing.wait_for_quiet(args.max_load)) > args.max_load
                ):
                    print(f"modern-bench: stopped before {where}: {load:.0%} busy", file=sys.stderr)
                    return 2
                shutil.rmtree(out_dir, ignore_errors=True)
                try:
                    loop_ms, other = _timed([*base, *variant.flags])
                except ab_timing.RunError as err:
                    # An occasional lavapipe render crashes (SIGSEGV, 1 in about 85 on
                    # 2026-12-08) and passes when run again: retry once, and count it.
                    print(f"modern-bench: {where}: {err}; retrying once", file=sys.stderr)
                    retries.append(f"{where}: {err.args[0].splitlines()[0]}")
                    shutil.rmtree(out_dir, ignore_errors=True)
                    try:
                        loop_ms, other = _timed([*base, *variant.flags])
                    except ab_timing.RunError as again:
                        print(f"modern-bench: {where}: {again}", file=sys.stderr)
                        return 1
                if index < args.warmup:
                    continue
                runs[film][variant.name].append(loop_ms)
                print(f"modern-bench: {where}: loop {loop_ms:.0f} ms, other load {other:.0%}")
        shutil.rmtree(out_dir, ignore_errors=True)
    doc = modern_bench.figures(_machine(args.adapter), spans, runs)
    doc["retries"] = retries
    args.out.mkdir(parents=True, exist_ok=True)
    (args.out / "figures.json").write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")
    text = modern_bench.table(doc)
    (args.out / "table.md").write_text(text, encoding="utf-8")
    print(text)
    return _check(args.baseline, doc, args.margin) if args.baseline else 0


def main(argv: Sequence[str] | None = None) -> int:
    args = _parser().parse_args(argv)
    if args.compare is not None:
        if args.baseline is None:
            print("modern-bench: --compare needs --baseline", file=sys.stderr)
            return 2
        try:
            current = modern_bench.read_figures(args.compare.read_text(encoding="utf-8"))
        except (OSError, ValueError) as err:
            print(f"modern-bench: {err}", file=sys.stderr)
            return 2
        return _check(args.baseline, current, args.margin)
    return run(args, dataroot.data_root_flag(args.data_root))


if __name__ == "__main__":
    sys.exit(main())
