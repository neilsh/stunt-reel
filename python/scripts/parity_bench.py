"""Score the parity metrics against planted faults and recapture noise.

Subcommands::

    mise run parity-bench -- run --film ctry [--render DIR] [--report FILE] --recapture DIR
    mise run parity-bench -- run --films ctry,land,...
        [--seed N] [--floor-render DIR] [--out DIR]
    mise run parity-bench -- plant --render DIR --out DIR --fault shift_x:4@500-599 ...
    mise run parity-bench -- errors-make --film ctry --grader MODEL#VARIANT
        [--tiebreak-grader MODEL#VARIANT] [--calibrate --recapture DIR] [--seed N]
    mise run parity-bench -- errors-disputes --film ctry
    mise run parity-bench -- errors-score --film ctry [--against READOUT]
    mise run parity-bench -- errors-make|errors-score --film vault-tod --batch  (make: --grader too)
    mise run parity-bench -- errors-example --film ctry --tick T --category ID
    mise run parity-bench -- errors-table --films vault-ctry,vault-land

``run`` writes ``bench.json`` into ``--out`` and prints one row per metric: whether it passes,
its sigma, and the drop each fault causes in sigma, then a line of the ``ssim`` recapture noise;
``--films`` prints metric-bench.md's § 2.2.1 noise table instead. ``plant`` copies a render tree and writes the
faults over the ticks named, so a render with known errors can be scored by the real scorer.
``errors-make`` writes the error readout's sheets, ``ids.txt``, ``brief.md`` and ``run.json``
into ``build/parity/bench/<film>/errors``; without ``--calibrate`` it refuses graders that have no
PASS in ``research/parity/readouts/calibrations.toml``. A grader subagent reads the brief and writes
``grades.txt``, and a second reads ``brief-2.md`` and writes ``grades-2.txt``. ``errors-disputes``
lists the sheets the two passes disagree on, and the undisputed ones a large index mismatch
routes, in ``brief-tiebreak.md`` for the tie-break subagent, which writes
``grades-tiebreak.txt``; ``errors-score`` writes ``readout.json`` and prints it, the changes since
``--against`` (those past ``min_change``, then the smaller moves) and, for a calibrating run, the calibration
and, if it passed, its ``calibrations.toml`` entry. ``errors-example`` commits one tick's
sheet as an example of a category. ``errors-table`` prints the readout table of
``research/parity/surveys/batch.md`` from batch films' ``readout.json`` and ``report.json``. ``--batch`` reads a film the batch survey captured, rendered
and scored (``mise run batch-parity``) instead of a pinned reference; a film with no
``[films.<film>]`` window is graded over its whole length.
"""

from __future__ import annotations

import argparse
import contextlib
import datetime as dt
import json
import subprocess
import sys
from pathlib import Path
from typing import TYPE_CHECKING, Any

from stunt_reel import capture_store, dataroot, parity_layout, references
from stunt_reel.bench.calibrations import Procedure, check_grader, entry_text, has_pass
from stunt_reel.bench.errors import (
    TABLE_HEADER,
    batch_row,
    load_categories,
    make_run,
    score_run,
    suppressed_line,
    write_disputes,
    write_example,
)
from stunt_reel.bench.faults import ALL_FAULTS, Fault
from stunt_reel.bench.planes import BenchError
from stunt_reel.bench.run import plant_tree, run_bench
from stunt_reel.bench.sheets import SHEET_LAYOUT
from stunt_reel.bench.workflow import ACTORS_BAR, RUN_FILE, SECOND_FILE
from stunt_reel.dataroot import REPO_ROOT

if TYPE_CHECKING:
    from stunt_reel.bench.readout import Readout
    from stunt_reel.bench.workflow import Calibration

DEFAULT_SEED = 1
CATEGORIES = REPO_ROOT / "research" / "parity" / "error-categories.toml"
CALIBRATIONS = REPO_ROOT / "research" / "parity" / "readouts" / "calibrations.toml"
_DATA_ROOT_HELP = "read the corpus and captures from DIR, as STUNT_DATA_ROOT=DIR would"


