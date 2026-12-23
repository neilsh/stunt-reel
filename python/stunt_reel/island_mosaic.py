"""Pure logic for top-down island mosaics: film bytes, tiles, tail parsing and stitching."""

from __future__ import annotations

import math
import struct
from dataclasses import dataclass

from PIL import Image

__all__ = [
    "ASPECT",
    "DEFAULT_HEIGHT_PX",
    "DEFAULT_STEP_X",
    "DEFAULT_STEP_Z",
    "DEFAULT_VARIANTS",
    "DEFAULT_WIDTH",
    "FOV_DEG",
    "VARIANTS",
    "Geometry",
    "StepTooLargeError",
    "Tail",
    "bam",
    "centre_crop",
    "crop_frame",
    "film_bytes",
    "geometry",
    "grid_shape",
    "interp",
    "parse_tail",
    "stitch",
    "tiles",
    "validate",
]

#: Vertical field of view the top-down camera has, in degrees.
FOV_DEG = 42.673717
#: The renderer's horizontal ground span as a multiple of its vertical span.
ASPECT = 1.6
DEFAULT_STEP_X = 60.0
DEFAULT_STEP_Z = 40.0
DEFAULT_WIDTH = 1536
DEFAULT_HEIGHT_PX = 960
VARIANTS: tuple[str, ...] = ("game", "ours")
DEFAULT_VARIANTS: tuple[str, ...] = VARIANTS


class StepTooLargeError(ValueError):
    """A tile's crop does not fit inside the rendered frame at the chosen height."""


@dataclass(frozen=True)
class Tail:
    """The numeric tail and the variants parsed from the arguments after HEIGHT."""

    step_x: float
    step_z: float
    width: int
    height_px: int
    variants: tuple[str, ...]


@dataclass(frozen=True)
class Geometry:
    """The camera and crop geometry of one tile frame."""

    width: int
    height_px: int
    span_z: float
    px_per_m_vertical: float
    px_per_m_horizontal: float
    crop_w: int
    crop_h: int
    cell_w: int


def _number(token: str) -> float | None:
    """The finite float *token* names, or ``None`` when it is not a finite number."""
    try:
        value = float(token)
    except ValueError:
        return None
    return value if math.isfinite(value) else None


def _positive(value: float, name: str) -> float:
    """Return *value* when finite and positive, else raise ``ValueError`` naming *name*."""
    if not math.isfinite(value) or value <= 0:
        raise ValueError(f"{name} must be positive, got {value:g}")
    return value


def parse_tail(tokens: list[str] | tuple[str, ...]) -> Tail:
    """Parse the leading 0, 2 or 4 numeric tokens and the remaining variant tokens.

    Raises ``ValueError`` on any other numeric count, a non-positive step or size, or a
    variant that is not ``game`` or ``ours``.
    """
    numbers: list[str] = []
    rest: list[str] = []
    for token in tokens:
        if not rest and _number(token) is not None:
            numbers.append(token)
        else:
            rest.append(token)
    if len(numbers) not in (0, 2, 4):
        raise ValueError(f"expected 0, 2 or 4 leading numbers after HEIGHT, got {len(numbers)}")
    if len(numbers) >= 2:
        first, second = _number(numbers[0]), _number(numbers[1])
        if first is None or second is None:
            raise ValueError("STEP_X and STEP_Z must be numbers")
        step_x, step_z = first, second
    else:
        step_x, step_z = DEFAULT_STEP_X, DEFAULT_STEP_Z
    if len(numbers) == 4:
        try:
            width = int(numbers[2])
            height_px = int(numbers[3])
        except ValueError as err:
            raise ValueError("WIDTH and HEIGHT_PX must be integers") from err
    else:
        width, height_px = DEFAULT_WIDTH, DEFAULT_HEIGHT_PX
    _positive(step_x, "STEP_X")
    _positive(step_z, "STEP_Z")
    _positive(width, "WIDTH")
    _positive(height_px, "HEIGHT_PX")
    for token in rest:
        if token not in VARIANTS:
            raise ValueError(f"unknown variant {token!r}; expected game or ours")
    variants = tuple(rest) if rest else DEFAULT_VARIANTS
    return Tail(step_x, step_z, width, height_px, variants)


def validate(
    x0: float,
    x1: float,
    z0: float,
    z1: float,
    height: float,
    tail: Tail,
) -> None:
    """Raise ``ValueError`` unless the box is ordered and HEIGHT, STEP and size are positive."""
    if not x1 > x0:
        raise ValueError(f"X1 must be greater than X0, got {x1:g} <= {x0:g}")
    if not z1 > z0:
        raise ValueError(f"Z1 must be greater than Z0, got {z1:g} <= {z0:g}")
    _positive(height, "HEIGHT")
    _positive(tail.step_x, "STEP_X")
    _positive(tail.step_z, "STEP_Z")
    _positive(tail.width, "WIDTH")
    _positive(tail.height_px, "HEIGHT_PX")


