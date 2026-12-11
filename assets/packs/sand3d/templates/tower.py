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

import math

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
            to +X and v -Y to +Y, stood up from z0 to z1: an L-shaped wing, a shaped podium;
            a shaped tower is tower_plan), side_x (a side view, u -Y to +Y and v up, pushed through x: a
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
            hidden = (buried(pieces, k) - z0) * H
            parts += windowed(
                fraction(box, *spans), colour, share, top, hidden, mix(seed, k), *extra
            )
        elif kind == "tower_plan":
            assert len(extra) in {1, 2}, (kind, extra)
            check("plan", spans, KINDS, extra[:1])
            parts += banded(fraction(box, *spans), colour, share, *extra)
        else:
            check(kind, spans, TOWER_KINDS, extra)
            parts.append(piece(kind, fraction(box, *spans), colour, n, *extra))
    return s3d.assembly("tower", *parts)


def buried(pieces: tuple[tuple[object, ...], ...], k: int) -> float:
    """How high, as a fraction of H, the pieces standing at piece `k`'s foot and spanning its
    whole footprint reach: a podium round a tower's base hides that much of it (a wing
    crossing only part of it hides nothing)."""
    _, x0, x1, y0, y1, z0, *_ = pieces[k]
    tops = [
        float(p[6])
        for j, p in enumerate(pieces)
        if j != k
        and float(p[5]) <= float(z0) < float(p[6])
        and float(p[1]) <= float(x0) and float(x1) <= float(p[2])
        and float(p[3]) <= float(y0) and float(y1) <= float(p[4])
    ]  # fmt: skip
    return max(tops, default=float(z0))


def shaft_cost(kind: str, n: int, extra: list[object]) -> int:
    """The triangles a piece holds before any window or roof kit: a tower's core and rim, a
    shaped tower's core and rim (8 a corner), else the piece's own `cost`."""
    if kind == "tower":
        return TOWER_TRIS
    if kind == "tower_plan":
        return 8 * len(extra[0])  # type: ignore[arg-type]
    return cost(kind, n, extra)


def windowed(
    box: Box, colour: str, spare: int, top: bool, hidden: float, seed: int, glass: str = GLASS
) -> list[object]:
    """A tower shaft filling `box`: a core inset behind its windows and a rim flush with the
    box's sides, then, as `spare` triangles allow, in this order: one window strip a face, a
    roof kit (only when `top`, the shaft reaching the box's top; `seed` places it), a glazed
    lobby, and more strips or window bands. Its bottom `hidden` mm, inside a podium, get no
    windows."""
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
        spare -= KIT_TRIS + (len(kit) > 2) * TANK_TRIS
    base = box.z + max(0.0, hidden)
    if hidden < STOREY * LOBBY / 2 and storeys >= 3 and spare >= BAND_TRIS:
        parts += panes(faces(box, t, base, STOREY * LOBBY, 0.0, 1.0), glass)
        spare -= BAND_TRIS
        base += STOREY
    height = box.z + shaft.h - rim - base
    floors = int(height // STOREY)
    bands = min(floors, 1 + spare // BAND_TRIS)
    if floors and 2 * bands >= floors:  # a band a storey, or every other storey or so
        step = height / bands
        spans = [(base + step * (k + SILL), STOREY * BAND, 0.0, 1.0) for k in range(bands)]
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


#: Facets of a roof's water tank, and the triangles it holds.
KIT_FACETS = 8
TANK_TRIS = 4 * KIT_FACETS - 4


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
    if spare >= TANK_TRIS:
        d = min(box.w, box.l) * 0.22
        tank = Box(d, d, roof * 0.8, box.x + sx * box.w * 0.22, box.y - sy * box.l * 0.22, z)
        parts.append(cylinder_in(tank, n=KIT_FACETS, colour="roof_wood", kind="pine", name="tank"))
    return parts


def banded(box: Box, colour: str, spare: int, outline: object, glass: str = GLASS) -> list[object]:
    """A shaped tower filling `box`: its top-view `outline` (as `plan` takes it) stood up as a
    core with each edge moved in by the window depth, a rim at the top, and as many window
    bands, each the whole outline, as `spare` triangles pay for, spread over its storeys."""
    points = [
        ((float(u) - 0.5) * box.w, (float(v) - 0.5) * box.l)
        for u, v in outline  # type: ignore[attr-defined]
    ]
    rim = min(box.h * 0.5, STOREY * RIM)
    storeys = int((box.h - rim) // STOREY)
    bands = min(storeys, spare // (4 * len(points)))
    if bands <= 0:
        return [slab(box, points, box.z, box.h, colour, "concrete")]
    core = inset(points, min(box.w, box.l) * DEPTH)
    parts = [
        slab(box, core, box.z, box.h - rim, colour, "concrete"),
        slab(box, points, box.z + box.h - rim, rim, colour, "concrete"),
    ]
    step = (box.h - rim) / bands
    parts += [
        slab(box, points, box.z + step * (k + SILL), STOREY * BAND, glass, "glass")
        for k in range(bands)
    ]
    return parts


def inset(points: list[tuple[float, float]], d: float) -> list[tuple[float, float]]:
    """The polygon `points` with each edge moved `d` mm inward, each corner where its two
    moved edges meet (a corner between parallel edges moves straight in)."""
    area = sum(
        x0 * y1 - x1 * y0
        for (x0, y0), (x1, y1) in zip(points, points[1:] + points[:1], strict=True)
    )
    turn = 1 if area > 0 else -1  # inward is to the left of a counter-clockwise edge
    lines = []
    for (x0, y0), (x1, y1) in zip(points, points[1:] + points[:1], strict=True):
        dx, dy = x1 - x0, y1 - y0
        size = math.hypot(dx, dy)
        nx, ny = -dy / size * turn * d, dx / size * turn * d
        lines.append(((x0 + nx, y0 + ny), (dx, dy)))
    out = []
    for (p, u), (q, v) in zip(lines[-1:] + lines[:-1], lines, strict=True):
        cross = u[0] * v[1] - u[1] * v[0]
        if abs(cross) < 1e-9 * math.hypot(*u) * math.hypot(*v):
            out.append((q[0], q[1]))
            continue
        t = ((q[0] - p[0]) * v[1] - (q[1] - p[1]) * v[0]) / cross
        out.append((p[0] + u[0] * t, p[1] + u[1] * t))
    return out


def slab(
    box: Box, points: list[tuple[float, float]], z: float, h: float, colour: str, kind: str
) -> object:
    """The top-view `points` (mm from `box`'s middle) stood up `h` mm from `z`."""
    ob = s3d.extrude("shaft", s3d.poly(points), h=h)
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
