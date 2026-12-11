"""Houses on their lots: a lawn or yard, its paths and beds, and the buildings standing on it.

The sand3d pack's house family (rows/house.toml; docs/howto/write-a-sand3d-family-template.md).
The game's house shapes are lots more than houses: a lawn with one or two houses, a paved yard
with a shed, a hedged plot with a mound, a bare slab. So a row lists its lot's pieces, each a
kind and a box in fractions of the prop's box, and the template draws each kind into its box;
the model is exactly W x L x H mm, its floor the ground slab or its lowest piece.
"""

import sand3d as s3d
from parts.box import Box
from parts.lot import KINDS, check, fraction, piece
from parts.solid import block
from parts.style import facets_for

#: The ground slab's usual height, and how far a bed stands above it, of H: thin enough to
#: read as ground, a bed a touch prouder than the lawn so the two never fight for a pixel.
GROUND = 0.01
BED = 0.02
#: The kinds of piece a row may list: the lot kinds and a bed lying on the lawn.
HOUSE_KINDS = (*KINDS, "bed")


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
            round (an upright many-sided block: a round building, a tank), cone, mound (a low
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
        check(kind, (x0, x1, y0, y1, z0, z1), HOUSE_KINDS, outline)
        span = (0, min(1, (ground_h if ground else 0) + BED)) if kind == "bed" else (z0, z1)
        where = fraction(box, x0, x1, y0, y1, *span)
        parts.append(piece(kind, where, colour, n, *outline))
    assert parts, "a lot needs a ground or a piece"
    return s3d.assembly("house", *parts)
