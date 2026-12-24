"""Loading a drawn panel as an in-memory RGB image, and naming the sides of a comparison.

A comparison a person reads puts the original game on the left and ours on the right, each
labelled.
"""

from __future__ import annotations

lazy from collections.abc import Sequence
lazy from pathlib import Path

from PIL import Image, ImageDraw

__all__ = ["ORIGINAL_LABEL", "OURS_LABEL", "label_band", "load_rgb"]

#: The label over a comparison's left side.
ORIGINAL_LABEL = "original game"
#: The label over a comparison's right side.
OURS_LABEL = "ours"
#: The height of a :func:`label_band`, in pixels.
BAND_HEIGHT = 14


def load_rgb(png: Path) -> Image.Image:
    """``png`` read into memory as RGB, its file closed."""
    with Image.open(png) as image:
        return image.convert("RGB")


def label_band(widths: Sequence[int], labels: Sequence[str], gap: int) -> Image.Image:
    """A black strip :data:`BAND_HEIGHT` tall naming columns ``widths`` wide and ``gap`` apart.

    A label wider than its column is cut off at the column's edge.
    """
    band = Image.new("RGB", (sum(widths) + gap * (len(widths) - 1), BAND_HEIGHT))
    left = 0
    for width, label in zip(widths, labels, strict=True):
        cell = Image.new("RGB", (width, BAND_HEIGHT))
        draw = ImageDraw.Draw(cell)
        draw.fontmode = "1"
        draw.text((2, 1), label, fill=(255, 255, 255))
        band.paste(cell, (left, 0))
        left += width + gap
    return band
