"""Towers on their city lots: a paved slab, its low wings and the windowed tower over them.

The sand3d pack's tower family (rows/tower.toml; docs/howto/write-a-sand3d-family-template.md).
The game's tower shapes are as varied as its houses: a slab tower on a plaza, a wedge or
hexagonal tower over a podium, a pair of slim towers, a stepped monument, an arch. So a row
lists its pieces, as house's rows do, and adds two kinds of its own: `tower`, a shaft with
windows, a glazed lobby and a roof kit (plant room, mast, water tank), each as the budget
allows; and `tower_plan`, a shaped shaft (hexagon, wedge) banded with windows. The models need
not copy the game's: a little more detail than it draws is the aim.
The model is exactly W x L x H mm, its floor its lowest piece.
"""

import sand3d as s3d
from parts.box import Box
from parts.lot import KINDS, check, cost, fraction, piece
from parts.solid import block, cylinder_in
from parts.style import facets_for, mix, paint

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
#: Of a storey, the glazed lobby's height; of the shaft, at most how tall its roof kit
#: stands (plant room, mast, water tank), and at most this many mm.
LOBBY, ROOF, ROOF_MM = 0.8, 0.08, 4000.0
#: Triangles the roof kit costs (plant room and mast; a water tank adds about 4 a facet).
KIT_TRIS = 24
#: The kinds of piece a row may list: the lot kinds and the two windowed towers.
TOWER_KINDS = (*KINDS, "tower", "tower_plan")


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
            Kinds: tower (a tower's shaft: a block with windows, a rim, and on a shaft reaching
            the box's top a roof kit; a ninth item gives the windows' colour, a blue-grey glass
            by default), tower_plan (a shaft whose top view is a ninth item's outline, as plan
            takes it, banded with windows; a tenth item gives their colour), block (a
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
    assert pieces, "a tower lot needs a piece"
    box = Box(W, L, H)
    n = max(8, facets_for(budget))
    towers = sum(p[0] in {"tower", "tower_plan"} for p in pieces)
    spare = budget - sum(shaft_cost(str(p[0]), n, list(p[8:])) for p in pieces)
    share = spare // towers if towers else 0
    parts = []
    for k, (kind, x0, x1, y0, y1, z0, z1, colour, *extra) in enumerate(pieces):
        spans = (x0, x1, y0, y1, z0, z1)
        if kind == "tower":
            assert len(extra) <= 1, (kind, extra)
            check("block", spans, KINDS, [])
            top = z1 == 1
            parts += windowed(fraction(box, *spans), colour, share, top, mix(seed, k), *extra)
        elif kind == "tower_plan":
            assert len(extra) in {1, 2}, (kind, extra)
            check("plan", spans, KINDS, extra[:1])
            parts += banded(fraction(box, *spans), colour, share, *extra)
        else:
            check(kind, spans, TOWER_KINDS, extra)
            parts.append(piece(kind, fraction(box, *spans), colour, n, *extra))
    return s3d.assembly("tower", *parts)


def shaft_cost(kind: str, n: int, extra: list[object]) -> int:
    """The triangles a piece holds before any window or roof kit: a tower's core and rim, a
    shaped tower's core and rim (8 a corner), else the piece's own `cost`."""
    if kind == "tower":
        return TOWER_TRIS
    if kind == "tower_plan":
        return 8 * len(extra[0])  # type: ignore[arg-type]
    return cost(kind, n, extra)


def windowed(
    box: Box, colour: str, spare: int, top: bool, seed: int, glass: str = GLASS
) -> list[object]:
    """A tower shaft filling `box`: a core inset behind its windows and a rim flush with the
    box's sides, then, as `spare` triangles allow, in this order: one window strip a face, a
    roof kit (only when `top`, the shaft reaching the box's top; `seed` places it), a glazed
    lobby, and more strips or a window band per storey."""
    roof = min(box.h * ROOF, ROOF_MM) if top and spare >= BAND_TRIS + KIT_TRIS else 0.0
    shaft = Box(box.w, box.l, box.h - roof, box.x, box.y, box.z)
    rim = min(shaft.h * 0.5, STOREY * RIM)
    storeys = int((shaft.h - rim) // STOREY)
    if storeys <= 0 or spare < BAND_TRIS:
        return [block(box, colour=colour, kind="concrete", name="shaft")]
    t = min(box.w, box.l) * DEPTH
    core = shaft.inset(t, t, 0)
    parts = [
        block(Box(core.w, core.l, shaft.h - rim, box.x, box.y, box.z), colour=colour, name="core"),
        block(
            Box(box.w, box.l, rim, box.x, box.y, box.z + shaft.h - rim), colour=colour, name="rim"
        ),
    ]
    spare -= BAND_TRIS
    if roof:
        kit = roof_kit(box, roof, spare - KIT_TRIS, seed)
        parts += kit
        spare -= KIT_TRIS + (len(kit) > 2) * 4 * KIT_FACETS
    base = box.z
    if storeys >= 3 and spare >= BAND_TRIS:
        parts += panes(faces(box, t, base, STOREY * LOBBY, 0.0, 1.0), glass)
        spare -= BAND_TRIS
        base += STOREY
    height = box.z + shaft.h - rim - base
    floors = int(height // STOREY)
    if floors and spare + BAND_TRIS >= floors * BAND_TRIS:
        step = height / floors
        spans = [(base + step * (k + SILL), step * BAND, 0.0, 1.0) for k in range(floors)]
    else:  # full-height strips between piers: 2 * strips + 1 equal cells across each face
        strips = min(3, 1 + spare // BAND_TRIS)
        cell = 1 / (2 * strips + 1)
        z = base + STOREY * SILL
        spans = [
            (z, base + height - z, cell * (2 * k + 1), cell * (2 * k + 2)) for k in range(strips)
        ]
    for z, h, a, b in spans:
        parts += panes(faces(box, t, z, h, a, b), glass)
    return parts


#: Facets of a roof's water tank.
KIT_FACETS = 8


def roof_kit(box: Box, roof: float, spare: int, seed: int) -> list[object]:
    """A roof kit on the top `roof` mm of `box`: a plant room and a mast reaching the top,
    and a water tank when `spare` pays for it; `seed` picks the corner each stands toward."""
    z = box.z + box.h - roof
    sx, sy = (1 if seed & 1 else -1), (1 if seed & 2 else -1)
    plant = Box(
        box.w * 0.4,
        box.l * 0.35,
        roof * 0.55,
        box.x - sx * box.w * 0.15,
        box.y - sy * box.l * 0.15,
        z,
    )
    side = min(box.w, box.l) * 0.04
    mast = Box(side, side, roof, box.x + sx * box.w * 0.25, box.y + sy * box.l * 0.25, z)
    parts = [
        block(plant, colour="concrete", kind="concrete", name="plant"),
        block(mast, colour="grey", name="mast"),
    ]
    if spare >= 4 * KIT_FACETS:
        d = min(box.w, box.l) * 0.22
        tank = Box(d, d, roof * 0.8, box.x + sx * box.w * 0.22, box.y - sy * box.l * 0.22, z)
        parts.append(cylinder_in(tank, n=KIT_FACETS, colour="roof_wood", kind="pine", name="tank"))
    return parts


def banded(box: Box, colour: str, spare: int, outline: object, glass: str = GLASS) -> list[object]:
    """A shaped tower filling `box`: its top-view `outline` (as `plan` takes it) stood up as a
    core drawn in by the window depth, a rim at the top, and as many window bands, each the
    whole outline, as `spare` triangles pay for, spread over its storeys."""
    points = [(float(u), float(v)) for u, v in outline]  # type: ignore[attr-defined]
    rim = min(box.h * 0.5, STOREY * RIM)
    storeys = int((box.h - rim) // STOREY)
    bands = min(storeys, spare // (4 * len(points)))
    if bands <= 0:
        return [slab(box, points, 1.0, box.z, box.h, colour, "concrete")]
    shrink = 1 - 2 * DEPTH
    parts = [
        slab(box, points, shrink, box.z, box.h - rim, colour, "concrete"),
        slab(box, points, 1.0, box.z + box.h - rim, rim, colour, "concrete"),
    ]
    step = (box.h - rim) / bands
    parts += [
        slab(box, points, 1.0, box.z + step * (k + SILL), step * BAND, glass, "glass")
        for k in range(bands)
    ]
    return parts


def slab(
    box: Box,
    points: list[tuple[float, float]],
    scale: float,
    z: float,
    h: float,
    colour: str,
    kind: str,
) -> object:
    """The top-view `points` (fractions of `box`), drawn in about the box's middle by `scale`,
    stood up `h` mm from `z`."""
    xy = [((u - 0.5) * box.w * scale, (v - 0.5) * box.l * scale) for u, v in points]
    ob = s3d.extrude("shaft", s3d.poly(xy), h=h)
    return paint(s3d.at(ob, x=box.x, y=box.y, z=z), colour, kind)


def panes(boxes: list[Box], glass: str) -> list[object]:
    """A glass slab filling each of `boxes`."""
    return [block(b, colour=glass, kind="glass", name="window") for b in boxes]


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
