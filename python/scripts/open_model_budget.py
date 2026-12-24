"""Print the open models' load and size budget, and compare it with main's (#2510).

The figures (``docs/open-models/budget.md``): the open-assets base zip's bytes, the island's placed
triangles, near and far apart, the native fit's best of three loads in ms and the process's peak resident memory;
with ``--wasm`` also the player's wasm fit and heap after it. ``--baseline`` names main's
figures, as ``--save`` wrote them, and the table then shows each change. ``--gate`` fails when a
figure ``data/open/rules/budget.toml`` gates grows past its threshold, unless the body
``--body-file`` names waives it with a ``Waived: budget <name> (reason)`` line.

CI splits measuring from comparing (#2656): the pull request's checkout measures and writes
``--save`` figures, and the base revision's copy of this script reads those figures with
``--compare-head``, the committed ``data/open/rules/baseline.json`` and its own rules and waiver
handling, never measuring. With ``--gate``, ``--compare-head`` growth past the threshold fails
(exit 1), saying the head figures were measured by the pull request's own code (#2749);
``--require-baseline`` makes a missing or invalid trusted baseline a
distinct failure (exit 2) instead of the manual run's advisory pass.

Exit status: 0 within budget or waived, 1 a gated figure grew past the threshold, 2 a build
or input failed.

Usage: ``mise run open-model-budget [-- --baseline main.json --gate --body-file body.md]``
"""

from __future__ import annotations

import argparse
import json
import math
import subprocess
import sys
import tempfile
import tomllib
from collections.abc import Mapping
from pathlib import Path
from typing import Any

from stunt_reel.open_assets import OpenAssetsError, build, split_checkout
from stunt_reel.pr_body import BUDGET_FIGURES, budget_waivers

RULES = Path("data/open/rules/budget.toml")
#: The gated figures by their waiver name.
GATED = dict(zip(BUDGET_FIGURES, ("zip_bytes", "placed_triangles"), strict=True))
#: Every figure, in table order, with its label.
LABELS = {
    "zip_bytes": "open-assets base zip bytes",
    "placed_triangles": "placed island triangles",
    "placed_far_triangles": "placed far-version triangles",
    "fit_ms": "native fit ms (best of 3)",
    "peak_rss_bytes": "native peak memory bytes",
    "wasm_fit_ms": "wasm fit ms (best of 3)",
    "wasm_heap_bytes": "wasm heap bytes after the fits",
}
#: Budget figures by name; a figure the platform cannot measure is ``None``.
Figures = Mapping[str, float | None]
WASM_GLUE = Path("site/src/wasm/player")
WASM_FIT = Path("tools/open-model-budget/wasm-fit.mjs")
CARGO = ["cargo", "run", "--locked", "--release", "-q", "-p", "stunt-open-assets", "--"]


class BudgetError(Exception):
    """A build or input the figures need failed."""


def growth(base: float, head: float) -> float:
    """*head*'s change over *base* in percent; 0 when both are 0, infinite from 0 to more."""
    if base == 0:
        return 0.0 if head == 0 else float("inf")
    return (head - base) / base * 100


def gate_failures(
    base: Figures,
    head: Figures,
    rules: Mapping[str, Any],
    waived: frozenset[str],
) -> list[str]:
    """One line per gated, unwaived figure of *head* that grew past *rules*' threshold.

    A figure that is missing or ``None`` on either side does not gate.
    """
    threshold = float(rules["threshold_percent"])
    failures = []
    for name, key in GATED.items():
        if not rules.get("gate", {}).get(name) or name in waived:
            continue
        before, after = base.get(key), head.get(key)
        if before is None or after is None:
            continue
        change = growth(before, after)
        if change > threshold:
            failures.append(
                f"{LABELS[key]} grew {change:.1f}% ({before:,.0f} -> {after:,.0f}), over the"
                f" {threshold:g}% budget; waive it with 'Waived: budget {name} (reason)'"
            )
    return failures


def table(base: Figures | None, head: Figures) -> str:
    """The figures as a Markdown table, with main's and the change when *base* is given."""
    rows = ["| Figure | main | this | change |", "|---|---:|---:|---:|"]
    for key, label in LABELS.items():
        if key not in head:
            continue
        after = head[key]
        before = base.get(key) if base else None
        change = (
            f"{growth(before, after):+.1f}%" if before is not None and after is not None else ""
        )
        rows.append(f"| {label} | {_cell(before)} | {_cell(after)} | {change} |")
    return "\n".join(rows)


def _check_numeric(data: Mapping[str, Any], label: str, path: Path) -> None:
    """A :class:`BudgetError` naming any figure in *data* that is present but not a finite
    number, so a non-numeric figure fails as an input error instead of raising in `growth`."""
    for key in LABELS:
        value = data.get(key)
        if value is None:
            continue
        if (
            isinstance(value, bool)
            or not isinstance(value, (int, float))
            or not math.isfinite(value)
        ):
            raise BudgetError(f"{label} {path}: figure {key} is not numeric: {value!r}")


def _load_figures(path: Path, label: str) -> dict[str, Any]:
    """The figures JSON at *path*, or a :class:`BudgetError` naming *label*.

    *label* distinguishes the trusted baseline from the pull request's head figures in the
    failure; both must be a JSON object carrying every gated figure as a finite number.
    Extra keys (a baseline's provenance) are ignored here and by the table, which reads
    only `LABELS`.
    """
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as err:
        raise BudgetError(f"{label} {path}: {err}") from err
    if not isinstance(data, dict):
        raise BudgetError(f"{label} {path}: not a figures object")
    for key in GATED.values():
        if data.get(key) is None:
            raise BudgetError(f"{label} {path}: gated figure {key} is missing")
    _check_numeric(data, label, path)
    return data


