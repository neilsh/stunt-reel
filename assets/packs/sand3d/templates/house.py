"""Houses on their lots: a lawn or yard, its paths and beds, and the buildings standing on it.

The sand3d pack's house family (rows/house.toml; docs/howto/write-a-sand3d-family-template.md).
The game's house shapes are lots more than houses: a lawn with one or two houses, a paved yard
with a shed, a hedged plot with a mound, a bare slab. So a row lists its lot's pieces, each a
kind and a box in fractions of the prop's box, and the template draws each kind into its box;
the model is exactly W x L x H mm, its floor the ground slab or its lowest piece.
"""

from typing import Literal, get_args

import sand3d as s3d
from parts.box import Box
from parts.roof import gable, hip, pyramid
from parts.solid import block, cylinder_in, prism
from parts.style import facets_for, paint

#: The ground slab's usual height, and how far a bed stands above it, of H: thin enough to
#: read as ground, a bed a touch prouder than the lawn so the two never fight for a pixel.
GROUND = 0.01
BED = 0.02
#: A piece thinner than this, of its axis, is drawn this thick (a hedge drawn as one wall).
THIN = 0.01
#: A shed roof's side outline, rising toward +u.
SHED = ((0, 0), (1, 0), (1, 1))
#: The kinds of piece a row may list, each drawing into its own box.
Kind = Literal[
    "block", "bed", "gable_x", "gable_y", "hip", "pyramid",
    "shed_+x", "shed_-x", "shed_+y", "shed_-y", "round", "mound", "plan", "side_x", "side_y",
]  # fmt: skip
#: The kinds that take an outline as a ninth item.
OUTLINED = {"plan", "side_x", "side_y"}
KINDS = get_args(Kind)


def house(
    L: float,
    W: float,
    H: float,
    *,
    budget: int,
    seed: int = 0,
    ground: str = "#4c6a1e",
    ground_h: float = GROUND,
    pieces: tuple[tuple[object, ...], ...] = (),
) -> object:
    """A lot filling W x L x H mm: a ground slab and its pieces.

    Params, each read from the shape's sheet:
        ground: the lot's main surface (lawn, paving, earth), a swatch name or #rrggbb; empty
            for a shape with no lot (a building standing on its own).
        ground_h: the ground slab's height, of H: 0.01 under buildings; 1 for a bare flat lot,
            or 1 less 0.02 when beds lie on it, so the model still fills its box.
        pieces: each [kind, x0, x1, y0, y1, z0, z1, colour], the fractions of the box it fills
            (x -X to +X, y -Y to +Y, z floor to top) and its colour. Kinds: block (walls, a
            slab, a hedge), bed (a path, drive or flower bed lying on the lawn; z ignored),
            gable_x and gable_y (a pitched roof whose ridge runs along x or y), hip, pyramid,
            shed_+x, shed_-x, shed_+y, shed_-y (a roof or wedge rising toward that side),
            round (an upright many-sided block: a round building, a tank), mound (a low
            hipped heap: a planted mound, a rockery), and three that take a ninth item, an
            outline of [u, v] points in fractions of the piece's box that reaches 0 and 1 on
            both: plan (a top view, u -X to +X and v -Y to +Y, stood up from z0 to z1: an
            octagon, an L-shaped wing, a diamond bed), side_x (a side view, u -Y to +Y and v up,
            pushed through x) and side_y (a front view, u -X to +X and v up, pushed along y).
    """
    del seed  # every lot is drawn from its row alone
    box = Box(W, L, H)
    n = max(8, facets_for(budget))
    parts = []
    if ground:
        parts.append(block(fraction(box, 0, 1, 0, 1, 0, ground_h), colour=ground, name="ground"))
    for kind, x0, x1, y0, y1, z0, z1, colour, *outline in pieces:
        assert kind in KINDS, kind
        assert len(outline) == (kind in OUTLINED), (kind, outline)
        for lo, hi in ((x0, x1), (y0, y1), (z0, z1)):
            assert 0 <= lo < hi <= 1, (kind, lo, hi)
        span = (0, min(1, (ground_h if ground else 0) + BED)) if kind == "bed" else (z0, z1)
        where = fraction(box, x0, x1, y0, y1, *span)
        parts.append(piece(kind, where, colour, n, *outline))
    assert parts, "a lot needs a ground or a piece"
    return s3d.assembly("house", *parts)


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
