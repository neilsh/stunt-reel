"""Write the generated sections of a pull request body from the branch as it stands (#3034).

Run it after the last code change and paste its sections into the body. It covers open-model
branches: the per-pack counts, the budget table and the latest blind round's join, each from its
own producer, then a "Still to do" list of what needs a ``Waived:`` line. It writes no reason and
no line that itself waives anything. What it cannot check, the list says.

Exit status: 0, or 2 when a producer failed (the list says which).

Usage: ``mise run pr-sections -- [--body F] [--baseline main.json] [--wasm] [--blind-dir DIR]``
(``--wasm`` needs ``mise run wasm-player`` first).
"""

from __future__ import annotations

import argparse
import importlib
import re
import subprocess
import sys
import tomllib
from pathlib import Path
from typing import TYPE_CHECKING, Any

from stunt_reel.changed_paths import ChangedPathsError, changed_paths, default_base
from stunt_reel.git_env import isolated_env
from stunt_reel.pr_body import budget_waivers

if TYPE_CHECKING:
    from collections.abc import Sequence

# Loaded dynamically because ``python/scripts`` scripts may not import one another (ADR 0061).
budget: Any = importlib.import_module("open_model_budget")
blind: Any = importlib.import_module("blind_sheet")

#: The paths whose change needs blind grades (``.claude/agents/reviewer.md``).
DRAWING = (
    "data/open/props/",
    "data/open/packs/",
    "assets/packs/",
    "crates/stunt-core/src/world/open_model_gen/",
    "crates/stunt-gen/",
)
#: The paths that can change the pack counts or the budget figures.
MODELS = (
    "data/open/",
    "assets/packs/",
    "crates/stunt-scene/",
    "crates/stunt-core/src/world/",
    "crates/stunt-gen/",
    "crates/stunt-gltf/",
    "crates/stunt-open-assets/",
    "Cargo.lock",
    "python/stunt_reel/open_assets.py",
    "python/stunt_reel/open_packs.py",
    "python/scripts/open_model_budget.py",
)
BASELINE = Path("data/open/rules/baseline.json")
#: What CI's gate takes from the base revision (``.github/workflows/open-model-budget.yml``).
GATE_INPUTS = (
    BASELINE,
    budget.RULES,
    Path("python/scripts/open_model_budget.py"),
    Path("python/stunt_reel/pr_body.py"),
)
#: The command ``docs/howto/write-a-stunt-gen-recipe.md`` gives for the per-pack counts.
COUNTS = [
    "cargo",
    "test",
    "--locked",
    "-q",
    "-p",
    "stunt-scene",
    "--lib",
    "print_default_order_pack_counts",
    "--",
    "--ignored",
    "--nocapture",
]


class SectionError(Exception):
    """A producer could not give its figures."""


def pack_counts(root: Path) -> str:
    """The ``pack: count`` lines the ignored Rust test prints, its total last."""
    done = subprocess.run(COUNTS, cwd=root, capture_output=True, text=True, check=False)  # noqa: S603 - fixed cargo arguments
    lines = re.findall(r"^[\w-]+: \d+$", done.stdout, re.MULTILINE)
    if done.returncode != 0 or not lines:
        raise SectionError(f"pack counts: {done.stderr.strip()[-2000:] or 'no counts printed'}")
    return "\n".join(lines)


def unfenced(body: str) -> str:
    """*body* without its fenced code, where no line waives anything."""
    kept: list[str] = []
    fenced = False
    for line in body.splitlines():
        if line.strip().startswith("```"):
            fenced = not fenced
        elif not fenced:
            kept.append(line)
    return "\n".join(kept)


