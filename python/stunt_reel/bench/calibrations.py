"""The graders that passed the error readout's calibration.

``research/parity/readouts/calibrations.toml`` holds one ``[[pass]]`` per calibration PASS. A pass
covers one procedure: the grader and tie-break grader (``MODEL#VARIANT``), the sheet layout
(``SHEET_LAYOUT``) and the categories digest.
"""

from __future__ import annotations

import re
import tomllib
from dataclasses import dataclass
from typing import TYPE_CHECKING

from stunt_reel.bench.planes import BenchError

if TYPE_CHECKING:
    from pathlib import Path

__all__ = ["LEAD_FILMS", "Procedure", "check_grader", "entry_text", "has_pass"]


#: Films whose calibration counts only after it passes twice in a row (error-grading.md).
LEAD_FILMS = frozenset({"intro"})
_GRADER = re.compile(r"[^#\s\"\\]+#[^#\s\"\\]+")


@dataclass(frozen=True)
class Procedure:
    """What a calibration PASS covers."""

    grader: str
    tiebreak_grader: str
    layout: int
    categories_digest: str


def check_grader(text: str) -> str:
    """*text*, if it is ``MODEL#VARIANT``; raises ``BenchError`` otherwise."""
    if not _GRADER.fullmatch(text):
        raise BenchError(
            f"grader {text!r} is not MODEL#VARIANT, such as opencode-go/deepseek-v4.1-flash#high"
        )
    return text


def has_pass(path: Path, procedure: Procedure) -> bool:
    """Whether *path* records a PASS for *procedure*; a pass marked ``lead`` does not count.

    Raises ``BenchError`` if *path* is not a calibrations file; ``OSError`` if unreadable.
    """
    try:
        passes = tomllib.loads(path.read_text(encoding="utf-8"))["pass"]
        return any(
            not entry.get("lead", False)
            and Procedure(
                entry["grader"],
                entry["tiebreak_grader"],
                entry["layout"],
                entry["categories_digest"],
            )
            == procedure
            for entry in passes
        )
    except (tomllib.TOMLDecodeError, KeyError, TypeError, AttributeError) as err:
        raise BenchError(f"{path} is not a calibrations file: {err!r}") from err


def entry_text(procedure: Procedure, film: str, date: str, revision: str, figures: str) -> str:
    """The ``[[pass]]`` block for a calibration that passed, marked ``lead`` for a lead film."""
    lines = [
        "[[pass]]",
        f'grader = "{procedure.grader}"',
        f'tiebreak_grader = "{procedure.tiebreak_grader}"',
        f"layout = {procedure.layout}",
        f'categories_digest = "{procedure.categories_digest}"',
        f'film = "{film}"',
        f'date = "{date}"',
        f'revision = "{revision}"',
        f'figures = "{figures}"',
    ]
    if film in LEAD_FILMS:
        lines.append("lead = true  # delete once a second run in a row has passed")
    return "\n".join(lines) + "\n"
