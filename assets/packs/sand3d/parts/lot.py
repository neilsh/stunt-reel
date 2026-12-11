"""Pieces of a lot: each a kind and a box in fractions of the prop's box, drawn into that box.

The house and tower templates list each row's pieces (docs/howto/write-a-sand3d-family-template.md
§8); this module cuts a piece's box and draws the kinds they share.
"""

from typing import Literal, get_args

import sand3d as s3d

from parts.box import Box
from parts.roof import gable, hip, pyramid
from parts.solid import block, cone_in, cylinder_in, prism
from parts.style import paint

#: A piece thinner than this, of its axis, is drawn this thick (a hedge drawn as one wall).
THIN = 0.01
#: A shed roof's side outline, rising toward +u.
SHED = ((0, 0), (1, 0), (1, 1))
#: The kinds of piece every lot template draws, each into its own box.
Kind = Literal[
    "block", "gable_x", "gable_y", "hip", "pyramid", "shed_+x", "shed_-x", "shed_+y", "shed_-y",
    "round", "cone", "mound", "plan", "side_x", "side_y",
]  # fmt: skip
KINDS = get_args(Kind)
#: The kinds that take an outline as a ninth item.
OUTLINED = {"plan", "side_x", "side_y"}
#: Rough triangles each kind costs, for a template sharing its budget out; round kinds cost
#: about 4 per facet and outlined ones 4 per point, counted by `cost`.
COST = {"round": 4, "cone": 4, "plan": 4, "side_x": 4, "side_y": 4}


def fraction(box: Box, x0: float, x1: float, y0: float, y1: float, z0: float, z1: float) -> Box:
    """The part of `box` between the given fractions on each axis, at least `THIN` of each."""
    x0, x1 = widen(x0, x1)
    y0, y1 = widen(y0, y1)
    z0, z1 = widen(z0, z1)
    return Box(
        box.w * (x1 - x0),
        box.l * (y1 - y0),
        box.h * (z1 - z0),
        box.x - box.w / 2 + box.w * (x0 + x1) / 2,
        box.y - box.l / 2 + box.l * (y0 + y1) / 2,
        box.z + box.h * z0,
    )


def widen(a: float, b: float) -> tuple[float, float]:
    """The span `a`-`b` grown to `THIN` about its middle, kept within 0-1."""
    if b - a >= THIN:
        return a, b
    a = min(max(0.0, (a + b - THIN) / 2), 1 - THIN)
    return a, a + THIN


def check(kind: str, spans: tuple[float, ...], kinds: tuple[str, ...], extra: list) -> None:
    """Assert `kind` is among `kinds`, an outlined kind has its outline and each of the three
    spans in `spans` (x0, x1, y0, y1, z0, z1) runs upward within 0-1."""
    assert kind in kinds, kind
    assert len(extra) == (kind in OUTLINED), (kind, extra)
    for lo, hi in zip(spans[::2], spans[1::2], strict=True):
        assert 0 <= lo < hi <= 1, (kind, lo, hi)


def cost(kind: str, n: int, extra: list) -> int:
    """About how many triangles a piece of `kind` holds: `n` facets for a round one, its
    outline's points for an outlined one, else a box's 12."""
    if kind in {"round", "cone"}:
        return COST[kind] * n
    if kind in OUTLINED:
        return COST[kind] * len(extra[0])
    return 12


def piece(kind: str, box: Box, colour: str, n: int, outline: object = ()) -> object:
    """One piece of `kind` filling `box` in `colour`; round pieces take `n` facets, outlined
    ones their `outline`."""
    if kind == "plan":
        return plan(box, outline, colour)
    if kind in {"side_x", "side_y"}:
        points = [(float(u), float(v)) for u, v in outline]
        return prism(box, points, along=kind[-1], colour=colour, kind="concrete", name="side")
    if kind in {"block", "bed"}:
        return block(box, colour=colour, kind="concrete", name=kind)
    if kind in {"gable_x", "gable_y"}:
        return gable(box, ridge=kind[-1], colour=colour)
    if kind == "hip":
        return hip(box, colour=colour)
    if kind == "pyramid":
        return pyramid(box, colour=colour)
    if kind == "round":
        return cylinder_in(box, n=n, colour=colour, kind="concrete", name="round")
    if kind == "cone":
        return cone_in(box, n=n, colour=colour, kind="concrete", name="cone")
    if kind == "mound":
        return hip(box, ridge=0.6, colour=colour)
    return shed(box, kind[-2:], colour)


def shed(box: Box, toward: str, colour: str) -> object:
    """A wedge filling `box`, its top sloping up toward `toward` ("+x", "-x", "+y", "-y")."""
    outline = SHED if toward[0] == "+" else tuple((1 - u, v) for u, v in SHED)
    along = "x" if toward[1] == "y" else "y"
    return prism(box, list(outline), along=along, colour=colour, kind="ceramic", name="shed")


def plan(box: Box, outline: object, colour: str) -> object:
    """A top-view `outline` (fractions of `box`, u -X to +X, v -Y to +Y) stood up through `box`."""
    points = [((float(u) - 0.5) * box.w, (float(v) - 0.5) * box.l) for u, v in outline]
    ob = s3d.extrude("plan", s3d.poly(points), h=box.h)
    return paint(s3d.at(ob, x=box.x, y=box.y, z=box.z), colour, "concrete")
