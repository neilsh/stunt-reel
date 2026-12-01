"""Where a capture and a render disagree, outside what the game draws over the scene.

The readout mask is the scorer's overlay mask plus the HUD timer, which the scorer leaves in.
"""

from __future__ import annotations

from typing import TYPE_CHECKING

import numpy as np

from stunt_reel.bench.ssim import overlay_mask

if TYPE_CHECKING:
    from numpy.typing import NDArray

__all__ = [
    "MISMATCH_CLASSES",
    "NEAR_MISS",
    "NEAR_REACH",
    "REAL",
    "SHADE_ONLY",
    "TIMECODE_BOX",
    "classify_mismatch",
    "colour_mismatch",
    "index_mismatch",
    "mismatch_fraction",
    "object_shift",
    "readout_mask",
    "shift_gain",
]

#: The player's HUD timer, ``MM:SS.cc`` in 3x5 glyphs, as (row0, row1, col0, col1), exclusive
#: ends: rows 179 to 183, cells at columns 1 to 27
#: (research/playone-exe/capture-dosbox-automation.md section 5). Films with no HUD lose these
#: 135 pixels too.
TIMECODE_BOX = (179, 184, 1, 28)


def readout_mask(
    capture_idx: NDArray[np.uint8], *, credits_drawn: bool = False
) -> NDArray[np.bool_]:
    """Pixels a readout ignores: :func:`overlay_mask` and the HUD timer.

    The bar and timer sit where they do on the 320x200 screen; a smaller raster keeps what fits.
    """
    mask = overlay_mask(capture_idx, credits_drawn=credits_drawn)
    row0, row1, col0, col1 = TIMECODE_BOX
    mask[row0:row1, col0:col1] = True
    return mask


def index_mismatch(
    capture_idx: NDArray[np.uint8], render_idx: NDArray[np.uint8]
) -> NDArray[np.bool_]:
    """Pixels whose palette index differs."""
    return np.asarray(capture_idx != render_idx)


def colour_mismatch(
    capture_rgb: NDArray[np.uint8], render_rgb: NDArray[np.uint8]
) -> NDArray[np.bool_]:
    """Pixels whose colour differs in any channel, for a render with no index plane."""
    return np.asarray((capture_rgb != render_rgb).any(axis=-1))


_LUMA = np.array([0.299, 0.587, 0.114])
#: Mismatch classes :func:`classify_mismatch` gives a mismatched pixel; 0 is a match.
REAL, NEAR_MISS, SHADE_ONLY = 1, 2, 3
#: Each class's name, as keys, run files and readouts spell it.
MISMATCH_CLASSES = {REAL: "real", NEAR_MISS: "near_miss", SHADE_ONLY: "shade_only"}
#: How far, in pixels either way, a near miss's colours may sit from it.
NEAR_REACH = 2
#: Two colours this close in hue, in degrees, are shades of one ramp. A convention, wide
#: enough for the hue drift of a ramp's dark end; calibration tests it (#1458).
SHADE_HUE = 15.0
#: Two colours further apart than this in luma (0 to 255) are not shades of each other.
SHADE_LUMA = 48.0
#: Below this saturation (chroma over the brightest channel) a colour is a grey.
GREY_SATURATION = 0.12


def _hue_and_grey(rgb: NDArray[np.uint8]) -> tuple[NDArray[np.float64], NDArray[np.bool_]]:
    """Each pixel's hue in degrees, and whether it is a grey (whose hue means nothing)."""
    values = rgb.astype(np.float64)
    r, g, b = values[..., 0], values[..., 1], values[..., 2]
    high, low = values.max(axis=-1), values.min(axis=-1)
    chroma = high - low
    safe = np.where(chroma > 0, chroma, 1.0)
    hue = np.where(
        high == r, ((g - b) / safe) % 6, np.where(high == g, (b - r) / safe + 2, (r - g) / safe + 4)
    )
    grey = chroma <= GREY_SATURATION * high
    return hue * 60.0, grey


def _shade_only(capture_rgb: NDArray[np.uint8], render_rgb: NDArray[np.uint8]) -> NDArray[np.bool_]:
    """Pixels whose colours are within :data:`SHADE_LUMA` in luma and both greys, or share a hue
    to within :data:`SHADE_HUE`."""
    capture_hue, capture_grey = _hue_and_grey(capture_rgb)
    render_hue, render_grey = _hue_and_grey(render_rgb)
    gap = np.abs(capture_hue - render_hue)
    gap = np.minimum(gap, 360.0 - gap)
    hue = (capture_grey & render_grey) | (~capture_grey & ~render_grey & (gap <= SHADE_HUE))
    luma = np.abs((capture_rgb.astype(np.float64) - render_rgb.astype(np.float64)) @ _LUMA)
    return np.asarray(hue & (luma <= SHADE_LUMA), dtype=np.bool_)


