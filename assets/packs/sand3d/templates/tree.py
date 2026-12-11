"""Trees, pines, palms and clumps of bushes: balls of leaves, trunks, tiers and fronds.

The sand3d pack's tree family (rows/tree.toml; docs/howto/write-a-sand3d-family-template.md).
The game draws its trees from spheres (a crown is a heap of them, a clump of bushes three or
four), square pyramids (a pine's tiers), tapering four-sided trunks, thin triangles (branches,
fronds); so a row lists its pieces, each in fractions of the prop's box, and the template draws
each as a convex hull. Balls take as much detail as the budget left by the other pieces pays
for: a square ring between two poles, an icosahedron or a finer one. The seed (the id) shades
every piece a little and nudges each ball's place and size, a crown's lumps and every other
pine tier's turn, so no tree is a copy of the game's. The model is exactly W x L x H mm, its
floor its lowest piece.
"""

import math

import sand3d as s3d
from parts.box import Box
from parts.style import colour_of, mix
from parts.tree import BALL_TRIS, LEAF, ball, leaf, solid

#: The kinds of piece a row may list.
KINDS = ("ball", "crown", "solid", "leaf")
#: How far the seed moves a ball, of its own size; how much it grows or shrinks it; how much
#: it shades a piece; how far it moves a crown's corner, of its distance from the centre.
SHIFT, GROW, SHADE, LUMP = 0.15, 0.15, 0.1, 0.06


def tree(
    L: float,
    W: float,
    H: float,
    *,
    budget: int,
    seed: int = 0,
    pieces: tuple[tuple[object, ...], ...] = (),
) -> object:
    """A tree filling W x L x H mm: its pieces, each read from the shape's sheet.

    Params:
        pieces: each one of
            ["ball", x0, x1, y0, y1, z0, z1, colour]: a ball of leaves (a crown's lobe, a
                bush) filling those fractions of the box (x -X to +X, y -Y to +Y, z floor to
                top);
            ["crown", colour, [[x, y, z], ...]]: a whole crown as one smooth round solid filling
                the box its corners fill, through as many corners, for a tree whose budget
                cannot pay for its balls;
            ["solid", colour, [[x, y, z], ...]]: the convex solid through four or more corners
                in fractions of the box (a trunk, a pine's tier, a branch, a pot);
            ["leaf", colour, [[x, y, z], ...]]: a thin flat leaf through three or four corners
                (a frond, a palm's leaf).
            Colours are swatch names or #rrggbb; together the pieces reach 0 and 1 on each axis.
    """
    assert pieces, "a tree needs a piece"
    pieces = fill(vary(pieces, seed))

    def at(u: float, v: float, w: float) -> tuple[float, float, float]:
        assert all(0 <= c <= 1 for c in (u, v, w)), (u, v, w)
        return ((u - 0.5) * W, (v - 0.5) * L, w * H)

    detail = ball_detail(pieces, budget)
    thick = LEAF * min(W, L, H)
    middle = (0.0, 0.0, H / 2)
    parts = []
    for k, (kind, *rest) in enumerate(pieces):
        assert kind in KINDS, kind
        if kind == "ball":
            x0, x1, y0, y1, z0, z1, colour = rest
            for lo, hi in ((x0, x1), (y0, y1), (z0, z1)):
                assert 0 <= lo < hi <= 1, (kind, lo, hi)
            where = Box(
                W * (x1 - x0), L * (y1 - y0), H * (z1 - z0),
                W * ((x0 + x1) / 2 - 0.5), L * ((y0 + y1) / 2 - 0.5), H * z0,
            )  # fmt: skip
            parts.append(ball(where, tris=detail[k], colour=colour))
        else:
            colour, corners = rest
            points = [at(*c) for c in corners]
            if kind in ("crown", "solid"):
                parts.append(solid(points, colour=colour, smooth=kind == "crown"))
            else:
                assert len(points) in (3, 4), (kind, corners)
                parts.append(leaf(points, inward=middle, thick=thick, colour=colour))
    return s3d.assembly("tree", *parts)


