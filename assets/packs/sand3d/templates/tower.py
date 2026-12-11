"""Towers on their city lots: a paved slab, its low wings and the windowed tower over them.

The sand3d pack's tower family (rows/tower.toml; docs/howto/write-a-sand3d-family-template.md).
The game's tower shapes are as varied as its houses: a slab tower on a plaza, a wedge or
hexagonal tower over a podium, a pair of slim towers, a stepped monument, an arch. So a row
lists its pieces, as house's rows do, and adds one kind of its own: `tower`, a block with a
window band per storey where the budget pays for them, else full-height window strips.
The model is exactly W x L x H mm, its floor its lowest piece.
"""

import sand3d as s3d
from parts.box import Box
from parts.lot import KINDS, check, cost, fraction, piece
from parts.solid import block
from parts.style import facets_for

#: A storey's height in mm: a tower piece gets one window band per storey it holds.
STOREY = 3500.0
#: Of a storey, where its window band starts and how tall it is; a window's depth, of the
#: tower's shorter side (the walls behind stand inset by that much); the rim's height, of a storey.
SILL, BAND, DEPTH, RIM = 0.35, 0.35, 0.03, 0.12
#: Triangles one window band or strip costs (four slabs) and a tower piece's core and rim.
BAND_TRIS, TOWER_TRIS = 48, 24
#: The windows' colour unless a row gives one: a blue-grey glass, lighter than `glass` so a
#: band reads as a window and not a gap on the island's grey towers.
GLASS = "#50607a"
#: The kinds of piece a row may list: the lot kinds and a windowed tower.
TOWER_KINDS = (*KINDS, "tower")


def tower(
    L: float,
    W: float,
    H: float,
    *,
    budget: int,
    seed: int = 0,
    pieces: tuple[tuple[object, ...], ...] = (),
) -> object:
    """A tower lot filling W x L x H mm: its pieces, each read from the shape's sheet.

    Params:
        pieces: each [kind, x0, x1, y0, y1, z0, z1, colour], the fractions of the box it fills
            (x -X to +X, y -Y to +Y, z floor to top) and its colour, a swatch name or #rrggbb.
            Kinds: tower (a tower's shaft: a block with windows and a rim at its top; a ninth
            item gives the windows' colour, a blue-grey glass by default), block (a
            plaza slab, a podium, a plain shaft, a plinth), gable_x and gable_y (a pitched
            roof whose ridge runs along x or y), hip, pyramid (a pointed cap), shed_+x,
            shed_-x, shed_+y, shed_-y (a wedge rising toward that side: a slanted roof), round
            (an upright many-sided block: a round tower, a drum), cone (a spire), mound (a
            low hipped heap), and three that take a ninth item, an outline of [u, v] points in
            fractions of the piece's box that reaches 0 and 1 on both: plan (a top view, u -X
            to +X and v -Y to +Y, stood up from z0 to z1: a hexagonal or wedge-shaped tower,
            an L-shaped wing), side_x (a side view, u -Y to +Y and v up, pushed through x: a
            stepped or pointed shaft) and side_y (a front view, u -X to +X and v up, pushed
            along y: an arch).
    """
    del seed  # every lot is drawn from its row alone
    assert pieces, "a tower lot needs a piece"
    box = Box(W, L, H)
    n = max(8, facets_for(budget))
    towers = sum(p[0] == "tower" for p in pieces)
    spare = budget - sum(
        TOWER_TRIS if p[0] == "tower" else cost(str(p[0]), n, list(p[8:])) for p in pieces
    )
    share = spare // towers if towers else 0
    parts = []
    for kind, x0, x1, y0, y1, z0, z1, colour, *extra in pieces:
        spans = (x0, x1, y0, y1, z0, z1)
        if kind == "tower":
            assert len(extra) <= 1, (kind, extra)
            check("block", spans, KINDS, [])
            parts += windowed(fraction(box, *spans), colour, share, *extra)
        else:
            check(kind, spans, TOWER_KINDS, extra)
            parts.append(piece(kind, fraction(box, *spans), colour, n, *extra))
    return s3d.assembly("tower", *parts)


def windowed(box: Box, colour: str, spare: int, glass: str = GLASS) -> list[object]:
    """A tower shaft filling `box`: a core inset behind its windows and a rim at its top flush
    with the box's sides. The windows are a band per storey when `spare` triangles pay for
    them all, else up to three full-height strips on each face, else none."""
    rim = min(box.h * 0.5, STOREY * RIM)
    storeys = int((box.h - rim) // STOREY)
    strips = min(3, spare // BAND_TRIS)
    if storeys <= 0 or strips <= 0:
        return [block(box, colour=colour, kind="concrete", name="shaft")]
    t = min(box.w, box.l) * DEPTH
    core = box.inset(t, t, 0)
    parts = [
        block(Box(core.w, core.l, box.h - rim, box.x, box.y, box.z), colour=colour, name="core"),
        block(Box(box.w, box.l, rim, box.x, box.y, box.z + box.h - rim), colour=colour, name="rim"),
    ]
    if spare >= storeys * BAND_TRIS:
        step = (box.h - rim) / storeys
        spans = [(box.z + step * (k + SILL), step * BAND, 0.0, 1.0) for k in range(storeys)]
    else:  # full-height strips between piers: 2 * strips + 1 equal cells across each face
        cell = 1 / (2 * strips + 1)
        z = box.z + STOREY * SILL
        spans = [
            (z, box.z + box.h - rim - z, cell * (2 * k + 1), cell * (2 * k + 2))
            for k in range(strips)
        ]
    for z, h, a, b in spans:
        parts += [
            block(pane, colour=glass, kind="glass", name="window")
            for pane in faces(box, t, z, h, a, b)
        ]
    return parts


def faces(box: Box, t: float, z: float, h: float, a: float, b: float) -> list[Box]:
    """Four `t` mm deep window slabs flush with `box`'s sides, from `z` up `h` mm, each
    spanning fractions `a` to `b` along its face (the ±x faces stop `t` short of the corners)."""
    out = []
    for sign in (-1, 1):
        u0, u1 = box.w * (a - 0.5), box.w * (b - 0.5)
        out.append(Box(u1 - u0, t, h, box.x + (u0 + u1) / 2, box.y + sign * (box.l - t) / 2, z))
        inner = box.l - 2 * t
        v0, v1 = inner * (a - 0.5), inner * (b - 0.5)
        out.append(Box(t, v1 - v0, h, box.x + sign * (box.w - t) / 2, box.y + (v0 + v1) / 2, z))
    return out
