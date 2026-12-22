"""Road vehicles on four or six wheels: cars, vans, pickups, limousines, jeeps, trucks, racers.

The sand3d pack's car family, kept without rows as the worked example
(docs/howto/write-a-sand3d-family-template.md).
Every part fills a box cut from the prop's box, so the model is exactly W x L x H mm. The
styles draw the front at +Y; the head turns the whole a half turn, so the model's front is -Y,
where the game's vehicles face (they face +z, and a bake turns sand3d's +Y to glTF -z). A style is a table of side-view outlines in box fractions, so a new style is a
new row of numbers, not new code.
"""

from dataclasses import dataclass
from typing import Literal

import sand3d as s3d
from parts.box import Box
from parts.solid import block, prism
from parts.style import facets_for, mix
from parts.wheel import wheel_pairs

Outline = tuple[tuple[float, float], ...]


@dataclass(frozen=True)
class Style:
    """One vehicle style, every figure a fraction of the box (y 0 rear to 1 front, z up)."""

    #: Wheel diameter, of H; wheel centres along y; tyre width, of W.
    wheel: float
    axles: tuple[float, ...]
    tread: float
    #: The lower body's side outline, and its width, of W.
    lower: Outline
    body_w: float
    #: The glass cabin: base z, top z, then its rear and front y at the base and at the top;
    #: its top tenth is a roof in the trim colour. None for no cabin.
    cabin: tuple[float, float, float, float, float, float] | None
    #: Blocks in the trim colour: (y0, y1, z0, z1, width of W), such as a cargo box or a wing.
    trim: tuple[tuple[float, float, float, float, float], ...] = ()
    #: Head and tail lamps' z band, or None.
    lamps: tuple[float, float] | None = (0.3, 0.4)


SALOON = ((0, 0.2), (1, 0.2), (1, 0.45), (0.96, 0.52), (0.04, 0.52), (0, 0.45))
BOXY = ((0, 0.16), (1, 0.16), (1, 0.52), (0, 0.52))
STYLES = {
    "sedan": Style(0.42, (0.2, 0.8), 0.16, SALOON, 0.94, (0.52, 1, 0.22, 0.74, 0.32, 0.62)),
    "sports": Style(
        0.5, (0.18, 0.8), 0.17,
        ((0, 0.2), (1, 0.16), (1, 0.4), (0.62, 0.56), (0, 0.58)),
        0.94, (0.56, 1, 0.2, 0.64, 0.3, 0.5),
    ),
    "limo": Style(0.42, (0.12, 0.88), 0.16, SALOON, 0.94, (0.52, 1, 0.12, 0.8, 0.18, 0.72)),
    "van": Style(0.32, (0.18, 0.82), 0.15, BOXY, 0.96, (0.52, 1, 0.01, 0.9, 0.01, 0.8)),
    "suv": Style(0.4, (0.18, 0.8), 0.16, BOXY, 0.96, (0.52, 1, 0.02, 0.76, 0.02, 0.68)),
    "pickup": Style(
        0.42, (0.2, 0.8), 0.16, ((0, 0.2), (1, 0.2), (1, 0.56), (0, 0.56)),
        0.94, (0.56, 1, 0.42, 0.74, 0.45, 0.66),
    ),
    "jeep": Style(
        0.48, (0.2, 0.8), 0.17, ((0, 0.2), (1, 0.2), (1, 0.6), (0, 0.6)),
        0.92, (0.6, 1, 0.56, 0.6, 0.54, 0.58),
    ),
    "truck": Style(
        0.34, (0.15, 0.8), 0.15,
        ((0, 0.16), (1, 0.16), (1, 0.55), (0.7, 0.55), (0.7, 0.32), (0, 0.32)),
        0.96, (0.55, 0.85, 0.72, 1, 0.74, 0.94), trim=((0, 0.68, 0.32, 1, 0.96),),
        lamps=(0.2, 0.3),
    ),
    "racer": Style(
        0.7, (0.14, 0.82), 0.2,
        ((0, 0.12), (1, 0.08), (1, 0.22), (0.62, 0.4), (0.3, 0.45), (0, 0.42)),
        0.46, (0.45, 0.68, 0.36, 0.5, 0.38, 0.46),
        trim=((0, 0.1, 0.78, 1, 0.8), (0.94, 1, 0.08, 0.16, 0.9)), lamps=None,
    ),
}  # fmt: skip
#: How far lamps stand proud of the lower body, of L.
LAMP = 0.012
#: Each roof item's height, of H: the vehicle below it is built that much lower.
ROOF_ITEMS = {"none": 0.0, "lightbar": 0.08, "sign": 0.1, "gun": 0.22, "boom": 0.0}
#: Camouflage patches a side.
PATCHES = 6


