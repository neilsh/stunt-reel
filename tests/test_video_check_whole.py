"""Offline tests for the whole-frame check of a video capture against its stream.

Every stream is synthetic: each test encodes a log of seeded palette indices with
``stunt_reel.tac.stream.encode_stream``, so ffmpeg is needed wherever one is encoded or decoded.
The AVI's frames are monkeypatched; the check never decodes a real AVI.
"""

from __future__ import annotations

import importlib.util
import shutil
import sys
from dataclasses import replace
from pathlib import Path
lazy from types import ModuleType

import numpy as np
import pytest

from stunt_reel import video_check
from stunt_reel.parity_artifacts import (
    Geometry,
    PaletteChange,
    PaletteLog,
    TickLog,
    VideoCapture,
    load_video_capture,
    write_video_capture,
)
from stunt_reel.tac import stream

FIXTURES = Path(__file__).parent / "fixtures" / "parity" / "video"
needs_ffmpeg = pytest.mark.skipif(
    shutil.which("ffmpeg") is None, reason="ffmpeg decodes the stream"
)

FIRST = 100
HEADER = "[F:00099 T:00:00:00.016] debugmsg: h0e4fc435db2585f1:patch3:1"
TRAILER = "[F:00112 T:00:00:00.200] debugmsg: exhold"
INITIAL = np.random.default_rng(11).integers(0, 256, (256, 3), dtype=np.uint8)


def pictures(count: int, seed: int = 3) -> list[np.ndarray]:
    """Seeded random palette-index pictures, ``(192, 320)`` each."""
    rng = np.random.default_rng(seed)
    return [
        rng.integers(0, 256, (stream.HEIGHT, stream.WIDTH), dtype=np.uint8) for _ in range(count)
    ]


def write_recording(directory: Path, data: list[np.ndarray], flags: list[int]) -> Path:
    """Encode a log of *data* (frame ``FIRST + n``, flags ``flags[n]``) into *directory*."""
    directory.mkdir(parents=True, exist_ok=True)
    lines = ["# lua debug log: unnamed", HEADER]
    for n, (picture, flag) in enumerate(zip(data, flags, strict=True)):
        payload = picture.tobytes().hex()
        lines.append(f"[F:{FIRST + n:05d} T:00:00:00.000] debugmsg: p{FIRST + n}:{flag}:{payload}")
    lines.append(TRAILER)
    log = directory / "stream.log"
    log.write_text("\n".join(lines) + "\n", encoding="utf-8")
    stream.encode_stream(log, directory)
    return directory


def palette(changes: tuple[PaletteChange, ...] = ()) -> PaletteLog:
    return PaletteLog(initial=tuple(map(tuple, INITIAL.tolist())), changes=changes)


def capture_with(count: int, palettes: PaletteLog) -> VideoCapture:
    """The fixture's capture, with a log of ``count`` frames from ``FIRST`` and *palettes*."""
    base = load_video_capture(FIXTURES / "with-slots")
    return replace(
        base,
        geometry=Geometry(width=stream.WIDTH, height=stream.HEIGHT),
        log=TickLog(
            frame=tuple(FIRST + n for n in range(count)),
            film_tick=tuple(range(count)),
            global_tick=tuple(range(count)),
        ),
        palettes=palettes,
        video_frames=None,
        rows=None,
        palette_changes=None,
        film_ticks=None,
    )


def rgb(data: np.ndarray, palettes: PaletteLog, frame: int) -> np.ndarray:
    """*data*'s indices through the working palette at *frame*, as an AVI frame."""
    return np.array(video_check.working_palette(palettes, frame)[data], dtype=np.uint8)


def whole(
    monkeypatch: pytest.MonkeyPatch,
    directory: Path,
    capture: VideoCapture,
    frames: list[np.ndarray],
    rows: tuple[int, int] = video_check.REFERENCE_ROWS,
) -> video_check.WholeCheck:
    """Run the check with *frames* standing in for the AVI."""

    def generated(*_args: object) -> object:
        yield from frames

    monkeypatch.setattr(video_check, "iter_video_frames", generated)
    return video_check.whole_check(directory, capture, rows=rows)