def vary(pieces: tuple[tuple[object, ...], ...], seed: int) -> list[tuple[object, ...]]:
    """`pieces` nudged by `seed`: each ball moved and grown or shrunk by up to `SHIFT` and
    `GROW` of its size; a crown redrawn as a round hull through as many corners, spread evenly
    over the box its corners fill, each moved up to `LUMP` of its distance from the centre;
    every other pine tier (a five-corner solid off the ground, counted from the bottom) turned
    an eighth (see `turned`); and each piece shaded by up to `SHADE`, balls and crowns darker
    only (a lighter olive lands on a bright grass green), the rest lighter only (a darker trunk
    lands on a blue-grey)."""

    def jig(k: int, salt: int) -> float:
        return (mix(seed, k * 8 + salt) % 2001) / 1000 - 1  # -1 to 1

    tiers = sorted(
        (k for k, p in enumerate(pieces) if p[0] == "solid" and len(p[2]) == 5 and lowest(p) > 0),
        key=lambda k: lowest(pieces[k]),
    )
    reach = (0.0, 0.0)
    if tiers:
        bottom = [[float(c) for c in p] for p in pieces[tiers[0]][2]]  # type: ignore[attr-defined]
        reach = tuple(  # type: ignore[assignment]
            (max(p[a] for p in bottom) - min(p[a] for p in bottom)) / 2 for a in (0, 1)
        )
    out: list[tuple[object, ...]] = []
    for k, piece in enumerate(pieces):
        kind = piece[0]
        if kind == "ball":
            spans = [(float(piece[1 + 2 * a]), float(piece[2 + 2 * a])) for a in range(3)]
            grow = 1 + GROW * jig(k, 6)
            box = []
            for a, (lo, hi) in enumerate(spans):
                mid = (lo + hi) / 2 + SHIFT * (hi - lo) * jig(k, a)
                half = (hi - lo) / 2 * grow
                box += [mid - half, mid + half]
            out.append(("ball", *box, shade(str(piece[7]), 1 - SHADE * abs(jig(k, 7)))))
        elif kind == "crown":
            corners = [[float(c) for c in p] for p in piece[2]]  # type: ignore[attr-defined]
            lo = [min(p[a] for p in corners) for a in range(3)]
            hi = [max(p[a] for p in corners) for a in range(3)]
            moved = [
                [
                    (lo[a] + hi[a]) / 2
                    + (hi[a] - lo[a]) / 2 * d[a] * (1 + LUMP * jig(k * 64 + i, a))
                    for a in range(3)
                ]
                for i, d in enumerate(sphere(len(corners)))
            ]
            out.append(("crown", shade(str(piece[1]), 1 - SHADE * abs(jig(k, 7))), moved))
        elif k in tiers[1::2]:
            out.append(
                ("solid", shade(str(piece[1]), 1 + SHADE * abs(jig(k, 7))), turned(piece, reach))
            )
        else:
            out.append((kind, shade(str(piece[1]), 1 + SHADE * abs(jig(k, 7))), piece[2]))
    return out


def sphere(n: int) -> list[tuple[float, float, float]]:
    """`n` points spread evenly over the unit sphere (a Fibonacci spiral, pole to pole)."""
    golden = math.pi * (3 - math.sqrt(5))
    out = []
    for i in range(n):
        z = 1 - 2 * (i + 0.5) / n
        r = math.sqrt(1 - z * z)
        out.append((r * math.cos(golden * i), r * math.sin(golden * i), z))
    return out