def car(
    L: float,
    W: float,
    H: float,
    *,
    budget: int,
    seed: int = 0,
    style: Literal[
        "sedan", "sports", "limo", "van", "suv", "pickup", "jeep", "truck", "racer"
    ] = "sedan",
    body: str = "#999999",
    trim: str = "",
    glass: str = "glass",
    axles: Literal[2, 3] = 2,
    stripe: str = "",
    camo: str = "",
    emblem: str = "",
    roof_item: Literal["none", "lightbar", "sign", "gun", "boom"] = "none",
) -> object:
    """A road vehicle filling W x L x H mm, its front -Y.

    Params, each read from the shape's sheet:
        style: the silhouette: sedan (saloon, taxi, police car), sports (low, long bonnet),
            limo (long cabin), van (tall box, windows all round), suv (tall cabin, flat back),
            pickup (cab and open bed), jeep (open top, windscreen only), truck (cab and a tall
            cargo box), racer (open wheels, narrow body, rear wing).
        body: the main paint, a swatch name (parts/style.py) or #rrggbb; no yellows.
        trim: the roof, cargo box or wing colour; empty for the body colour.
        glass: the window colour; the body colour for a windowless panel van, white for a
            van whose upper half is white.
        axles: 2, or 3 for a six-wheeled truck (a second rear axle).
        stripe: a band along each side of the lower body (police doors, a racing stripe, a
            taxi's checker band); empty for none.
        camo: a second colour patched over the body for camouflage; empty for none.
        emblem: a white square with a cross in this colour on each side of a truck's cargo
            box (an ambulance's red cross); empty for none.
        roof_item: none, lightbar (police, red and blue), sign (taxi), gun (a turret and its
            barrel), or boom (a tow truck's crane over the rear).
    """
    assert style in STYLES, style
    assert axles in {2, 3}, axles
    assert roof_item in ROOF_ITEMS, roof_item
    look = STYLES[style]
    box = Box(W, L, H)
    under, above = box.split("z", 1 - ROOF_ITEMS[roof_item], ROOF_ITEMS[roof_item])
    n = facets_for(budget)
    trim = trim or body
    parts = wheels(under, look, axles, n)
    parts += [lower_body(under, look, body)]
    if look.cabin:
        parts += cabin(under, look.cabin, glass, trim)
    parts += [trim_block(under, spec, trim) for spec in look.trim]
    if look.lamps and budget >= 300:
        parts += lamps(under, look)
    if stripe:
        parts += [side_band(under, look, stripe)]
    if camo:
        parts += patches(under, look, camo, seed)
    if emblem and look.trim:
        parts += emblems(under, look.trim[0], emblem)
    if roof_item != "none":
        parts += roof_items(under, above, look, roof_item, trim)
    return s3d.transform(s3d.assembly("car", *parts), rz=180)


def wheels(box: Box, look: Style, axles: int, n: int) -> list[object]:
    """The tyres, flush with the box's sides and floor; a third axle doubles the rear one."""
    at = look.axles
    if axles == 3:
        at = (at[0] - look.wheel * box.h / box.l * 1.05, *at)
    band = Box(box.w, box.l, box.h * look.wheel, box.x, box.y, box.z)
    return wheel_pairs(band, at=at, n=n, width=look.tread)


def lower_body(box: Box, look: Style, colour: str) -> object:
    """The body below the windows, narrowed to `look.body_w`; short of each end by the lamps'
    depth when the style has lamps."""
    inner = box.inset(dx=box.w * (1 - look.body_w) / 2)
    if look.lamps:
        span = 1 - 2 * LAMP
        outline = [(LAMP + u * span, v) for u, v in look.lower]
    else:
        outline = list(look.lower)
    return prism(inner, outline, along="x", colour=colour, name="body")


def cabin(
    box: Box, spec: tuple[float, float, float, float, float, float], glass: str, roof: str
) -> list[object]:
    """The glass cabin as a trapezoid side view, its top tenth a roof in `roof`."""
    base, top, rear0, front0, rear1, front1 = spec
    cut = top - (top - base) * 0.1
    t = (cut - base) / (top - base)
    rear_cut, front_cut = rear0 + (rear1 - rear0) * t, front0 + (front1 - front0) * t
    inner = box.inset(dx=box.w * 0.06)
    pane = [(rear0, base), (front0, base), (front_cut, cut), (rear_cut, cut)]
    lid = [(rear_cut, cut), (front_cut, cut), (front1, top), (rear1, top)]
    return [
        prism(inner, pane, along="x", colour=glass, kind="glass", name="cabin"),
        prism(inner, lid, along="x", colour=roof, name="roof"),
    ]


def trim_block(box: Box, spec: tuple[float, float, float, float, float], colour: str) -> object:
    """A block in the trim colour from its (y0, y1, z0, z1, width) fractions of `box`."""
    y0, y1, z0, z1, wide = spec
    piece = Box(
        box.w * wide,
        box.l * (y1 - y0),
        box.h * (z1 - z0),
        box.x,
        box.y - box.l / 2 + box.l * (y0 + y1) / 2,
        box.z + box.h * z0,
    )
    return block(piece, colour=colour, name="trim")