def _trusted_baseline(path: Path | None) -> dict[str, Any]:
    """The trusted baseline *path*, or a distinct :class:`BudgetError` naming it (#2656)."""
    if path is None or not path.is_file():
        where = path if path is not None else "(no --baseline)"
        raise BudgetError(f"trusted baseline {where}: missing; nothing compares with it")
    return _load_figures(path, "trusted baseline")


def _manual_baseline(path: Path) -> dict[str, Any]:
    """The figures JSON at *path* for a manual run; a non-object is an input failure."""
    loaded = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(loaded, dict):
        raise BudgetError(f"baseline {path}: not a figures object")
    _check_numeric(loaded, "baseline", path)
    return loaded


def _cell(value: float | None) -> str:
    if value is None:
        return ""
    return f"{value:,.1f}" if value != int(value) else f"{int(value):,}"


def _run(command: list[str]) -> str:
    done = subprocess.run(command, capture_output=True, text=True, check=False)  # noqa: S603 - our own cargo and bun
    if done.returncode != 0:
        raise BudgetError(f"{' '.join(command[:4])} ...: {done.stderr.strip()}")
    return done.stdout


def figures(root: Path, *, wasm: bool) -> dict[str, float | None]:
    """The budget figures of the checkout at *root*.

    ``zip_bytes`` is the base zip, which every visit downloads; the film and order zips are
    fetched on demand and so are not gated. The wasm fit gets the base and film zips, the
    default order's whole fit, so its figures stay comparable across the split (#2403).
    """
    try:
        parts = split_checkout(root, ["people"])
        base = build(root, parts.base)
        film = [build(root, files, f"open-{pack}") for pack, files in parts.film.items()]
    except OpenAssetsError as err:
        raise BudgetError(f"open-assets: {err}") from err
    out: dict[str, float | None] = {"zip_bytes": len(base.data)}
    out |= json.loads(_run([*CARGO, "--budget", str(root)]))
    if wasm:
        glue = root / WASM_GLUE
        if not (glue / "stunt_player_wasm_bg.wasm").is_file():
            raise BudgetError(f"no wasm in {glue}: run mise run wasm-player first")
        with tempfile.TemporaryDirectory() as scratch:
            paths = []
            for built in (base, *film):
                path = Path(scratch) / built.name
                path.write_bytes(built.data)
                paths.append(str(path))
            out |= json.loads(_run(["bun", str(root / WASM_FIT), str(glue), *paths]))
    return out


def main(argv: list[str] | None = None) -> int:
    """Command-line entry point; returns the exit code."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--root", type=Path, default=Path(), help="the checkout")
    parser.add_argument("--baseline", type=Path, help="main's figures, as --save wrote them")
    parser.add_argument("--save", type=Path, help="write this checkout's figures here as JSON")
    parser.add_argument("--wasm", action="store_true", help="also time the player's wasm fit")
    parser.add_argument("--gate", action="store_true", help="fail on growth past the budget")
    parser.add_argument("--body-file", type=Path, help="the PR body, for its waiver lines")
    parser.add_argument("--summary", type=Path, help="append the table here, as a job summary")
    parser.add_argument(
        "--compare-head",
        type=Path,
        help="head figures JSON to compare (base copy only; never measures, #2656)",
    )
    parser.add_argument(
        "--require-baseline",
        action="store_true",
        help="a missing or invalid baseline fails distinctly instead of passing (PR compare)",
    )
    args = parser.parse_args(argv)
    try:
        rules = tomllib.loads((args.root / RULES).read_text(encoding="utf-8"))
        body = args.body_file.read_text(encoding="utf-8") if args.body_file else ""
        if args.compare_head is not None:
            head: Figures = _load_figures(args.compare_head, "head figures")
        else:
            head = figures(args.root, wasm=args.wasm)
        base: Figures | None = None
        if args.require_baseline:
            base = _trusted_baseline(args.baseline)
        elif args.baseline and args.baseline.is_file():
            base = _manual_baseline(args.baseline)
    except (BudgetError, OSError, json.JSONDecodeError, tomllib.TOMLDecodeError) as err:
        print(f"open-model-budget: {err}", file=sys.stderr)
        return 2
    if args.save:
        args.save.parent.mkdir(parents=True, exist_ok=True)
        args.save.write_text(json.dumps(head, indent=1) + "\n", encoding="utf-8", newline="\n")
    report = [table(base, head)]
    if base is None:
        report.append("\nNo main figures to compare with, so nothing gates.")
    failures: list[str] = []
    if args.gate and base is not None:
        waived = budget_waivers(body)
        failures = gate_failures(base, head, rules, waived)
        if waived:
            report.append(f"\nWaived by the PR body: {', '.join(sorted(waived))}.")
    label = (
        "**Over budget (head figures measured by the pull request's own code):**"
        if args.compare_head is not None
        else "**Over budget:**"
    )
    report += [f"\n{label} {line}" for line in failures]
    text = "\n".join(report) + "\n"
    print(text, end="")
    if args.summary:
        with args.summary.open("a", encoding="utf-8") as summary:
            summary.write("## Open-model budget\n\n" + text)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
