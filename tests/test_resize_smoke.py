"""The smoke-particles resize script: side cap, aspect, RGBA and the pinned output (#2490)."""

from __future__ import annotations

import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python" / "scripts"))

import resize_smoke as script  # noqa: E402


def _synthetic(path: Path, size: tuple[int, int]) -> None:
    """A gradient RGBA PNG of *size*, with a half-transparent band."""
    image = Image.new("RGBA", size)
    for x in range(size[0]):
        for y in range(size[1]):
            image.putpixel((x, y), (x % 256, y % 256, 128, 0 if x < 20 else 200))
    image.save(path, format="PNG")


def test_a_wide_image_is_capped_at_its_longer_side(tmp_path: Path) -> None:
    src, dst = tmp_path / "wide.png", tmp_path / "out.png"
    _synthetic(src, (300, 200))
    script.resize(src, dst)
    with Image.open(dst) as out:
        assert out.size == (128, 85)
        assert out.mode == "RGBA"


def test_a_tall_image_keeps_its_aspect(tmp_path: Path) -> None:
    src, dst = tmp_path / "tall.png", tmp_path / "out.png"
    _synthetic(src, (200, 300))
    script.resize(src, dst)
    with Image.open(dst) as out:
        assert out.size == (85, 128)


def test_a_small_image_is_not_enlarged(tmp_path: Path) -> None:
    src, dst = tmp_path / "small.png", tmp_path / "out.png"
    _synthetic(src, (50, 40))
    script.resize(src, dst)
    with Image.open(dst) as out:
        assert out.size == (50, 40)


def test_main_writes_every_png_in_the_folder(tmp_path: Path) -> None:
    src, dst = tmp_path / "src", tmp_path / "dst"
    src.mkdir()
    _synthetic(src / "a.png", (300, 200))
    _synthetic(src / "b.png", (100, 400))
    assert script.main([str(src), str(dst)]) == 0
    assert sorted(p.name for p in dst.glob("*.png")) == ["a.png", "b.png"]
    with Image.open(dst / "b.png") as out:
        assert out.size == (32, 128)