def turned(piece: tuple[object, ...], reach: tuple[float, float]) -> list[list[float]]:
    """A pine tier's corners turned an eighth about its apex: its square base stands as a
    diamond, each corner as far out as the square's were, but no further than `reach` (the
    bottom tier's half-widths across and along)."""
    corners = [[float(c) for c in p] for p in piece[2]]  # type: ignore[attr-defined]
    top = max(p[2] for p in corners)
    base = [p for p in corners if p[2] < top]
    cx = sum(p[0] for p in base) / len(base)
    cy = sum(p[1] for p in base) / len(base)
    hx = min(max(abs(p[0] - cx) for p in base) * 2**0.5, reach[0])
    hy = min(max(abs(p[1] - cy) for p in base) * 2**0.5, reach[1])
    z = base[0][2]
    diamond = [[cx + hx, cy, z], [cx, cy + hy, z], [cx - hx, cy, z], [cx, cy - hy, z]]
    return [*diamond, *[p for p in corners if p[2] == top]]


def fill(pieces: list[tuple[object, ...]]) -> list[tuple[object, ...]]:
    """`pieces` stretched on each axis so that together they reach 0 and 1 again."""
    points = [p for piece in pieces for p in corners_of(piece)]
    lo = [min(p[a] for p in points) for a in range(3)]
    size = [max(p[a] for p in points) - lo[a] for a in range(3)]

    def f(v: float, a: int) -> float:
        return min(1.0, max(0.0, (v - lo[a]) / size[a]))

    out: list[tuple[object, ...]] = []
    for piece in pieces:
        if piece[0] == "ball":
            spans = [f(float(piece[1 + i]), i // 2) for i in range(6)]  # type: ignore[arg-type]
            out.append(("ball", *spans, piece[7]))
        else:
            moved = [[f(float(c), a) for a, c in enumerate(p)] for p in corners_of(piece)]
            out.append((piece[0], piece[1], moved))
    return out


def corners_of(piece: tuple[object, ...]) -> list[list[float]]:
    """A piece's corners in fractions: a ball's two opposite box corners, else its own."""
    if piece[0] == "ball":
        x0, x1, y0, y1, z0, z1 = (float(v) for v in piece[1:7])  # type: ignore[arg-type]
        return [[x0, y0, z0], [x1, y1, z1]]
    return [[float(c) for c in p] for p in piece[2]]  # type: ignore[attr-defined]


def lowest(piece: tuple[object, ...]) -> float:
    """A solid's lowest corner, in fractions of the box's height."""
    return min(float(p[2]) for p in piece[2])  # type: ignore[attr-defined]


def shade(colour: str, factor: float) -> str:
    """`colour` (a swatch name or #rrggbb) with each channel times `factor`, as #rrggbb."""
    hexed = colour_of(colour).lstrip("#")
    rgb = [min(255, round(int(hexed[i : i + 2], 16) * factor)) for i in (0, 2, 4)]
    return "#" + "".join(f"{c:02x}" for c in rgb)


def ball_detail(pieces: tuple[tuple[object, ...], ...], budget: int) -> dict[int, int]:
    """Each ball piece's triangles, by its index: every ball the least detail, then the biggest
    balls one step finer at a time, while the budget the other pieces leave pays."""
    balls = sorted(
        (k for k, p in enumerate(pieces) if p[0] == "ball"),
        key=lambda k: -volume(pieces[k]),
    )
    spare = budget - sum(cost(p) for p in pieces if p[0] != "ball")
    detail = dict.fromkeys(balls, BALL_TRIS[0])
    spare -= BALL_TRIS[0] * len(balls)
    for finer in BALL_TRIS[1:]:
        for k in balls:
            step = finer - detail[k]
            if step <= spare:
                detail[k] = finer
                spare -= step
    return detail


def volume(piece: tuple[object, ...]) -> float:
    """A ball piece's share of the box."""
    x0, x1, y0, y1, z0, z1 = (float(v) for v in piece[1:7])  # type: ignore[arg-type]
    return (x1 - x0) * (y1 - y0) * (z1 - z0)


def cost(piece: tuple[object, ...]) -> int:
    """About how many triangles a solid or leaf piece holds: a hull of n corners has 2n - 4."""
    corners = len(piece[2]) + (piece[0] == "leaf")
    return 2 * corners - 4
