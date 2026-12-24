"""The composite-video command: its views, the capture's timing and the panel layout."""

from __future__ import annotations

import importlib.util
from pathlib import Path
from types import SimpleNamespace
from typing import Any

import numpy as np
import pytest

SCRIPTS = Path(__file__).resolve().parent.parent / "python" / "scripts"


def _load() -> Any:
    spec = importlib.util.spec_from_file_location("composite_video", SCRIPTS / "composite_video.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


composite_video = _load()


def test_views_default_to_the_four_panels_in_reading_order() -> None:
    args = composite_video.parse_args(["--out", "x.mp4"])
    assert args.views == ["capture", "diagnostic", "mode13h", "modern"]


def test_an_unknown_view_is_refused() -> None:
    with pytest.raises(SystemExit):
        composite_video.parse_args(["--out", "x.mp4", "--views", "capture,sepia"])


def test_each_capture_frame_holds_until_the_next_and_the_first_starts_at_zero() -> None:
    assert composite_video.hold_seconds([14, 24, 35]) == [0.48, 0.22, 1.0]


def test_the_concat_listing_repeats_the_last_image() -> None:
    listing = composite_video.concat_listing(["a.png", "b.png"], [0.5, 1.0])
    assert listing.splitlines() == [
        "file 'a.png'",
        "duration 0.5000",
        "file 'b.png'",
        "duration 1.0000",
        "file 'b.png'",
    ]


def test_four_panels_lay_out_two_by_two() -> None:
    graph = composite_video.filter_graph(["A", "B", "C", "D"], 2, 2, 25, "font=Sans")
    assert "xstack=inputs=4:layout=0_0|640_0|0_400|640_400" in graph
    assert graph.endswith("[out]")


def test_a_label_colon_is_escaped_for_drawtext() -> None:
    graph = composite_video.filter_graph(["a:b"], 1, 1, 25, "font=Sans")
    assert r"text='a\:b'" in graph
    assert "xstack" not in graph
    assert graph.endswith("[out]")


def test_a_grid_is_scaled_whole_and_each_label_sits_in_its_panel() -> None:
    graph = composite_video.grid_filter(["A", "B", "C"], 2, 2, "font=Sans")
    assert graph.startswith("scale=1280:-1:flags=neighbor,setsar=1,")
    assert "text='B':x=648:y=8" in graph
    assert "text='C':x=8:y=408" in graph


def test_panels_lay_out_in_rows_and_the_last_row_is_padded() -> None:
    panels = [np.full((2, 3, 3), n, dtype=np.uint8) for n in (1, 2, 3)]
    grid = composite_video.lay_out(panels, 2)
    assert grid.shape == (4, 6, 3)
    assert [grid[0, 0, 0], grid[0, 3, 0], grid[2, 0, 0], grid[2, 3, 0]] == [1, 2, 3, 0]


def test_sharp_renders_the_viewer_looks_at_the_panel_size_with_the_modern_extras() -> None:
    args = composite_video.parse_args(
        ["--out", "x.mp4", "--scale", "2", "--sharp", "--modern-extras", "no-grade, sun-shadows"]
    )
    assert composite_video.look_flags("modern", args) == [
        "--width", "640", "--height", "400", "--viewport-rows", "370",
        "--look", "modern", "--no-grade", "--sun-shadows",
    ]  # fmt: skip
    assert composite_video.look_flags("diagnostic", args)[:2] == ["--width", "640"]
    assert composite_video.look_flags("mode13h", args) == [
        "--width", "320", "--height", "200", "--viewport-rows", "185", "--look", "mode13h",
    ]  # fmt: skip


def test_without_sharp_every_look_renders_at_320x200() -> None:
    args = composite_video.parse_args(["--out", "x.mp4"])
    assert composite_video.render_scale("modern", args) == 1
    assert composite_video.look_flags("modern", args)[:2] == ["--width", "320"]


def test_an_unknown_modern_extra_is_refused() -> None:
    with pytest.raises(SystemExit):
        composite_video.parse_args(["--out", "x.mp4", "--modern-extras", "bloom,lensflare"])


def test_a_panel_is_enlarged_by_repeating_pixels() -> None:
    panel = np.arange(4, dtype=np.uint8).reshape(1, 2, 2)
    big = composite_video.enlarge(panel, 2)
    assert big.shape == (2, 4, 2)
    assert big[:, :, 0].tolist() == [[0, 0, 2, 2], [0, 0, 2, 2]]


def test_video_dir_needs_as_seen_or_held() -> None:
    with pytest.raises(SystemExit):
        composite_video.parse_args(["--out", "x.mp4", "--video-dir", "d"])
    args = composite_video.parse_args(["--out", "x.mp4", "--as-seen", "--video-dir", "d"])
    assert args.as_seen
    held = composite_video.parse_args(["--out", "x.mp4", "--held", "--video-dir", "d"])
    assert held.held


def test_held_and_as_seen_are_exclusive() -> None:
    with pytest.raises(SystemExit):
        composite_video.parse_args(["--out", "x.mp4", "--as-seen", "--held"])


def test_a_missing_ffmpeg_is_refused_before_building(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    def built() -> None:
        raise AssertionError("build_release ran without ffmpeg")

    monkeypatch.setattr(composite_video.shutil, "which", lambda _name: None)
    monkeypatch.setattr(composite_video.parity_pipeline, "build_release", built)
    assert composite_video.main(["--out", str(tmp_path / "x.mp4")]) == 1
    assert "ffmpeg" in capsys.readouterr().err


def test_held_without_a_stream_is_refused_before_building(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    def built() -> None:
        raise AssertionError("build_release ran without a stream")

    monkeypatch.setattr(composite_video.shutil, "which", lambda _name: "ffmpeg")
    monkeypatch.setattr(composite_video.dataroot, "data_root_flag", lambda _root: tmp_path)
    monkeypatch.setattr(
        composite_video, "as_seen_job", lambda _root, _film: SimpleNamespace(slug="ctry")
    )
    monkeypatch.setattr(composite_video.parity_pipeline, "build_release", built)
    empty = tmp_path / "empty"
    empty.mkdir()
    argv = ["--out", str(tmp_path / "x.mp4"), "--held", "--video-dir", str(empty)]
    assert composite_video.main(argv) == 1
    assert "stream.json" in capsys.readouterr().err


def test_a_video_check_error_during_compose_is_refused(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    def failed(*_args: object, **_kwargs: object) -> tuple[int, int]:
        raise composite_video.video_check.VideoCheckError("compose failed")

    monkeypatch.setattr(composite_video.shutil, "which", lambda _name: "ffmpeg")
    monkeypatch.setattr(composite_video.dataroot, "data_root_flag", lambda _root: tmp_path)
    monkeypatch.setattr(
        composite_video, "as_seen_job", lambda _root, _film: SimpleNamespace(slug="ctry")
    )
    monkeypatch.setattr(composite_video.parity_pipeline, "build_release", lambda: None)
    monkeypatch.setattr(composite_video, "compose_full_rate", failed)
    video = tmp_path / "video"
    video.mkdir()
    (video / "stream.json").write_text(
        '{"first_frame": 0, "frames": 1, "held": []}', encoding="utf-8"
    )
    (video / "stream.mkv").write_bytes(b"")
    argv = ["--out", str(tmp_path / "x.mp4"), "--held", "--video-dir", str(video)]
    assert composite_video.main(argv) == 1
    assert "compose failed" in capsys.readouterr().err