def grid_shape(
    x0: float,
    x1: float,
    z0: float,
    z1: float,
    step_x: float,
    step_z: float,
) -> tuple[int, int]:
    """The tile grid's ``(cols, rows)`` for the box and steps."""
    cols = max(1, math.ceil((x1 - x0) / step_x))
    rows = max(1, math.ceil((z1 - z0) / step_z))
    return cols, rows


def tiles(
    x0: float,
    x1: float,
    z0: float,
    z1: float,
    step_x: float,
    step_z: float,
) -> list[tuple[int, int, float, float]]:
    """Every tile ``(i, j, cx, cz)`` in row-major order, with j (z) outer."""
    cols, rows = grid_shape(x0, x1, z0, z1, step_x, step_z)
    return [
        (i, j, x0 + step_x * (i + 0.5), z0 + step_z * (j + 0.5))
        for j in range(rows)
        for i in range(cols)
    ]


def geometry(
    height: float,
    step_x: float,
    step_z: float,
    width: int,
    height_px: int,
) -> Geometry:
    """The crop and square-pixel cell geometry for a tile at *height*.

    Raises :class:`StepTooLargeError` when the tile crop is larger than the frame.
    """
    span_z = 2.0 * height * math.tan(math.radians(FOV_DEG) / 2.0)
    vertical = height_px / span_z
    horizontal = width / (span_z * ASPECT)
    crop_w = round(step_x * horizontal)
    crop_h = round(step_z * vertical)
    if crop_w > width or crop_h > height_px:
        raise StepTooLargeError(
            "step is too large for that height: "
            f"crop {crop_w}x{crop_h} exceeds frame {width}x{height_px}"
        )
    cell_w = round(step_x * vertical)
    return Geometry(
        width=width,
        height_px=height_px,
        span_z=span_z,
        px_per_m_vertical=vertical,
        px_per_m_horizontal=horizontal,
        crop_w=crop_w,
        crop_h=crop_h,
        cell_w=cell_w,
    )


def centre_crop(
    width: int,
    height_px: int,
    crop_w: int,
    crop_h: int,
) -> tuple[int, int, int, int]:
    """The centre crop box ``(left, top, right, bottom)`` of a *width* by *height_px* frame."""
    left = (width - crop_w) // 2
    top = (height_px - crop_h) // 2
    return (left, top, left + crop_w, top + crop_h)


def crop_frame(frame: Image.Image, geom: Geometry) -> Image.Image:
    """Crop *frame*'s centre tile and resize it to square pixels when needed."""
    box = centre_crop(frame.width, frame.height, geom.crop_w, geom.crop_h)
    cropped = frame.crop(box)
    if geom.cell_w != geom.crop_w:
        return cropped.resize((geom.cell_w, geom.crop_h), Image.Resampling.LANCZOS)
    return cropped


def stitch(
    frames: list[Image.Image] | tuple[Image.Image, ...],
    cols: int,
    rows: int,
    cell_w: int,
    cell_h: int,
) -> Image.Image:
    """Paste *frames* (row-major, j outer) with +x right and +z up."""
    canvas = Image.new("RGB", (cols * cell_w, rows * cell_h))
    for index, frame in enumerate(frames):
        j, i = divmod(index, cols)
        canvas.paste(frame, (i * cell_w, (rows - 1 - j) * cell_h))
    return canvas


def bam(deg: float) -> int:
    """A BAM (binary angle measure) word for *deg* degrees."""
    return round(deg / 360 * 65536) & 0xFFFF


def interp(x: float, y: float, z: float) -> bytes:
    """A slice's slot-0 interpolation with pitch straight down (rx = 270 degrees)."""
    payload = bytearray([0x40])
    for metres in (x, y, z):
        payload += struct.pack("<i", int(metres * 65536))
    payload += struct.pack("<HHH", 0, bam(270), 0)
    return bytes(payload)


def film_bytes(
    tile_list: list[tuple[int, int, float, float]] | tuple[tuple[int, int, float, float], ...],
    height: float,
) -> bytes:
    """The ``.FLM`` film placing the camera over each tile, plus two trailing slices."""
    body = bytearray([0x9B, 1, 0x8E])
    body += struct.pack("<H", 32768)
    body += bytes([0x8F])
    body += struct.pack("<H", 32768)
    body += bytes([0x00, 0x01 | 0x08 | 0x10, 0x90])
    film = bytearray(b"FILM")
    previous = 0
    slices = [*tile_list, tile_list[-1], tile_list[-1]]
    for index, (_, _, x, z) in enumerate(slices):
        slice_data = (bytes(body) if index == 0 else b"") + interp(x, -height, z) + b"\xff"
        film += struct.pack("<H", previous) + bytes([0 if index == 0 else 1]) + slice_data
        previous = 3 + len(slice_data)
    film += struct.pack("<H", previous) + b"\xff"
    return bytes(film)
