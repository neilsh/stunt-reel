"""Offline tests for ``stunt_reel.images``."""

from __future__ import annotations

from stunt_reel.images import label_band


def test_label_band_puts_each_label_over_its_own_column() -> None:
    band = label_band((100, 120), ("original game", "ours"), 2)

    first = label_band((100,), ("original game",), 2)
    second = label_band((120,), ("ours",), 2)
    assert band.crop((0, 0, 100, band.height)).tobytes() == first.tobytes()
    assert band.crop((102, 0, 222, band.height)).tobytes() == second.tobytes()
    assert first.getbbox() is not None