def lamps(box: Box, look: Style) -> list[object]:
    """Head lamps at the front and tail lamps at the rear, near each side."""
    assert look.lamps
    z0, z1 = look.lamps
    out = []
    for end, colour in ((1, "light"), (-1, "red")):
        for side in (-1, 1):
            lamp = Box(
                box.w * look.body_w * 0.22,
                box.l * LAMP,
                box.h * (z1 - z0),
                box.x + side * box.w * look.body_w * 0.32,
                box.y + end * box.l * (0.5 - LAMP / 2),
                box.z + box.h * z0,
            )
            out.append(block(lamp, colour=colour, kind="plastic", name="lamp"))
    return out


def side_band(box: Box, look: Style, colour: str) -> object:
    """A band along both sides of the lower body, a quarter of its height, at its middle."""
    lo = min(v for _, v in look.lower)
    hi = max(v for _, v in look.lower)
    mid, half = (lo + hi) / 2, (hi - lo) / 8
    band = Box(
        box.w * (look.body_w + 0.02),
        box.l * (1 - 2 * LAMP) * 0.98,
        box.h * half * 2,
        box.x,
        box.y,
        box.z + box.h * (mid - half),
    )
    return block(band, colour=colour, name="stripe")


def patches(box: Box, look: Style, colour: str, seed: int) -> list[object]:
    """Camouflage: blocks of `colour` across the lower body at places `seed` picks."""
    lo = min(v for _, v in look.lower)
    hi = max(v for _, v in look.lower)
    out = []
    for k in range(PATCHES):
        h = mix(seed, k)
        y0 = 0.05 + (h % 1000) / 1000 * 0.7
        z0 = lo + ((h >> 10) % 1000) / 1000 * (hi - lo) * 0.5
        size = 0.12 + ((h >> 20) % 100) / 1000
        patch = Box(
            box.w * (look.body_w + 0.01),
            box.l * size,
            box.h * (hi - z0),
            box.x,
            box.y - box.l / 2 + box.l * (y0 + size / 2),
            box.z + box.h * z0,
        )
        out.append(block(patch, colour=colour, name="camo"))
    return out


def emblems(box: Box, spec: tuple[float, float, float, float, float], colour: str) -> list[object]:
    """A white square on each side of the trim block `spec`, and on it a cross of `colour`,
    each standing a little prouder than the one below."""
    y0, y1, z0, z1, wide = spec
    cy = box.y - box.l / 2 + box.l * (y0 + y1) / 2
    cz = box.z + box.h * (z0 + z1) / 2
    side = min(box.l * (y1 - y0), box.h * (z1 - z0)) * 0.5
    bar = side * 0.27
    proud = box.w * (1 - wide) / 4
    square = Box(box.w * wide + 2 * proud, side, side, box.x, cy, cz - side / 2)
    across = Box(square.w + 2 * proud, side * 0.8, bar, box.x, cy, cz - bar / 2)
    upright = Box(square.w + 2 * proud, bar, side * 0.8, box.x, cy, cz - side * 0.4)
    return [
        block(square, colour="white", name="emblem"),
        block(across, colour=colour, name="cross"),
        block(upright, colour=colour, name="cross"),
    ]


def roof_items(box: Box, above: Box, look: Style, item: str, colour: str) -> list[object]:
    """`item` on the roof, in the band `above` the vehicle `box`; a boom stands in the rear."""
    centre = 0.5
    if look.cabin:
        centre = (look.cabin[4] + look.cabin[5]) / 2
    y = box.y - box.l / 2 + box.l * centre
    if item == "lightbar":
        return [
            block(
                Box(box.w * 0.3, box.l * 0.08, above.h, box.x + side * box.w * 0.15, y, above.z),
                colour=paint,
                kind="plastic",
                name="lightbar",
            )
            for side, paint in ((-1, "red"), (1, "#2c5aa0"))
        ]
    if item == "sign":
        return [
            block(
                Box(box.w * 0.5, box.l * 0.1, above.h, box.x, y, above.z),
                colour="white",
                kind="plastic",
                name="sign",
            )
        ]
    if item == "gun":
        ring, barrel = above.split("z", 0.6, 0.4)
        return [
            block(
                Box(box.w * 0.45, box.l * 0.22, ring.h, box.x, y, ring.z),
                colour=colour,
                name="turret",
            ),
            block(
                Box(box.w * 0.08, box.l * 0.3, barrel.h, box.x, y + box.l * 0.15, barrel.z),
                colour="black",
                name="barrel",
            ),
        ]
    # boom: a post at the rear and an arm leaning back from it
    top = max(v for _, v in look.lower)
    post = Box(
        box.w * 0.12,
        box.l * 0.05,
        box.h * (0.85 - top),
        box.x,
        box.y - box.l * 0.38,
        box.z + box.h * top,
    )
    arm = [(0.02, 0.8), (0.14, 0.8), (0.06, 0.92), (0.0, 0.92)]
    return [
        block(post, colour="black", name="post"),
        prism(box.inset(dx=box.w * 0.44), arm, along="x", colour="black", name="boom"),
    ]
