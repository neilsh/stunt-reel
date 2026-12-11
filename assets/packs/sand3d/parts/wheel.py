"""Wheels: a tyre filling a box, and the pairs a vehicle stands on."""

from parts.box import Box
from parts.solid import cylinder_in


def wheel(box: Box, *, n: int, colour: str = "tyre") -> object:
    """A tyre turning about x, filling `box` (its width `box.w`, its round section `l` by `h`)."""
    return cylinder_in(box, axis="x", n=n, colour=colour, kind="rubber", name="wheel")


def wheel_pairs(
    box: Box,
    *,
    at: tuple[float, ...],
    n: int,
    width: float = 0.16,
    colour: str = "tyre",
) -> list[object]:
    """A wheel each side of `box` at each of `at` (fractions -Y to +Y of the wheel centres).

    `box` is the band the wheels fill: the vehicle's full width and length, and the wheel
    diameter high; each wheel is `width` of the band's width wide, flush with its side.
    """
    d = box.h
    tread = box.w * width
    wheels = []
    for frac in at:
        y = box.y - box.l / 2 + frac * box.l
        for side in (-1, 1):
            x = box.x + side * (box.w - tread) / 2
            wheels.append(wheel(Box(tread, d, d, x, y, box.z), n=n, colour=colour))
    return wheels
