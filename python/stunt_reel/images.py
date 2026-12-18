"""Loading a drawn panel as an in-memory RGB image."""

from __future__ import annotations

lazy from pathlib import Path

from PIL import Image

__all__ = ["load_rgb"]


def load_rgb(png: Path) -> Image.Image:
    """``png`` read into memory as RGB, its file closed."""
    with Image.open(png) as image:
        return image.convert("RGB")
