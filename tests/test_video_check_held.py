"""Offline tests for --held: the stream's last finished picture over a frame it does not finish.

Most tests call :func:`stunt_reel.video_check.hold_finished` directly; a few call
``read_stream_info`` or ``iter_held_frames``. Only the last encodes a synthetic stream and needs
ffmpeg. No test decodes a real AVI or reads a capture.
"""

from __future__ import annotations

import shutil
from dataclasses import replace
from pathlib import Path
from types import SimpleNamespace
lazy from collections.abc import Iterator

import numpy as np
import pytest

from stunt_reel import video_check
from stunt_reel.parity_artifacts import PaletteChange, PaletteLog, load_video_capture
from stunt_reel.tac import stream

FIXTURES = Path(__file__).parent / "fixtures" / "parity" / "video"
needs_ffmpeg = pytest.mark.skipif(
    shutil.which("ffmpeg") is None, reason="ffmpeg decodes the stream"
)

FIRST = 100
HEADER = "[F:00099 T:00:00:00.016] debugmsg: h0e4fc435db2585f1:patch3:1"
TRAILER = "[F:00112 T:00:00:00.200] debugmsg: exhold"
INITIAL = np.random.default_rng(11).integers(0, 256, (256, 3), dtype=np.uint8)


def palette(changes: tuple[PaletteChange, ...] = ()) -> PaletteLog:
    return PaletteLog(initial=tuple(map(tuple, INITIAL.tolist())), changes=changes)


def pictures(count: int, seed: int = 3) -> list[np.ndarray]:
    """Seeded random palette-index pictures, ``(192, 320)`` each."""
    rng = np.random.default_rng(seed)
    return [
        rng.integers(0, 256, (stream.HEIGHT, stream.WIDTH), dtype=np.uint8) for _ in range(count)
    ]


def avi_frames(count: int, seed: int = 5) -> list[np.ndarray]:
    """Seeded random AVI frames, ``(200, 320, 3)`` each: the stream's rows plus the HUD's."""
    rng = np.random.default_rng(seed)
    return [rng.integers(0, 256, (200, stream.WIDTH, 3), dtype=np.uint8) for _ in range(count)]


def frame(
    index: int, emu_frame: int, rgb: np.ndarray, render_tick: int
) -> video_check.CaptureFrame:
    """A capture frame whose film tick is its emulated frame, as the rule never reads the tag."""
    return video_check.CaptureFrame(index, rgb, emu_frame, emu_frame, render_tick)


def test_a_finished_frame_shows_its_stream_picture_through_the_palette_at_its_frame() -> None:
    palettes = palette()
    data = pictures(2)
    avi = avi_frames(2)
    frames = [frame(0, FIRST, avi[0], 10), frame(1, FIRST + 1, avi[1], 11)]
    shown = list(video_check.hold_finished(frames, iter(data), FIRST, 2, frozenset(), palettes))
    assert np.array_equal(
        shown[0].rgb[: stream.HEIGHT], video_check.working_palette(palettes, FIRST)[data[0]]
    )
    assert np.array_equal(shown[0].rgb[stream.HEIGHT :], avi[0][stream.HEIGHT :])
    assert shown[0].render_tick == 10
    assert not shown[0].repeated


def test_a_held_frame_repeats_the_last_finished_picture_and_its_render_tick() -> None:
    palettes = palette()
    data = pictures(2)
    avi = avi_frames(2)
    frames = [frame(0, FIRST, avi[0], 10), frame(1, FIRST + 1, avi[1], 11)]
    shown = list(
        video_check.hold_finished(frames, iter(data), FIRST, 2, frozenset({FIRST + 1}), palettes)
    )
    display = video_check.working_palette(palettes, FIRST + 1)
    assert np.array_equal(shown[1].rgb[: stream.HEIGHT], display[data[0]])
    assert shown[1].render_tick == 10
    assert shown[1].repeated


def test_a_repeated_picture_takes_the_palette_of_the_displayed_frame() -> None:
    change = PaletteChange(frame=FIRST + 1, first=7, rgb=((40, 50, 60),))
    palettes = palette((change,))
    data = pictures(2)
    data[0] = np.full((stream.HEIGHT, stream.WIDTH), 7, dtype=np.uint8)
    avi = avi_frames(2)
    frames = [frame(0, FIRST, avi[0], 10), frame(1, FIRST + 1, avi[1], 11)]
    shown = list(
        video_check.hold_finished(frames, iter(data), FIRST, 2, frozenset({FIRST + 1}), palettes)
    )
    displayed = video_check.working_palette(palettes, FIRST + 1)
    earlier = video_check.working_palette(palettes, FIRST)
    assert np.array_equal(shown[1].rgb[: stream.HEIGHT], displayed[data[0]])
    assert not np.array_equal(shown[1].rgb[: stream.HEIGHT], earlier[data[0]])


def test_frames_before_the_first_finished_picture_show_the_avi_as_recorded() -> None:
    palettes = palette()
    data = pictures(2)
    avi = avi_frames(2)
    frames = [frame(0, FIRST, avi[0], 10), frame(1, FIRST + 1, avi[1], 11)]
    shown = list(
        video_check.hold_finished(
            frames, iter(data), FIRST, 2, frozenset({FIRST, FIRST + 1}), palettes
        )
    )
    assert np.array_equal(shown[0].rgb, avi[0])
    assert shown[0].render_tick == 10
    assert not shown[0].repeated
    assert np.array_equal(shown[1].rgb, avi[1])
    assert shown[1].render_tick == 11
    assert not shown[1].repeated