def parse_plant(text: str) -> tuple[Fault, range]:
    """``name[:magnitude]@FIRST-LAST`` (inclusive) as a fault and its tick range.

    Raises ``argparse.ArgumentTypeError`` for an unknown fault or invalid range.
    """
    key, at, span = text.partition("@")
    faults = {fault.key: fault for fault in ALL_FAULTS}
    first, dash, last = span.partition("-")
    if (
        key not in faults
        or not at
        or not dash
        or not first.isdigit()
        or not last.isdigit()
        or int(last) < int(first)
    ):
        raise argparse.ArgumentTypeError(
            f"{text!r} is not KEY@FIRST-LAST with KEY one of {', '.join(faults)}"
        )
    return faults[key], range(int(first), int(last) + 1)


def _print_rows(document: dict[str, Any]) -> None:
    keys = [fault.key for fault in ALL_FAULTS if fault.name != "none"]
    for name, results in document["results"].items():
        verdict = "PASS" if document["passes"][name] else "FAIL"
        cells = []
        for key in keys:
            sigmas = results[key]["sigmas"]
            cells.append(f"{key}={'n/a' if sigmas is None else format(sigmas, '.1f')}")
        sigma = document["sigma"][name]
        shown = "n/a" if sigma is None else f"{sigma:.5f}"
        print(f"{name:<16} {verdict}  sigma {shown}  " + " ".join(cells))


#: metric-bench.md § 2.2.1's table header, Greek sigma included.
NOISE_HEADER = (
    r"| Film | Paired | Identical pages | σ (`ssim`) | Median \|Δ\| | p95 | Largest \|Δ\| |"  # noqa: RUF001
    "\n|---|---|---|---|---|---|---|"
)


def _num(value: float | None) -> str:
    return "n/a" if value is None else f"{value:.4g}"


def noise_line(noise: dict[str, Any]) -> str:
    """The one-line summary of a ``bench.json`` ``noise`` entry."""
    return (
        f"noise: paired {noise['paired']}, identical pages {noise['identical_pages']}, "
        f"sigma {_num(noise['sigma'])}, |delta| median {_num(noise['median'])}, "
        f"p90 {_num(noise['p90'])}, p95 {_num(noise['p95'])}, max {_num(noise['max'])}"
    )


def noise_row(slug: str, noise: dict[str, Any]) -> str:
    """One row of metric-bench.md's § 2.2.1 recapture-noise table."""
    cells = [
        f"`{slug}`",
        str(noise["paired"]),
        str(noise["identical_pages"]),
        *(_num(noise[key]) for key in ("sigma", "median", "p95", "max")),
    ]
    return "| " + " | ".join(cells) + " |"


def _bench_film(args: argparse.Namespace, root: Path, film: str, recapture: Path) -> dict[str, Any]:
    render = args.render or REPO_ROOT / parity_layout.render_dir(film)
    report = args.report or REPO_ROOT / parity_layout.report_dir(film) / "report.json"
    out = args.out or REPO_ROOT / "build" / "parity" / "bench" / film
    with references.open_reference(root, film) as reference:
        document = run_bench(reference, recapture, render, report, args.seed, args.floor_render)
    out.mkdir(parents=True, exist_ok=True)
    (out / "bench.json").write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")
    print(f"[bench] wrote {out / 'bench.json'}", file=sys.stderr)
    return document


def default_recapture(root: Path, slug: str) -> Path:
    """Where ``--films`` reads a film's recapture: ``<data root>/bench/<slug>/recapture``."""
    return root / "bench" / slug / "recapture"


def run(args: argparse.Namespace) -> int:
    """Run the metric bench, write ``bench.json``, and print the results.

    ``--film`` prints each metric's row and the noise line; ``--films`` benches each film
    against its default recapture and prints metric-bench.md's § 2.2.1 table.
    """
    root = dataroot.data_root_flag(args.data_root)
    if args.film is not None:
        if args.recapture is None:
            raise BenchError("--film needs --recapture DIR, a second capture of the film")
        document = _bench_film(args, root, args.film, args.recapture)
        _print_rows(document)
        print(noise_line(document["noise"]))
        return 0
    given = [flag for flag in ("recapture", "render", "report", "out") if getattr(args, flag)]
    if given:
        raise BenchError(f"--films takes no --{', --'.join(given)}; they name one film's inputs")
    films = [film.strip() for film in args.films.split(",") if film.strip()]
    plans = []
    for film in films:
        slug = references.read_reference(root, film).slug
        recapture = default_recapture(root, slug)
        if not recapture.is_dir():
            raise BenchError(f"{film} has no recapture at {recapture}")
        plans.append((film, slug, recapture))
    # A row is printed as its film finishes, so a later film's failure keeps the earlier rows.
    print(NOISE_HEADER, flush=True)
    for film, slug, recapture in plans:
        print(noise_row(slug, _bench_film(args, root, film, recapture)["noise"]), flush=True)
    return 0