def budget_section(
    root: Path, body: str, baseline: Path | None, *, wasm: bool
) -> tuple[str, list[str]]:
    """The budget table, and one line per gated figure over the gate that *body* does not waive.

    The gate compares with this checkout's committed baseline and rules (CI takes the base
    revision's: :func:`gate_input_note`); the table compares with *baseline* (main's figures)
    when given.
    """
    try:
        head = budget.figures(root, wasm=wasm)
        absent = [key for key in budget.GATED.values() if head.get(key) is None]
        if absent:
            raise SectionError(f"budget: head figures: gated figure {absent[0]} is missing")
        budget._check_numeric(head, "head figures of", root)
        rules = tomllib.loads((root / budget.RULES).read_text(encoding="utf-8"))
        committed = budget._trusted_baseline(root / BASELINE)
        shown = budget._manual_baseline(baseline) if baseline else committed
    except (budget.BudgetError, OSError, ValueError) as error:
        raise SectionError(f"budget: {error}") from error
    text = budget.table(shown, head)
    if baseline is None:
        measured = committed.get("_provenance", {}).get("measured_on", "undated")
        text = text.replace("| main |", f"| baseline.json ({measured}), not main |", 1)
    return text, budget.gate_failures(committed, head, rules, budget_waivers(body))


def gate_input_note(root: Path) -> list[str]:
    """The to-do naming each of :data:`GATE_INPUTS` not verified equal to the base's copy."""
    base = default_base(root)
    differ = []
    for path in GATE_INPUTS:
        done = subprocess.run(  # noqa: S603 - fixed git arguments
            ["git", "show", f"{base}:{path.as_posix()}"],  # noqa: S607 - git from PATH
            cwd=root,
            env=isolated_env(keep_index=False),
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            check=False,
        )
        here = root / path
        if (
            done.returncode != 0
            or not here.is_file()
            or done.stdout.splitlines() != here.read_text(encoding="utf-8").splitlines()
        ):
            differ.append(path.name)
    if not differ:
        return []
    note = (
        f"budget gate: {', '.join(differ)} not verified equal to {base}'s; the gate here used"
        " this checkout's and CI uses the base's, so its answer may differ"
    )
    return [note]


def blind_section(
    root: Path, folder: Path, paths: Sequence[str], body: str
) -> tuple[str, list[str]]:
    """The join of the round in *folder*, and what it still needs or could not check.

    No join is given for a round with no rows, or with grades older than its key. A round is
    reported as stale when its key is older than a drawing file of *paths*, and as unchecked
    against one that is missing.
    """
    key, grades = folder / "key.csv", folder / "grades.csv"

    def no_round(why: str) -> tuple[str, list[str]]:
        need = f"blind grades: {why}; grade the changed ids, or say"
        return "", [f"{need} `Blind grades: none — no prop draws differently`"]

    if not (key.is_file() and grades.is_file()):
        return no_round("no key.csv and grades.csv")
    drawn = key.stat().st_mtime
    if grades.stat().st_mtime < drawn:
        return no_round("grades.csv is older than key.csv, so it grades an earlier draw")
    try:
        rows = blind.read_key(key)
        text = blind.join(rows, blind.read_grades(grades.read_text(encoding="utf-8")))
        ids = sorted(row["id"] for row in rows)
    except (OSError, ValueError, KeyError) as error:
        raise SectionError(f"blind grades: {error}") from error
    if not rows:
        return no_round("key.csv lists no row")
    coverage = (
        f"blind grades: coverage not checked: confirm these {len(ids)} ids are every id the diff"
        f" changes, graded at the head by the final Opus round: {', '.join(ids)}"
    )
    todo = [coverage]
    gone = [p for p in paths if not (root / p).is_file()]
    if gone:
        todo.append(
            f"blind grades: {len(gone)} changed drawing path(s) deleted or missing, such as"
            f" {gone[0]}, so the round's age is not checked against them: grade again, or confirm"
            " the round is later"
        )
    newer = [p for p in paths if (root / p).is_file() and (root / p).stat().st_mtime > drawn]
    if newer:
        todo.append(f"blind grades: {newer[0]} changed after this round was drawn; grade again")
    waivers = unfenced(body)
    for match in re.finditer(r"^\| (0x[0-9A-Fa-f]{4}) \| ([\w-]+) \|", text, re.MULTILINE):
        prop, verdict = match.groups()
        link = r"(?=.*https://[^\s<>)]+)" if verdict == "too-close" else ""
        waived = re.search(rf"^Waived: {prop} {verdict} — (?!<){link}\S", waivers, re.MULTILINE)
        if not waived:
            who = (
                " (only Neil's recorded answer waives it: link it on the line)"
                if verdict == "too-close"
                else ""
            )
            todo.append(f"{prop} is {verdict}: fix it or add its `Waived:` line{who}")
        elif verdict == "too-close":
            todo.append(
                f"{prop} is too-close, waived by a link not opened here: confirm it is Neil's"
                " recorded answer"
            )
    heading = f"Latest round, {len(rows)} ids (add its round, commit and grader):"
    return f"{heading}\n\n{text}", todo


