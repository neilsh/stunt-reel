"""Frame time of the modern look per film and effect: variants, spans, figures and the margin check.

``python/scripts/modern_bench.py`` runs the renders; this module holds what it decides and
writes, so tests cover it without a renderer.
"""

from __future__ import annotations

import json
import statistics
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from collections.abc import Iterable, Mapping, Sequence

#: Ticks a film's span covers, like the 300-tick spans of research/render-perf/.
SPAN_TICKS = 300
#: The regression margin, about twice the 9.6% quiet-machine spread of one binary against itself
#: (research/render-perf/lavapipe-timing-noise.md § 1).
DEFAULT_MARGIN = 0.20
FIGURES_VERSION = 1


@dataclass(frozen=True)
class Variant:
    """A named set of ``--look modern`` flags; ``defaults`` adds none."""

    name: str
    flags: tuple[str, ...] = ()


#: Defaults, each opt-in effect on, then each default effect off
#: (crates/stunt-cli/src/config/mod.rs).
VARIANTS: tuple[Variant, ...] = (
    Variant("defaults"),
    Variant("clouds", ("--clouds",)),
    Variant("sun-shadows", ("--sun-shadows",)),
    Variant("ambient-occlusion", ("--ambient-occlusion",)),
    Variant("no-detail", ("--no-detail",)),
    Variant("no-grade", ("--no-grade",)),
    Variant("no-bloom", ("--no-bloom",)),
    Variant("no-antialias", ("--no-antialias",)),
    Variant("no-cel", ("--no-cel",)),
    Variant("no-lamp-lights", ("--no-lamp-lights",)),
)


def pick_variants(names: Sequence[str] | None) -> tuple[Variant, ...]:
    """The variants *names* lists, in :data:`VARIANTS` order; all when *names* is empty.

    Raises ``ValueError`` naming an unknown variant.
    """
    if not names:
        return VARIANTS
    known = {v.name for v in VARIANTS}
    if unknown := [n for n in names if n not in known]:
        raise ValueError(
            f"unknown variant {', '.join(unknown)}; known: {', '.join(v.name for v in VARIANTS)}"
        )
    return tuple(v for v in VARIANTS if v.name in names)


def span_of(captured: Iterable[int], length: int = SPAN_TICKS) -> tuple[int, int]:
    """The inclusive span of up to *length* ticks centred in the captured ticks' range."""
    ticks = list(captured)
    if not ticks:
        raise ValueError("the capture holds no ticks")
    lo, hi = min(ticks), max(ticks)
    if hi - lo + 1 <= length:
        return lo, hi
    first = (lo + hi + 1 - length) // 2
    return first, first + length - 1


def ms_per_frame(loop_ms: Sequence[float], span: tuple[int, int]) -> float:
    """The median loop time of *loop_ms* over the span's frame count."""
    return statistics.median(loop_ms) / (span[1] - span[0] + 1)


def figures(
    machine: Mapping[str, str],
    spans: Mapping[str, tuple[int, int]],
    runs: Mapping[str, Mapping[str, Sequence[float]]],
) -> dict[str, Any]:
    """The figures document: *machine*, each film's span, and its runs and ms/frame per variant."""
    return {
        "version": FIGURES_VERSION,
        "machine": dict(machine),
        "films": {
            film: {
                "span": list(spans[film]),
                "loop_ms": {v: list(ms) for v, ms in by_variant.items()},
                "ms_per_frame": {
                    v: round(ms_per_frame(ms, spans[film]), 3) for v, ms in by_variant.items()
                },
            }
            for film, by_variant in runs.items()
        },
    }


def read_figures(text: str) -> dict[str, Any]:
    """A figures document from its JSON; raises ``ValueError`` on another version."""
    doc = json.loads(text)
    if not isinstance(doc, dict) or doc.get("version") != FIGURES_VERSION:
        raise ValueError(f"not a version {FIGURES_VERSION} modern-bench figures file")
    return doc


def table(doc: Mapping[str, Any]) -> str:
    """A Markdown table of ms/frame: one row per film, one column per variant."""
    films = doc["films"]
    variants: list[str] = []
    for film in films.values():
        variants += [v for v in film["ms_per_frame"] if v not in variants]
    lines = [
        "| Film | Span | " + " | ".join(f"`{v}`" for v in variants) + " |",
        "|---|---|" + "---:|" * len(variants),
    ]
    for name, film in films.items():
        first, last = film["span"]
        cells = [
            f"{film['ms_per_frame'][v]:.1f}" if v in film["ms_per_frame"] else "-" for v in variants
        ]
        lines.append(f"| {name} | `{first}..={last}` | " + " | ".join(cells) + " |")
    return "\n".join(lines) + "\n"


def regressions(
    baseline: Mapping[str, Any], current: Mapping[str, Any], margin: float
) -> list[str]:
    """One line per film and variant both documents hold whose ms/frame rose past *margin*.

    A cell only one side holds is not compared; a span that differs is reported, since its
    figures do not compare.
    """
    found: list[str] = []
    for name, film in current["films"].items():
        base = baseline["films"].get(name)
        if base is None:
            continue
        if base["span"] != film["span"]:
            found.append(f"{name}: span {film['span']} differs from the baseline's {base['span']}")
            continue
        for variant, now in film["ms_per_frame"].items():
            then = base["ms_per_frame"].get(variant)
            if then is not None and now > then * (1 + margin):
                found.append(
                    f"{name} {variant}: {now:.1f} ms/frame, {now / then - 1:+.1%} over the "
                    f"baseline's {then:.1f} (margin {margin:.0%})"
                )
    return found