def plant(args: argparse.Namespace) -> int:
    """Copy a render with the requested fault ranges planted in it."""
    plant_tree(args.render, args.out, args.fault)
    print(f"[bench] planted {len(args.fault)} fault ranges into {args.out}", file=sys.stderr)
    return 0


def _errors_dir(film: str) -> Path:
    return REPO_ROOT / "build" / "parity" / "bench" / film / "errors"


def _errors_out(args: argparse.Namespace) -> Path:
    return Path(args.out or _errors_dir(args.film))


def _render(args: argparse.Namespace) -> Path:
    if args.render:
        return Path(args.render)
    if args.batch:
        return REPO_ROOT / parity_layout.batch_film_dir(args.film) / "render"
    return REPO_ROOT / parity_layout.render_dir(args.film)


def _batch_capture(root: Path, slug: str) -> Path:
    """The film *slug*'s capture, which the batch survey scored."""
    directory = root / parity_layout.frames_path(slug)
    capture = capture_store.current(directory)
    if capture is None:
        raise BenchError(
            f"{directory} holds no complete capture; run mise run batch-parity -- --films {slug}"
        )
    return capture


def _revision() -> str:
    """Return the checkout revision, or ``unknown`` if Git cannot report it."""
    try:
        done = subprocess.run(
            ["git", "rev-parse", "HEAD"],  # noqa: S607 - git from PATH, as every task
            cwd=REPO_ROOT,
            capture_output=True,
            text=True,
            check=True,
        )
    except OSError, subprocess.CalledProcessError:
        return "unknown"
    return done.stdout.strip()


def errors_make(args: argparse.Namespace) -> int:
    """Create sheets and grading briefs, optionally including calibration controls and faults."""
    film = args.film
    grader = check_grader(args.grader)
    tiebreak = check_grader(args.tiebreak_grader or grader)
    # Refuse before any sheet is drawn or graded.
    if not args.calibrate:
        procedure = Procedure(grader, tiebreak, SHEET_LAYOUT, load_categories(CATEGORIES).digest)
        if not has_pass(CALIBRATIONS, procedure):
            raise BenchError(
                f"no calibration PASS for grader {grader}, tie-break {tiebreak}, layout "
                f"{SHEET_LAYOUT}, categories {procedure.categories_digest} in {CALIBRATIONS}; "
                f"calibrate first: mise run parity-bench -- errors-make --film ctry --calibrate "
                f"--recapture DIR --grader '{grader}' --tiebreak-grader '{tiebreak}', grade, "
                "errors-score, and add the entry it prints"
            )
    root = dataroot.data_root_flag(args.data_root)
    recapture = None
    with contextlib.ExitStack() as stack:
        if args.batch:
            if args.calibrate:
                raise BenchError("--calibrate needs a pinned reference and recapture, not --batch")
            reference = _batch_capture(root, film)
            report_dir = REPO_ROOT / parity_layout.batch_film_dir(film) / "report"
        else:
            reference = stack.enter_context(references.open_reference(root, film))
            if args.calibrate:
                if args.recapture is None:
                    raise BenchError(
                        "--calibrate needs --recapture DIR, a second capture of the film"
                    )
                recapture = args.recapture
            report_dir = REPO_ROOT / parity_layout.report_dir(film)
        report = args.report or report_dir / "report.json"
        out = _errors_out(args)
        count = make_run(
            film,
            reference,
            recapture,
            _render(args),
            report,
            out,
            CATEGORIES,
            args.seed,
            _revision(),
            grader,
            tiebreak,
        )
    print(f"[bench] wrote {count} sheets and brief.md into {out}", file=sys.stderr)
    return 0


def _fmt(value: float | None) -> str:
    return "n/a" if value is None else f"{value:.2f}"


def errors_disputes(args: argparse.Namespace) -> int:
    """Write a tie-break brief for disputed sheets and print their count."""
    out = _errors_out(args)
    disputes, routes = write_disputes(out, CATEGORIES)
    if disputes or routes:
        print(f"{disputes} disputed and {routes} routed sheets; grade {out / 'brief-tiebreak.md'}")
    else:
        print("the two passes agree; no tie-break needed")
    return 0