def _seen_nearby(
    colour: NDArray[np.uint8], other: NDArray[np.uint8], reach: int
) -> NDArray[np.bool_]:
    """Pixels whose *colour* appears in *other* within *reach* pixels either way."""
    height, width = colour.shape[:2]
    padded = np.pad(other, ((reach, reach), (reach, reach), (0, 0)), mode="edge")
    seen = np.zeros((height, width), dtype=np.bool_)
    for dy in range(2 * reach + 1):
        for dx in range(2 * reach + 1):
            seen |= (padded[dy : dy + height, dx : dx + width] == colour).all(axis=-1)
    return seen


def classify_mismatch(
    capture_rgb: NDArray[np.uint8],
    render_rgb: NDArray[np.uint8],
    mismatch: NDArray[np.bool_],
    reach: int = NEAR_REACH,
) -> NDArray[np.uint8]:
    """Each pixel's class: 0 where *mismatch* is false, else :data:`NEAR_MISS`, :data:`SHADE_ONLY` or :data:`REAL`.

    A near miss's capture colour is in the render, and its render colour in the capture, within
    *reach* pixels: an edge drawn up to *reach* pixels off. Else a shade-only pixel's two colours
    are shades of one hue (``_shade_only``). Else it is real: a wrong colour or a missing feature.
    Pass both pictures in one palette: a near miss needs equal colours.
    """
    near = _seen_nearby(capture_rgb, render_rgb, reach) & _seen_nearby(
        render_rgb, capture_rgb, reach
    )
    classes = np.where(
        near, NEAR_MISS, np.where(_shade_only(capture_rgb, render_rgb), SHADE_ONLY, REAL)
    )
    return np.where(mismatch, classes, 0).astype(np.uint8)


def mismatch_fraction(mismatch: NDArray[np.bool_], mask: NDArray[np.bool_]) -> float:
    """The share of unmasked pixels that mismatch; 0.0 when every pixel is masked."""
    shown = int(np.count_nonzero(~mask))
    return int(np.count_nonzero(mismatch & ~mask)) / shown if shown else 0.0


def _match(
    capture_idx: NDArray[np.uint8],
    render_idx: NDArray[np.uint8],
    ys: NDArray[np.intp],
    xs: NDArray[np.intp],
    mask: NDArray[np.bool_],
    dy: int,
    dx: int,
) -> tuple[float, int]:
    height, width = render_idx.shape
    ty, tx = ys + dy, xs + dx
    inside = (ty >= 0) & (ty < height) & (tx >= 0) & (tx < width)
    ty, tx = ty[inside], tx[inside]
    kept = ~mask[ty, tx]
    ty, tx = ty[kept], tx[kept]
    if not len(ty):
        return 0.0, 0
    source = render_idx[ys[inside][kept], xs[inside][kept]]
    return float(np.mean(source == capture_idx[ty, tx])), len(ty)


def shift_gain(
    capture_idx: NDArray[np.uint8],
    render_idx: NDArray[np.uint8],
    pixels: NDArray[np.bool_],
    mask: NDArray[np.bool_],
    dx: int,
    dy: int,
) -> float:
    """``m(d) - m(0)`` for ``d = (dx, dy)`` over *pixels*, where ``m`` is the match share of :func:`object_shift`.

    May be negative; 0.0 when *pixels* is empty.
    """
    ys, xs = np.nonzero(pixels & ~mask)
    if not len(ys):
        return 0.0
    shifted, _ = _match(capture_idx, render_idx, ys, xs, mask, dy, dx)
    base, _ = _match(capture_idx, render_idx, ys, xs, mask, 0, 0)
    return shifted - base


def object_shift(
    capture_idx: NDArray[np.uint8],
    render_idx: NDArray[np.uint8],
    pixels: NDArray[np.bool_],
    mask: NDArray[np.bool_],
    reach: int,
) -> tuple[int, int, float]:
    """The shift ``(dx, dy)`` that best lines the capture up with the object's render pixels, and its gain.

    The match share ``m(d)`` is the share of the object's unmasked *pixels* ``p`` whose render
    index equals the capture's at ``p + d``, counting only ``p + d`` in frame and outside *mask*.
    The best ``d`` has ``2 <= max(|dx|, |dy|) <= reach``, and at least half the object's unmasked
    pixels land in frame and unmasked; the gain is :func:`shift_gain`, never below 0.
    Returns ``(0, 0, 0.0)`` when no shift beats no shift or *pixels* is empty.
    """
    ys, xs = np.nonzero(pixels & ~mask)
    best = (0, 0, 0.0)
    if not len(ys):
        return best
    base, _ = _match(capture_idx, render_idx, ys, xs, mask, 0, 0)
    for dy in range(-reach, reach + 1):
        for dx in range(-reach, reach + 1):
            if max(abs(dx), abs(dy)) < 2:
                continue
            share, landed = _match(capture_idx, render_idx, ys, xs, mask, dy, dx)
            if 2 * landed >= len(ys) and share - base > best[2]:
                best = (dx, dy, share - base)
    return best
