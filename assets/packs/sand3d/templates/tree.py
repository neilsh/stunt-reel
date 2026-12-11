"""Trees, pines, palms and clumps of bushes: balls of leaves, trunks, tiers and fronds.

The sand3d pack's tree family (rows/tree.toml; docs/howto/write-a-sand3d-family-template.md).
The game draws its trees from spheres (a crown is a heap of them, a clump of bushes three or
four), square pyramids (a pine's tiers), tapering four-sided trunks, thin triangles (branches,
fronds); so a row lists its pieces, each in fractions of the prop's box, and the template draws
each as a convex hull. Balls take as much detail as the budget left by the other pieces pays
for: a square ring between two poles, an icosahedron or a finer one. The model is exactly W x L x H mm, its
floor its lowest piece.
"""

import sand3d as s3d
from parts.box import Box
from parts.tree import BALL_TRIS, LEAF, ball, leaf, solid

#: The kinds of piece a row may list.
KINDS = ("ball", "crown", "solid", "leaf")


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
            ["crown", colour, [[x, y, z], ...]]: a whole crown as one smooth convex solid through
                its corners, for a tree whose budget cannot pay for its balls;
            ["solid", colour, [[x, y, z], ...]]: the convex solid through four or more corners
                in fractions of the box (a trunk, a pine's tier, a branch, a pot);
            ["leaf", colour, [[x, y, z], ...]]: a thin flat leaf through three or four corners
                (a frond, a palm's leaf).
            Colours are swatch names or #rrggbb; together the pieces reach 0 and 1 on each axis.
    """
    del seed  # every tree is drawn from its row alone
    assert pieces, "a tree needs a piece"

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