def errors_score(args: argparse.Namespace) -> int:
    """Write and print the readout, comparison, and calibration when requested."""
    out = _errors_out(args)
    result, comparison, calibration = score_run(out, _render(args), CATEGORIES, args.against)
    frames = len(result.ticks) - result.missing
    for category in result.categories:
        ungraded = f"  ungraded {category.ungraded}" if category.ungraded else ""
        print(
            f"{category.category:<28} 2+ on {len(category.ticks_2plus)}/{frames}  "
            f"mean {_fmt(category.mean)}{ungraded}"
        )
    for tick, note in sorted(result.other.items()):
        print(f"other @{tick}: {note}")
    if result.disputed:
        print(f"disputed {result.disputed} sheets, scored from the tie-break")
    if result.routed:
        print(f"routed {result.routed} sheets by index mismatch, scored from the tie-break")
    if result.missing:
        print(f"missing {result.missing} of {len(result.ticks)} sheets")
    if result.unknown:
        print(f"unknown categories: {', '.join(result.unknown)}")
    if comparison is not None:
        print(f"changes since {args.against}: {len(comparison.changes) or 'none'}")
        for change in comparison.changes:
            print(
                f"  {change.category:<28} {change.before} -> {change.after}  "
                f"added {list(change.added)}  removed {list(change.removed)}"
            )
        # A count that moved by less than min_change is not a change, but not "grades unchanged".
        print(suppressed_line(result.film, comparison.suppressed, comparison.min_change))
        if comparison.graders is not None:
            print(comparison.graders)
    if calibration is not None:
        verdict = "PASS" if calibration.passes else "FAIL"
        if calibration.inconclusive:
            verdict = f"INCONCLUSIVE (fewer than {ACTORS_BAR[1]} actors_removed sheets)"
        clean = f"{calibration.controls_clean}/{calibration.controls}"
        print(f"calibration {verdict}: controls clean {clean} (reported, not gated)")
        for key, (detected, sheets) in calibration.faults.items():
            print(f"  {key:<16} detected {detected}/{sheets}")
        if calibration.passes:
            _print_calibration_entry(out, result, calibration)
    print(f"[bench] wrote {out / 'readout.json'}", file=sys.stderr)
    return 0


def _print_calibration_entry(out: Path, result: Readout, calibration: Calibration) -> None:
    """Print the ``calibrations.toml`` entry of a passed two-pass run that recorded its graders."""
    if not (out / SECOND_FILE).is_file():
        print(f"no calibrations.toml entry: a calibration needs the second pass, {SECOND_FILE}")
        return
    if result.grader is None or result.tiebreak_grader is None or result.layout is None:
        print("no calibrations.toml entry: run.json names no grader; run errors-make again")
        return
    run_file = json.loads((out / RUN_FILE).read_text(encoding="utf-8"))
    figures = [f"controls clean {calibration.controls_clean}/{calibration.controls}"]
    figures += [f"{key} {found}/{of}" for key, (found, of) in calibration.faults.items()]
    procedure = Procedure(
        result.grader, result.tiebreak_grader, result.layout, result.categories_digest
    )
    print(f"\nadd to {CALIBRATIONS}:\n")
    print(
        entry_text(
            procedure,
            result.film,
            dt.datetime.now(tz=dt.UTC).date().isoformat(),
            str(run_file["revision"]),
            "; ".join(figures),
        )
    )


def errors_example(args: argparse.Namespace) -> int:
    """Write a category example sheet for the requested film tick."""
    root = dataroot.data_root_flag(args.data_root)
    with contextlib.ExitStack() as stack:
        if args.batch:
            reference = _batch_capture(root, args.film)
        else:
            reference = stack.enter_context(references.open_reference(root, args.film))
        path = write_example(
            args.film, args.tick, args.category, reference, _render(args), CATEGORIES
        )
    print(f"[bench] {path.name} is an example of {args.category}", file=sys.stderr)
    return 0


def errors_table(args: argparse.Namespace) -> int:
    """Print the batch readout table, one row per film, for research/parity/surveys/batch.md."""
    print(TABLE_HEADER)
    for film in filter(None, args.films.split(",")):
        report_path = REPO_ROOT / parity_layout.batch_film_dir(film) / "report" / "report.json"
        try:
            row = batch_row(_errors_dir(film), report_path)
        except FileNotFoundError as err:
            raise BenchError(
                f"{err.filename} is missing; run errors-score --film {film} --batch"
            ) from err
        except ValueError as err:
            raise BenchError(f"{film}: {err}") from err
        print(row)
    return 0