@needs_ffmpeg
def test_whole_frames_match_at_offsets_zero_plus_one_minus_one_and_plus_two(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    data = pictures(10)
    recording = write_recording(tmp_path / "rec", data, [2] * 10)
    palettes = palette()
    order = [0, 1, 1, 4, 2, 9, 6, 7, 8, 9]
    frames = [rgb(data[n], palettes, FIRST + index) for index, n in enumerate(order)]
    check = whole(monkeypatch, recording, capture_with(10, palettes), frames)
    assert [row.matched_offset for row in check.detail] == [0, 0, 1, -1, 2, None, 0, 0, 0, 0]
    assert (check.frames, check.in_palette_window, check.compared) == (10, 0, 10)
    assert (check.flagged, check.whole) == (10, 9)
    assert check.whole_by_offset == {"-1": 1, "0": 6, "1": 1, "2": 1}
    assert check.precision == pytest.approx(0.9)
    assert check.recall == pytest.approx(1.0)


@needs_ffmpeg
def test_a_frame_torn_between_two_pictures_is_not_whole(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    data = pictures(4)
    recording = write_recording(tmp_path / "rec", data, [2] * 4)
    palettes = palette()
    torn = rgb(data[1], palettes, FIRST + 1).copy()
    torn[100:] = rgb(data[2], palettes, FIRST + 1)[100:]
    frames = [rgb(data[0], palettes, FIRST), torn, rgb(data[2], palettes, FIRST + 2)]
    check = whole(monkeypatch, recording, capture_with(3, palettes), frames)
    assert check.detail[0].matched_offset == 0
    assert check.detail[1].matched_offset is None
    assert (check.flagged, check.whole) == (3, 2)
    assert (check.flagged_whole, check.flagged_not_whole) == (2, 1)
    assert check.precision == pytest.approx(2 / 3)


@needs_ffmpeg
def test_a_held_frame_is_never_used_as_the_whole_picture(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    data = pictures(4)
    recording = write_recording(tmp_path / "rec", data, [0, 2, 2, 2])
    palettes = palette()
    frames = [
        rgb(data[0], palettes, FIRST),
        rgb(data[1], palettes, FIRST + 1),
        rgb(data[1], palettes, FIRST + 2),
        rgb(data[3], palettes, FIRST + 3),
    ]
    check = whole(monkeypatch, recording, capture_with(4, palettes), frames)
    assert not check.detail[0].flagged
    assert check.detail[0].matched_offset is None
    assert [row.matched_offset for row in check.detail] == [None, 0, 1, 0]
    assert check.whole_by_offset == {"0": 2, "1": 1}


@needs_ffmpeg
def test_rows_inside_a_palette_write_s_lag_window_are_left_out(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    data = pictures(8)
    palettes = palette((PaletteChange(frame=FIRST + 3, first=7, rgb=((1, 2, 3),)),))
    recording = write_recording(tmp_path / "rec", data, [2] * 8)
    frames = [rgb(data[n], palettes, FIRST + n) for n in range(8)]
    check = whole(monkeypatch, recording, capture_with(8, palettes), frames)
    assert (check.frames, check.in_palette_window, check.compared) == (8, 3, 5)
    assert check.whole == 5
    assert [row.index for row in check.detail] == [0, 1, 2, 6, 7]


@needs_ffmpeg
def test_a_palette_write_after_a_row_does_not_change_the_palette_it_is_mapped_through(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    data = pictures(4)
    data[1] = np.full((stream.HEIGHT, stream.WIDTH), 7, dtype=np.uint8)
    initial = INITIAL.copy()
    initial[0] = (0, 0, 0)
    initial[7] = (10, 20, 30)
    palettes = PaletteLog(
        initial=tuple(map(tuple, initial.tolist())),
        changes=(PaletteChange(frame=FIRST + 1, first=7, rgb=((40, 50, 60),)),),
    )
    recording = write_recording(tmp_path / "rec", data, [2] * 4)
    # The AVI frame equals the next picture under the *new* palette; through the palette at its own
    # frame, as the check must read it, nothing matches.
    after = rgb(data[1], palettes, FIRST + 1)
    frames = [after, rgb(data[1], palettes, FIRST + 1), rgb(data[2], palettes, FIRST + 2)]
    check = whole(monkeypatch, recording, capture_with(3, palettes), frames)
    assert (check.frames, check.in_palette_window, check.compared) == (3, 2, 1)
    assert check.detail[0].matched_offset is None


@needs_ffmpeg
def test_the_two_by_two_table_and_its_precision_and_recall(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    data = pictures(4)
    recording = write_recording(tmp_path / "rec", data, [2, 2, 0, 0])
    palettes = palette()
    torn = rgb(data[1], palettes, FIRST + 1).copy()
    torn[100:] = rgb(data[2], palettes, FIRST + 1)[100:]
    unrelated = pictures(1, seed=9)[0]
    frames = [
        rgb(data[0], palettes, FIRST),
        torn,
        rgb(data[0], palettes, FIRST + 2),
        rgb(unrelated, palettes, FIRST + 3),
    ]
    check = whole(monkeypatch, recording, capture_with(4, palettes), frames)
    assert [row.matched_offset for row in check.detail] == [0, None, 2, None]
    assert (check.flagged_whole, check.flagged_not_whole) == (1, 1)
    assert (check.unflagged_whole, check.unflagged_not_whole) == (1, 1)
    assert check.precision == pytest.approx(0.5)
    assert check.recall == pytest.approx(0.5)


@needs_ffmpeg
def test_rows_narrow_the_comparison_and_a_narrow_range_can_make_a_tear_whole(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    data = pictures(3)
    recording = write_recording(tmp_path / "rec", data, [2] * 3)
    palettes = palette()
    torn = rgb(data[1], palettes, FIRST).copy()
    torn[10:] = rgb(data[2], palettes, FIRST)[10:]
    frames = [rgb(data[0], palettes, FIRST), torn]
    capture = capture_with(2, palettes)
    wide = whole(monkeypatch, recording, capture, frames, rows=(0, 184))
    narrow = whole(monkeypatch, recording, capture, frames, rows=(0, 9))
    assert wide.detail[1].matched_offset is None
    assert narrow.detail[1].matched_offset == 0
    assert narrow.rows == (0, 9)


def test_whole_check_refuses_rows_outside_the_stream_and_the_capture(tmp_path: Path) -> None:
    capture = capture_with(4, palette())
    for rows in ((2, 1), (0, 192), (0, 200)):
        with pytest.raises(ValueError, match="rows"):
            video_check.whole_check(tmp_path, capture, rows=rows)


@needs_ffmpeg
def test_a_tie_between_equal_pictures_takes_the_offsets_in_the_stated_order(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    data = pictures(12)
    data[1] = data[2].copy()  # row 2: 0 and +1 are the same picture
    data[5] = data[7].copy()  # row 6: +1 and -1 are the same picture
    data[8] = data[11].copy()  # row 10: -1 and +2 are the same picture
    recording = write_recording(tmp_path / "rec", data, [2] * 12)
    palettes = palette()
    frames = [rgb(data[n], palettes, FIRST + n) for n in range(12)]
    frames[6] = rgb(data[5], palettes, FIRST + 6)
    frames[10] = rgb(data[8], palettes, FIRST + 10)
    check = whole(monkeypatch, recording, capture_with(12, palettes), frames)
    assert check.detail[2].matched_offset == 0
    assert check.detail[6].matched_offset == 1
    assert check.detail[10].matched_offset == -1


def test_whole_check_refuses_an_avi_of_the_wrong_width(tmp_path: Path) -> None:
    capture = replace(
        capture_with(4, palette()),
        geometry=Geometry(width=stream.WIDTH - 2, height=stream.HEIGHT),
    )
    with pytest.raises(video_check.VideoCheckError, match="pixels wide"):
        video_check.whole_check(tmp_path, capture)


@needs_ffmpeg
def test_an_avi_longer_than_the_log_is_read_to_the_log_s_end(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    data = pictures(6)
    recording = write_recording(tmp_path / "rec", data, [2] * 6)
    palettes = palette()
    frames = [rgb(data[n], palettes, FIRST + n) for n in range(6)]
    check = whole(monkeypatch, recording, capture_with(4, palettes), frames)
    assert (check.frames, check.compared) == (4, 4)
    assert [row.index for row in check.detail] == [0, 1, 2, 3]


def test_whole_check_refuses_rows_past_a_capture_under_the_stream_height(
    tmp_path: Path,
) -> None:
    capture = replace(
        capture_with(4, palette()),
        geometry=Geometry(width=stream.WIDTH, height=180),
    )
    with pytest.raises(ValueError, match="capture's 180 rows"):
        video_check.whole_check(tmp_path, capture, rows=(0, 184))


@needs_ffmpeg
def test_rows_include_the_upper_bound(monkeypatch: pytest.MonkeyPatch, tmp_path: Path) -> None:
    data = pictures(3)
    recording = write_recording(tmp_path / "rec", data, [2] * 3)
    palettes = palette()
    torn = rgb(data[1], palettes, FIRST).copy()
    torn[9:] = rgb(data[2], palettes, FIRST)[9:]
    frames = [rgb(data[0], palettes, FIRST), torn]
    capture = capture_with(2, palettes)
    inclusive = whole(monkeypatch, recording, capture, frames, rows=(0, 9))
    exclusive = whole(monkeypatch, recording, capture, frames, rows=(0, 8))
    assert inclusive.detail[1].matched_offset is None
    assert exclusive.detail[1].matched_offset == 0


def load_video_derive() -> ModuleType:
    spec = importlib.util.spec_from_file_location(
        "video_derive", Path(__file__).parents[1] / "python" / "scripts" / "video_derive.py"
    )
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules["video_derive"] = module
    spec.loader.exec_module(module)
    return module


def test_parse_rows_takes_two_inclusive_rows_and_refuses_others() -> None:
    script = load_video_derive()
    assert script.parse_rows("0,184") == (0, 184)
    for value in ("0", "a,b", "5,4"):
        with pytest.raises(ValueError, match="--rows"):
            script.parse_rows(value)


@needs_ffmpeg
def test_the_whole_cli_prints_the_counts_and_refuses_invalid_rows(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    script = load_video_derive()
    data = pictures(4)
    recording = write_recording(tmp_path / "rec", data, [2] * 4)
    palettes = palette()
    write_video_capture(recording, capture_with(4, palettes), diagnostics={})
    frames = [rgb(data[n], palettes, FIRST + n) for n in range(4)]

    def generated(*_args: object) -> object:
        yield from frames

    monkeypatch.setattr(video_check, "iter_video_frames", generated)
    monkeypatch.setattr(script.dataroot, "data_root_flag", lambda _root: tmp_path)
    assert script.main(["whole", "--dir", str(recording), "--rows", "0,9"]) == 0
    assert "precision P(whole | flag)" in capsys.readouterr().out
    assert script.main(["whole", "--dir", str(recording), "--rows", "5,4"]) == 2
    assert "--rows" in capsys.readouterr().err


def test_the_whole_cli_refuses_a_capture_without_a_stream(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    script = load_video_derive()
    directory = tmp_path / "no-stream"
    directory.mkdir()
    write_video_capture(directory, capture_with(4, palette()), diagnostics={})
    monkeypatch.setattr(script.dataroot, "data_root_flag", lambda _root: tmp_path)
    assert script.main(["whole", "--dir", str(directory)]) == 2
    assert "no stream.json" in capsys.readouterr().err


def test_derive_refuses_without_a_film_or_dir(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    script = load_video_derive()
    monkeypatch.setattr(script.dataroot, "data_root_flag", lambda _root: tmp_path)
    assert script.main(["derive"]) == 2
    assert "name a film or --dir" in capsys.readouterr().err
