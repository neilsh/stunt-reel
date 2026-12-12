"""Add a main run's browser load figures to their history and warn on growth (#2510, D2).

Reads ``browser-load.cjs``'s JSON (``--results``) and the history so far (``--history``, a JSON
list, missing on the first run), appends this run's entry, keeps the newest ``KEEP``, and prints
a Markdown table of each film's figures against the median of the previous ``WINDOW`` entries.
A figure that grew past ``data/open/rules/budget.toml``'s threshold over that median prints a
GitHub ``::warning::`` line: browser timings vary by runner, so this never fails.

Exit status: 0 always once the inputs read; 2 an input is missing or malformed.

Usage: ``python python/scripts/open_model_load.py --results R --history H --sha S [--summary F]``
"""

from __future__ import annotations

import argparse
import json
import statistics
import sys
import tomllib
from collections.abc import Mapping, Sequence
from pathlib import Path
from typing import Any

RULES = Path("data/open/rules/budget.toml")
#: Previous entries a figure is compared with, by their median.
WINDOW = 5
#: Entries the history keeps.
KEEP = 200

Entry = Mapping[str, Any]


def baseline(history: Sequence[Entry], film: str, figure: str) -> float | None:
    """The median of *figure* for *film* over the last ``WINDOW`` entries that have it."""
    values = [
        e["films"][film][figure] for e in history if figure in e.get("films", {}).get(film, {})
    ][-WINDOW:]
    return statistics.median(values) if values else None


def compare(
    history: Sequence[Entry], entry: Entry, threshold: float
) -> tuple[list[str], list[str]]:
    """The Markdown table rows for *entry* against *history*, and one warning per figure that
    grew more than *threshold* percent over its baseline."""
    rows = [
        "| Film | Figure | median of last runs | this run | change |",
        "|---|---|---:|---:|---:|",
    ]
    warnings = []
    for film, figures in entry["films"].items():
        for figure, value in figures.items():
            before = baseline(history, film, figure)
            change = ""
            if before:
                growth = (value - before) / before * 100
                change = f"{growth:+.1f}%"
                if growth > threshold:
                    warnings.append(
                        f"{film} {figure} grew {growth:.1f}% ({before:,.0f} -> {value:,.0f})"
                        f" over the median of the last {WINDOW} main runs"
                    )
            shown = "" if before is None else f"{before:,.0f}"
            rows.append(f"| {film} | {figure} | {shown} | {value:,} | {change} |")
    return rows, warnings


def _check(history: object, entry: Entry) -> None:
    """Raises ValueError unless *history* is a list of entries and every entry's, *entry*'s
    included, films map each film to numeric figures."""
    if not isinstance(history, list) or not all(isinstance(e, dict) for e in history):
        raise ValueError("the history is not a list of entries")
    for one in [*history, entry]:
        films = one.get("films", {})
        if not isinstance(films, dict) or not all(
            isinstance(figures, dict)
            and all(
                isinstance(v, int | float) and not isinstance(v, bool) for v in figures.values()
            )
            for figures in films.values()
        ):
            raise ValueError(f"entry {one.get('sha')}: its films are not figures by film")


def main(argv: list[str] | None = None) -> int:
    """Command-line entry point; returns the exit code."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--results", type=Path, required=True, help="browser-load.cjs's JSON")
    parser.add_argument("--history", type=Path, required=True, help="the history, rewritten")
    parser.add_argument("--sha", required=True, help="the commit measured")
    parser.add_argument("--root", type=Path, default=Path(), help="the checkout")
    parser.add_argument("--summary", type=Path, help="append the table here, as a job summary")
    args = parser.parse_args(argv)
    try:
        results = json.loads(args.results.read_text(encoding="utf-8"))
        history = (
            json.loads(args.history.read_text(encoding="utf-8")) if args.history.is_file() else []
        )
        threshold = float(
            tomllib.loads((args.root / RULES).read_text(encoding="utf-8"))["threshold_percent"]
        )
        entry = {"sha": args.sha, "browser": results.get("browser"), "films": results["films"]}
        _check(history, entry)
    except (OSError, KeyError, TypeError, ValueError, AttributeError) as err:
        print(f"open-model-load: {err!r}", file=sys.stderr)
        return 2
    rows, warnings = compare(history, entry, threshold)
    args.history.parent.mkdir(parents=True, exist_ok=True)
    args.history.write_text(
        json.dumps([*history, entry][-KEEP:], indent=1) + "\n", encoding="utf-8", newline="\n"
    )
    text = "\n".join(rows) + "\n"
    print(text, end="")
    for line in warnings:
        print(f"::warning::{line}")
    if args.summary:
        with args.summary.open("a", encoding="utf-8") as summary:
            summary.write(f"## Open-model load in the browser ({results.get('browser')})\n\n")
            summary.write(text + "".join(f"\n**Grew:** {line}\n" for line in warnings))
    return 0


if __name__ == "__main__":
    sys.exit(main())