def parse_args(argv: list[str] | None) -> argparse.Namespace:
    """Parse the bench subcommand and its arguments."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    sub = parser.add_subparsers(dest="command", required=True)
    run_p = sub.add_parser("run", help="bench the metrics on one film")
    which = run_p.add_mutually_exclusive_group(required=True)
    which.add_argument("--film")
    which.add_argument(
        "--films",
        help="comma-separated films, each against <data root>/bench/<slug>/recapture; "
        "prints the recapture-noise table",
    )
    run_p.add_argument("--render", type=Path, default=None)
    run_p.add_argument("--report", type=Path, default=None)
    run_p.add_argument(
        "--recapture",
        type=dataroot.data_path_arg,
        default=None,
        help="a second capture of the film (its --out); --film only",
    )
    run_p.add_argument("--seed", type=int, default=DEFAULT_SEED)
    run_p.add_argument("--floor-render", type=Path, default=None)
    run_p.add_argument("--out", type=Path, default=None)
    run_p.add_argument("--data-root", type=Path, default=None, help=_DATA_ROOT_HELP)
    run_p.set_defaults(handler=run)
    plant_p = sub.add_parser("plant", help="write known faults into a copy of a render")
    plant_p.add_argument("--render", type=Path, required=True)
    plant_p.add_argument("--out", type=Path, required=True)
    plant_p.add_argument(
        "--fault",
        type=parse_plant,
        nargs="+",
        action="extend",
        required=True,
        metavar="KEY@A-B",
    )
    plant_p.set_defaults(handler=plant)
    make_p = sub.add_parser("errors-make", help="sheets and a brief for the error readout")
    make_p.add_argument("--film", required=True)
    make_p.add_argument("--grader", required=True, help="who grades the two passes, MODEL#VARIANT")
    make_p.add_argument(
        "--tiebreak-grader",
        default=None,
        help="who grades disputes, MODEL#VARIANT; default --grader",
    )
    make_p.add_argument("--calibrate", action="store_true", help="add controls and planted faults")
    make_p.add_argument(
        "--recapture",
        type=dataroot.data_path_arg,
        default=None,
        help="a second capture of the film, for controls",
    )
    make_p.add_argument("--seed", type=int, default=DEFAULT_SEED)
    make_p.add_argument("--render", type=Path, default=None)
    make_p.add_argument("--report", type=Path, default=None)
    make_p.add_argument("--out", type=Path, default=None)
    make_p.add_argument("--data-root", type=Path, default=None, help=_DATA_ROOT_HELP)
    make_p.add_argument(
        "--batch", action="store_true", help="the batch survey's capture, render and report"
    )
    make_p.set_defaults(handler=errors_make)
    score_p = sub.add_parser("errors-score", help="score grades.txt into readout.json")
    score_p.add_argument("--film", required=True)
    score_p.add_argument("--against", type=Path, default=None, help="an earlier readout.json")
    score_p.add_argument("--render", type=Path, default=None)
    score_p.add_argument("--out", type=Path, default=None)
    score_p.add_argument(
        "--batch", action="store_true", help="the batch survey's capture, render and report"
    )
    score_p.set_defaults(handler=errors_score)
    disputes_p = sub.add_parser(
        "errors-disputes", help="list the sheets two grading passes disagree on"
    )
    disputes_p.add_argument("--film", required=True)
    disputes_p.add_argument("--out", type=Path, default=None)
    disputes_p.set_defaults(handler=errors_disputes)
    example_p = sub.add_parser("errors-example", help="commit a tick's sheet as a category example")
    example_p.add_argument("--film", required=True)
    example_p.add_argument("--tick", type=int, required=True)
    example_p.add_argument("--category", required=True)
    example_p.add_argument("--render", type=Path, default=None)
    example_p.add_argument("--data-root", type=Path, default=None, help=_DATA_ROOT_HELP)
    example_p.add_argument(
        "--batch", action="store_true", help="the batch survey's capture, render and report"
    )
    example_p.set_defaults(handler=errors_example)
    table_p = sub.add_parser("errors-table", help="print batch.md's readout table for batch films")
    table_p.add_argument("--films", required=True, help="comma-separated batch slugs")
    table_p.set_defaults(handler=errors_table)
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    """Run a subcommand; return 1 for handled errors."""
    args = parse_args(argv)
    try:
        return int(args.handler(args))
    except (BenchError, references.ReferenceCaptureError, OSError) as err:
        print(f"parity_bench: {err}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