def test_a_frame_the_stream_lacks_repeats_the_last_finished_picture() -> None:
    palettes = palette()
    data = pictures(3)
    avi = avi_frames(3)
    frames = [frame(n, FIRST + n, avi[n], 10 + n) for n in range(3)]
    shown = list(video_check.hold_finished(frames, iter(data), FIRST, 2, frozenset(), palettes))
    assert not shown[1].repeated
    assert shown[2].repeated
    display = video_check.working_palette(palettes, FIRST + 2)
    assert np.array_equal(shown[2].rgb[: stream.HEIGHT], display[data[1]])
    assert shown[2].render_tick == 11


def test_a_stream_that_ends_inside_its_recorded_range_is_refused() -> None:
    palettes = palette()
    data = pictures(2)
    avi = avi_frames(3)
    frames = [frame(n, FIRST + n, avi[n], n) for n in range(3)]
    with pytest.raises(video_check.VideoCheckError, match="stream ends"):
        list(video_check.hold_finished(frames, iter(data), FIRST, 3, frozenset(), palettes))


def test_frames_that_go_backwards_and_a_narrow_or_short_capture_are_refused() -> None:
    palettes = palette()
    data = pictures(2)
    avi = avi_frames(2)
    backwards = [frame(0, FIRST + 1, avi[0], 0), frame(1, FIRST, avi[1], 1)]
    with pytest.raises(video_check.VideoCheckError, match="backwards"):
        list(video_check.hold_finished(backwards, iter(data), FIRST, 2, frozenset(), palettes))
    narrow = [frame(0, FIRST, np.zeros((200, 64, 3), dtype=np.uint8), 0)]
    with pytest.raises(video_check.VideoCheckError, match="320 pixels wide"):
        list(video_check.hold_finished(narrow, iter(data), FIRST, 1, frozenset(), palettes))
    short = [frame(0, FIRST, np.zeros((191, stream.WIDTH, 3), dtype=np.uint8), 0)]
    with pytest.raises(video_check.VideoCheckError, match="at least 192 rows"):
        list(video_check.hold_finished(short, iter(data), FIRST, 1, frozenset(), palettes))


def test_a_recording_without_a_stream_is_refused(tmp_path: Path) -> None:
    (tmp_path / "meta.json").write_text("{}", encoding="utf-8")
    with pytest.raises(video_check.VideoCheckError, match=r"stream\.json"):
        video_check.read_stream_info(tmp_path)
    document = '{"first_frame": 0, "frames": 1, "held": []}'
    (tmp_path / "stream.json").write_text(document, encoding="utf-8")
    with pytest.raises(video_check.VideoCheckError, match=r"stream\.mkv"):
        video_check.read_stream_info(tmp_path)


def test_a_stream_document_with_an_unreadable_key_is_refused(tmp_path: Path) -> None:
    (tmp_path / "stream.mkv").write_bytes(b"")
    (tmp_path / "stream.json").write_text('{"first_frame": 0, "held": []}', encoding="utf-8")
    with pytest.raises(video_check.VideoCheckError, match=r"stream\.json"):
        video_check.read_stream_info(tmp_path)


class _BrokenStream:
    """A stream decoder that fails on its first picture."""

    def __iter__(self) -> Iterator[np.ndarray]:
        return self

    def __next__(self) -> np.ndarray:
        raise stream.StreamError("cannot decode the stream")

    def close(self) -> None:
        """The generator protocol's ``close`` that the real decoder has."""


def test_iter_held_frames_turns_a_stream_decode_error_into_a_video_check_error(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    (tmp_path / "stream.mkv").write_bytes(b"")
    (tmp_path / "stream.json").write_text(
        '{"first_frame": 100, "frames": 1, "held": []}', encoding="utf-8"
    )
    avi = avi_frames(1, seed=13)
    base = SimpleNamespace(palettes=palette())

    def capture_frames(_directory: Path) -> Iterator[video_check.CaptureFrame]:
        yield frame(0, FIRST, avi[0], 10)

    monkeypatch.setattr(video_check, "iter_capture_frames", capture_frames)
    monkeypatch.setattr(video_check, "load_video_capture", lambda _directory: base)
    monkeypatch.setattr(stream, "decode_stream", lambda _path: _BrokenStream())
    with pytest.raises(video_check.VideoCheckError, match="cannot decode the stream"):
        list(video_check.iter_held_frames(tmp_path))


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


@needs_ffmpeg
def test_iter_held_frames_reads_the_stream_and_marks_the_held_frames(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    data = pictures(6, seed=9)
    recording = write_recording(tmp_path / "rec", data, [2, 0, 2, 2, 0, 0])
    avi = avi_frames(6, seed=11)
    palettes = palette()
    base = replace(load_video_capture(FIXTURES / "with-slots"), palettes=palettes)

    def capture_frames(_directory: Path) -> Iterator[video_check.CaptureFrame]:
        for n, rgb in enumerate(avi):
            yield frame(n, FIRST + n, rgb, 10 + n)

    monkeypatch.setattr(video_check, "iter_capture_frames", capture_frames)
    monkeypatch.setattr(video_check, "load_video_capture", lambda _directory: base)
    shown = list(video_check.iter_held_frames(recording))
    assert [item.repeated for item in shown] == [False, True, False, False, True, True]
    assert np.array_equal(shown[1].rgb[: stream.HEIGHT], shown[0].rgb[: stream.HEIGHT])
