"""The pictures of one film tick: from a capture, a render store or a still."""

from __future__ import annotations

lazy from pathlib import Path

import numpy as np
from numpy.typing import NDArray
from PIL import Image

from stunt_reel import parity_pipeline
from stunt_reel.parity_artifacts import RenderStore, read_capture
from stunt_reel.parity_artifacts.capture import read_capture_palette

#: The rows of the page the scene fills, as ``parity_pipeline.RENDER_FLAGS`` sets them.
VIEWPORT_ROWS = int(parity_pipeline.RENDER_FLAGS[-1])

type Picture = NDArray[np.uint8]


def tick_png(directory: Path, tick: int) -> Path:
    """The still a viewer-only ``--at-ticks`` render writes for film tick ``tick``."""
    return directory / f"tick_{tick:05d}.png"


def store_picture(store: RenderStore, tick: int) -> Picture:
    """Film tick ``tick`` of ``store`` in its own palette, full raster."""
    frame = store.frame(tick)
    palette = np.frombuffer(frame.palette, dtype=np.uint8).reshape(256, 3)
    indices = np.frombuffer(frame.indices, dtype=np.uint8).reshape(-1, store.record.geometry.width)
    return palette[indices]


def capture_picture(reference: Path, ordinal: int, width: int) -> Picture:
    """Capture ordinal ``ordinal`` in its palette, full raster ``width`` pixels wide."""
    frame = next(f for f in read_capture(reference).frames if f.ordinal == ordinal)
    palette = np.array(read_capture_palette(reference / frame.palette_file), dtype=np.uint8)
    indices = np.frombuffer((reference / frame.frame_file).read_bytes(), dtype=np.uint8)
    return palette[indices.reshape(-1, width)]


def png_picture(path: Path) -> Picture:
    """A PNG's RGB pixels."""
    with Image.open(path) as image:
        return np.asarray(image.convert("RGB"), dtype=np.uint8)