def sections(
    root: Path,
    paths: Sequence[str],
    body: str,
    *,
    baseline: Path | None = None,
    wasm: bool = False,
    blind_dir: Path | None = None,
) -> tuple[str, int]:
    """The Markdown for a branch changing *paths*, and the exit status."""
    out: list[str] = []
    todo: list[str] = []
    status = 0
    models = [p for p in paths if p.startswith(MODELS)]
    drawing = [p for p in paths if p.startswith(DRAWING)]
    if models:
        try:
            out.append(f"## Pack counts\n\n```text\n{pack_counts(root)}\n```")
        except SectionError as error:
            todo.append(str(error))
            status = 2
        try:
            table, over = budget_section(root, body, baseline, wasm=wasm)
            out.append(f"## Budget\n\n{table}")
            todo += over
            if baseline:
                todo.append(
                    f"budget table: its main column is {baseline.as_posix()}'s; not checked that"
                    " those are current main's figures"
                )
        except SectionError as error:
            todo.append(str(error))
            status = 2
        todo += gate_input_note(root)
        if wasm:
            todo.append(
                "wasm figures: they time whatever player is in site/src/wasm/player; not checked"
                " that it is built from this tree (run `mise run wasm-player` first)"
            )
        elif not re.search(r"^Waived: wasm load — (?!<)\S", unfenced(body), re.MULTILINE):
            todo.append(
                "wasm load not measured: run `mise run wasm-player`, then rerun with --wasm, or"
                " add `Waived: wasm load — <why>` to the body"
            )
    if drawing:
        try:
            text, needs = blind_section(root, blind_dir or root / blind.BLIND_DIR, drawing, body)
            out += [f"## Blind grades\n\n{text}"] if text else []
            todo += needs
        except SectionError as error:
            todo.append(str(error))
            status = 2
    if not models:
        out.append("No path this command lists as open-model changed, so it generated no figure.")
    todo.append(
        "not derived: add `Waived: <requirement> — <why>` for each plan or issue requirement not met"
    )
    out.append("## Still to do (not for the body)\n\n" + "\n".join(f"- {line}" for line in todo))
    return "\n\n".join(out) + "\n", status


def main(argv: Sequence[str] | None = None) -> int:
    """Print the sections for the checkout in the working directory."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--body", type=Path, help="the PR body so far, for its Waived: lines")
    parser.add_argument("--baseline", type=Path, help="main's budget figures, as --save wrote them")
    parser.add_argument("--wasm", action="store_true", help="also time the built player's wasm fit")
    parser.add_argument("--blind-dir", type=Path, help="the folder of key.csv and grades.csv")
    args = parser.parse_args(argv)
    root = Path.cwd()
    try:
        body = args.body.read_text(encoding="utf-8") if args.body else ""
        paths = changed_paths(root)
    except (OSError, ChangedPathsError) as error:
        print(f"pr-sections: {error}", file=sys.stderr)
        return 2
    text, status = sections(
        root, paths, body, baseline=args.baseline, wasm=args.wasm, blind_dir=args.blind_dir
    )
    print(text, end="")
    return status


if __name__ == "__main__":
    sys.exit(main())
