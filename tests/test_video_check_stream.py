"""Offline tests for the stream checks of the video capture: pages, replay, pairing and the CLI.

The streams are synthetic: a test that needs one encodes a log of seeded palette indices with
``stunt_reel.tac.stream.encode_stream``, so ffmpeg is needed wherever a test encodes or decodes one.
"""

from __future__ import annotations

import importlib.util
import json
import shutil
import sys
from dataclasses import replace
from pathlib import Path
lazy from types import ModuleType

import numpy as np
import pytest

from stunt_reel import video_check
from stunt_reel.parity_artifacts import (
    VIDEO_FILE,
    CapturedFrame,
    CaptureSet,
    Geometry,
    PaletteChange,
    PaletteLog,
    VideoCapture,
    load_video_capture,
    read_capture,
    write_capture,
    write_video_capture,
)
from stunt_reel.tac import stream
from stunt_reel.video_check import StreamPageMatch, StreamRun, VideoCheckError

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


def write_reference(directory: Path, pages: list[tuple[int, np.ndarray, np.ndarray]]) -> Path:
    """A pinned reference of ``(emu_frame, indices, palette)`` pages, as ``read_capture`` reads it."""
    reference = directory / "reference"
    reference.mkdir(parents=True)
    frames = tuple(
        CapturedFrame(ordinal=i + 1, film_tick=i, frame_file=f"{i}.idx", palette_file=f"{i}.json")
        for i in range(len(pages))
    )
    film = load_video_capture(FIXTURES / "with-slots").film
    capture = CaptureSet(1, film, Geometry(width=stream.WIDTH, height=stream.HEIGHT), frames)
    write_capture(reference, capture, frame_diagnostics=[{"emu_frame": emu} for emu, _, _ in pages])
    for i, (_, indices, palette) in enumerate(pages):
        indices.tofile(reference / f"{i}.idx")
        (reference / f"{i}.json").write_text(json.dumps(palette.tolist()), encoding="utf-8")
    return reference


def capture_with(palettes: PaletteLog) -> VideoCapture:
    """The with-slots fixture, with its palette history replaced."""
    return replace(load_video_capture(FIXTURES / "with-slots"), palettes=palettes)


def initial_palette(changes: tuple[PaletteChange, ...] = ()) -> PaletteLog:
    return PaletteLog(initial=tuple(map(tuple, INITIAL.tolist())), changes=changes)


@needs_ffmpeg
def test_a_page_matches_the_stream_at_offset_zero_and_at_plus_one(tmp_path: Path) -> None:
    data = pictures(12)
    recording = write_recording(tmp_path / "rec", data, [2] * 12)
    reference = write_reference(
        tmp_path,
        [(104, data[4], INITIAL), (106, data[7], INITIAL)],
    )
    matches, skipped = video_check.stream_page_matches(
        recording, capture_with(initial_palette()), reference, search=2
    )
    assert skipped == 0
    assert [(m.emu_frame, m.offset, m.differing_pixels) for m in matches] == [
        (104, 0, 0),
        (106, 1, 0),
    ]
    assert all(m.palette_equal and not m.on_held for m in matches)


@needs_ffmpeg
def test_a_page_on_a_held_frame_is_flagged(tmp_path: Path) -> None:
    data = pictures(12)
    flags = [2] * 12
    flags[105 - FIRST] = 0
    recording = write_recording(tmp_path / "rec", data, flags)
    reference = write_reference(
        tmp_path,
        [(104, data[4], INITIAL), (105, data[5], INITIAL)],
    )
    matches, _ = video_check.stream_page_matches(
        recording, capture_with(initial_palette()), reference, search=2
    )
    assert [(m.emu_frame, m.offset, m.on_held) for m in matches] == [
        (104, 0, False),
        (105, 0, True),
    ]


@needs_ffmpeg
def test_palette_equal_follows_the_working_palette_at_the_matched_frame(tmp_path: Path) -> None:
    data = pictures(12)
    recording = write_recording(tmp_path / "rec", data, [2] * 12)
    changed = INITIAL.copy()
    changed[5] = (1, 2, 3)
    change = PaletteChange(frame=106, first=5, rgb=((1, 2, 3),))
    reference = write_reference(
        tmp_path,
        [(104, data[4], INITIAL), (108, data[8], changed), (108, data[8], INITIAL)],
    )
    matches, _ = video_check.stream_page_matches(
        recording, capture_with(initial_palette((change,))), reference, search=2
    )
    assert [m.palette_equal for m in matches] == [True, True, False]


@needs_ffmpeg
def test_a_page_whose_window_leaves_the_stream_is_skipped(tmp_path: Path) -> None:
    data = pictures(12)
    recording = write_recording(tmp_path / "rec", data, [2] * 12)
    reference = write_reference(
        tmp_path,
        [(100, data[0], INITIAL), (104, data[4], INITIAL)],
    )
    matches, skipped = video_check.stream_page_matches(
        recording, capture_with(initial_palette()), reference, search=2
    )
    assert skipped == 1
    assert [m.emu_frame for m in matches] == [104]
    check = video_check.summarise_stream(matches, skipped)
    assert (check.pages, check.skipped, check.offsets) == (2, 1, {"0": 1})
    assert (check.exact_pages, check.on_held_pages, check.palette_equal_pages) == (1, 0, 1)


def test_the_stream_summary_counts_offsets_exact_held_and_palette_pages() -> None:
    matches = [
        StreamPageMatch(1, 10, 0, 0, False, True),
        StreamPageMatch(2, 20, -1, 7, True, False),
        StreamPageMatch(3, 30, -1, 0, False, True),
    ]
    check = video_check.summarise_stream(matches, 2)
    assert check.pages == 5
    assert check.offsets == {"-1": 2, "0": 1}
    assert (check.exact_pages, check.on_held_pages, check.palette_equal_pages) == (2, 1, 2)


def test_the_working_palette_applies_each_write_at_or_before_the_frame() -> None:
    palettes = initial_palette(
        (
            PaletteChange(frame=5, first=0, rgb=((9, 9, 9), (8, 8, 8))),
            PaletteChange(9, 1, ((7, 7, 7),)),
        )
    )
    assert video_check.working_palette(palettes, 4).tolist() == INITIAL.tolist()
    at_five = video_check.working_palette(palettes, 5)
    assert at_five[0].tolist() == [9, 9, 9]
    assert at_five[1].tolist() == [8, 8, 8]
    assert video_check.working_palette(palettes, 9)[1].tolist() == [7, 7, 7]


@needs_ffmpeg
def test_load_stream_decodes_the_pictures_and_refuses_a_missing_or_short_stream(
    tmp_path: Path,
) -> None:
    data = pictures(3)
    recording = write_recording(tmp_path / "rec", data, [2, 0, 2])
    loaded = video_check.load_stream(recording)
    assert loaded.first_frame == FIRST
    assert loaded.held == frozenset({FIRST + 1})
    assert loaded.picture(FIRST + 2).tobytes() == data[2].tobytes()
    with pytest.raises(VideoCheckError, match="holds no picture"):
        loaded.picture(FIRST + 3)
    with pytest.raises(VideoCheckError, match=r"no stream\.json"):
        video_check.load_stream(tmp_path / "empty")
    document = json.loads((recording / stream.JSON_NAME).read_text(encoding="utf-8"))
    document["frames"] = 4
    (recording / stream.JSON_NAME).write_text(json.dumps(document), encoding="utf-8")
    with pytest.raises(VideoCheckError, match="decodes to 3 pictures"):
        video_check.load_stream(recording)


@pytest.fixture
def recordings(tmp_path: Path) -> tuple[Path, Path]:
    made = []
    for name in ("first", "second"):
        directory = tmp_path / name
        shutil.copytree(
            FIXTURES / "with-slots", directory, ignore=shutil.ignore_patterns("derived*")
        )
        (directory / VIDEO_FILE).write_bytes(b"one recording")
        made.append(directory)
    return made[0], made[1]


def write_stream_json(directory: Path, sha: str, frames: int) -> None:
    (directory / stream.JSON_NAME).write_text(
        json.dumps({"sha256_raw": sha, "frames": frames}), encoding="utf-8"
    )


def test_replay_compares_the_streams_when_both_recordings_hold_one(
    recordings: tuple[Path, Path],
) -> None:
    first, second = recordings
    write_stream_json(first, "aa", 5)
    write_stream_json(second, "aa", 5)
    replay = video_check.replay_report(first, second)
    assert replay.stream_identical is True
    assert replay.identical


def test_a_differing_stream_makes_the_recordings_differ(recordings: tuple[Path, Path]) -> None:
    first, second = recordings
    write_stream_json(first, "aa", 5)
    write_stream_json(second, "bb", 5)
    replay = video_check.replay_report(first, second)
    assert replay.stream_identical is False
    assert replay.video_identical
    assert replay.meta_identical
    assert not replay.identical


def test_a_stream_missing_from_one_recording_leaves_the_replay_unchanged(
    recordings: tuple[Path, Path],
) -> None:
    first, second = recordings
    write_stream_json(first, "aa", 5)
    replay = video_check.replay_report(first, second)
    assert replay.stream_identical is None
    assert replay.identical


@needs_ffmpeg
def test_pairing_with_a_stream_drops_held_rows_and_keys_by_index_bytes(tmp_path: Path) -> None:
    # Rows 1, 3, 5, 7 and 9 end a run. The palette write at frame 102 (row 2) puts row 3 in its lag
    # window and changes entry 7, which every picture holds: rows 5 and 9 show other colours for
    # the same indices as row 1, so only index bytes agree across it. Row 7 (frame 107) is held and
    # its picture differs, so it is compared only if it is not dropped.
    shared = np.zeros((stream.HEIGHT, stream.WIDTH), dtype=np.uint8)
    shared[0, 0] = 7
    data = [shared] * 12
    data[7] = pictures(1, seed=5)[0]
    run = StreamRun(
        first_frame=FIRST,
        held=frozenset({FIRST + 7}),
        pictures={FIRST + n: picture for n, picture in enumerate(data)},
    )
    capture = load_video_capture(FIXTURES / "with-slots")
    palettes = initial_palette((PaletteChange(frame=102, first=7, rgb=((1, 2, 3),)),))
    capture = replace(
        capture,
        geometry=replace(capture.geometry, width=stream.WIDTH, height=stream.HEIGHT),
        log=replace(
            capture.log,
            frame=tuple(FIRST + n for n in range(12)),
            film_tick=tuple(range(12)),
            global_tick=tuple(range(12)),
            slot_clock=tuple(i // 2 for i in range(12)),
            slot_ticks=(0,) * 12,
        ),
        palettes=palettes,
    )
    # No AVI in the directory: with a stream the video is not read.
    check = video_check.pairing_check(tmp_path, capture, (0,) * 12, stream=run)
    assert check.held_dropped == 1
    assert check.compared == 3
    assert check.by_render_tick.shared == 1
    assert check.by_render_tick.conflicting == 0


def synthetic_avi_capture(directory: Path) -> VideoCapture:
    """The with-slots log over the synthetic AVI copied into *directory* (frames 101..112).

    Rows 1, 3, 5, 7 and 9 end a run, and none lies in a palette write's lag window.
    """
    shutil.copy(FIXTURES / "synthetic.avi", directory / VIDEO_FILE)
    capture = load_video_capture(FIXTURES / "with-slots")
    return replace(
        capture,
        geometry=replace(capture.geometry, width=64, height=48),
        log=replace(
            capture.log,
            frame=tuple(range(101, 113)),
            film_tick=tuple(range(12)),
            global_tick=tuple(range(12)),
            slot_clock=tuple(i // 2 for i in range(12)),
            slot_ticks=(0,) * 12,
        ),
        palettes=replace(capture.palettes, changes=()),
    )


@needs_ffmpeg
def test_pairing_the_avi_leaves_out_the_held_frames_it_is_given(tmp_path: Path) -> None:
    capture = synthetic_avi_capture(tmp_path)
    ticks = tuple(range(12))
    plain = video_check.pairing_check(tmp_path, capture, ticks, rows=(0, 47))
    assert (plain.compared, plain.held_dropped) == (5, 0)
    # Row 7 is frame 108; frame 104 is row 3; frame 103 (row 2) is not a run end and costs nothing.
    left_out = video_check.pairing_check(
        tmp_path, capture, ticks, rows=(0, 47), held=frozenset({104, 108, 103})
    )
    assert (left_out.compared, left_out.held_dropped) == (3, 2)
    assert left_out.run_ends == plain.run_ends
    empty = video_check.pairing_check(tmp_path, capture, ticks, rows=(0, 47), held=frozenset())
    assert empty == plain


def test_held_frames_reads_the_stream_json_and_refuses_without_one(tmp_path: Path) -> None:
    with pytest.raises(VideoCheckError, match=r"no stream\.json"):
        video_check.held_frames(tmp_path)
    (tmp_path / stream.JSON_NAME).write_text(json.dumps({"frames": 3}), encoding="utf-8")
    with pytest.raises(VideoCheckError, match="held"):
        video_check.held_frames(tmp_path)
    (tmp_path / stream.JSON_NAME).write_text(json.dumps({"held": [104, 108]}), encoding="utf-8")
    assert video_check.held_frames(tmp_path) == frozenset({104, 108})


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


def test_the_cli_takes_the_stream_flag_on_reference_check_and_pairing(tmp_path: Path) -> None:
    script = load_video_derive()
    assert script.parse_args(["reference-check", "ctry", "--stream"]).stream is True
    assert script.parse_args(["reference-check", "ctry"]).stream is False
    args = script.parse_args(["pairing", "--dir", str(tmp_path), "--stream"])
    assert args.stream is True
    assert script.parse_args(["pairing", "--dir", str(tmp_path)]).stream is False


def test_replay_prints_the_stream_line_only_when_both_recordings_have_one(
    recordings: tuple[Path, Path], capsys: pytest.CaptureFixture[str]
) -> None:
    script = load_video_derive()
    first, second = recordings
    assert script.run_replay(first, second) == 0
    assert "stream: not compared" in capsys.readouterr().out
    write_stream_json(first, "aa", 5)
    write_stream_json(second, "bb", 5)
    assert script.run_replay(first, second) == 1
    assert "stream hashes identical: False" in capsys.readouterr().out


def test_the_cli_takes_drop_held_only_without_stream(tmp_path: Path) -> None:
    script = load_video_derive()
    assert script.parse_args(["pairing", "--dir", str(tmp_path)]).drop_held is False
    assert script.parse_args(["pairing", "--dir", str(tmp_path), "--drop-held"]).drop_held is True
    with pytest.raises(SystemExit):
        script.parse_args(["pairing", "--dir", str(tmp_path), "--stream", "--drop-held"])


def test_drop_held_refuses_a_recording_with_no_stream_json(
    recordings: tuple[Path, Path], tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    script = load_video_derive()
    status = script.main(
        ["--data-root", str(tmp_path), "pairing", "--dir", str(recordings[0]), "--drop-held"]
    )
    assert status == 2
    assert "no stream.json" in capsys.readouterr().err
    assert not (recordings[0] / "derived.json").exists()


def test_prev_words_writes_a_copy_only_when_every_page_is_derived(tmp_path: Path) -> None:
    script = load_video_derive()
    video_dir = FIXTURES / "with-slots"
    film = load_video_capture(video_dir).film
    reference = tmp_path / "reference"
    reference.mkdir()
    pages = (
        CapturedFrame(
            ordinal=1,
            film_tick=8,
            frame_file="tick_1.idx",
            palette_file="p.json",
            slot_clock=6,
            slot_ticks=2,
        ),
        CapturedFrame(
            ordinal=2,
            film_tick=9,
            frame_file="tick_2.idx",
            palette_file="p.json",
            slot_clock=7,
            slot_ticks=1,
        ),
    )
    write_capture(
        reference,
        CaptureSet(1, film, Geometry(width=4, height=2), pages),
        frame_diagnostics=[{"emu_frame": 103}, {"emu_frame": 104}],
    )
    before = (reference / "meta.json").read_bytes()

    assert script.run_prev_words(video_dir, reference, None) == 0
    assert not (tmp_path / "out").exists()

    out = tmp_path / "out"
    assert script.run_prev_words(video_dir, reference, out) == 0
    written = read_capture(out)
    assert (written.frames[0].prev_slot_clock, written.frames[0].prev_slot_ticks) == (5, 1)
    assert (written.frames[1].prev_slot_clock, written.frames[1].prev_slot_ticks) == (6, 2)
    assert (reference / "meta.json").read_bytes() == before

    mismatched = tmp_path / "mismatched"
    mismatched.mkdir()
    mismatched_pages = (
        *pages,
        CapturedFrame(
            ordinal=3,
            film_tick=7,
            frame_file="tick_3.idx",
            palette_file="p.json",
            slot_clock=9,
            slot_ticks=9,
        ),
    )
    write_capture(
        mismatched,
        CaptureSet(1, film, Geometry(width=4, height=2), mismatched_pages),
        frame_diagnostics=[
            {"emu_frame": 103},
            {"emu_frame": 104},
            {"emu_frame": 102},
        ],
    )
    refused = tmp_path / "refused"
    assert script.run_prev_words(video_dir, mismatched, refused) == 2
    assert not refused.exists()
    assert script.run_prev_words(video_dir, reference, out) == 2

    # --replace swaps the derived copy into the store in place of the capture it was read from.
    store = tmp_path / "store" / "frames"
    shutil.copytree(mismatched, store)
    assert script.run_prev_words(video_dir, mismatched, None, store=store) == 2
    assert read_capture(store).frames[0].prev_slot_clock is None
    assert script.run_prev_words(video_dir, reference, None, store=store) == 0
    assert [frame.prev_slot_clock for frame in read_capture(store).frames] == [5, 6]
    assert sorted(path.name for path in store.parent.iterdir()) == ["frames", "frames.lock"]


def test_bank_words_write_a_table_only_when_every_page_is_derived(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    script = load_video_derive()
    plain = load_video_capture(FIXTURES / "with-slots")
    banked = replace(
        plain, log=replace(plain.log, bank_word_12=(0, 0, 256, 0), previous_var10=(3, 3, 4, 4))
    )
    video_dir = tmp_path / "video"
    video_dir.mkdir()
    write_video_capture(video_dir, banked, diagnostics={})
    reference = tmp_path / "reference"
    reference.mkdir()
    page = CapturedFrame(
        ordinal=1,
        film_tick=8,
        frame_file="tick_1.idx",
        palette_file="p.json",
        slot_clock=6,
        slot_ticks=2,
    )
    write_capture(
        reference,
        CaptureSet(1, plain.film, Geometry(width=4, height=2), (page,)),
        frame_diagnostics=[{"emu_frame": 103}],
    )

    table = tmp_path / "bank.json"
    assert script.run_bank_words(video_dir, reference, table) == 0
    written = json.loads(table.read_text(encoding="utf-8"))
    assert written["pages"] == [{"ordinal": 1, "bank_word_12": 256, "prev_bank_word_12": 0}]
    assert "1 of 1 pages derived" in capsys.readouterr().out
    assert script.run_bank_words(video_dir, reference, table) == 2
    assert script.run_bank_words(video_dir, reference, table, tmp_path / "unwritten") == 2
    assert not (tmp_path / "unwritten").exists()

    out = tmp_path / "out"
    assert script.run_bank_words(video_dir, reference, None, out) == 0
    (written,) = read_capture(out).frames
    assert (written.bank_word_12, written.prev_bank_word_12) == (256, 0)
    assert (written.prev_slot_clock, written.prev_slot_ticks) == (5, 1)
    store = tmp_path / "store" / "frames"
    shutil.copytree(reference, store)
    assert script.run_bank_words(video_dir, reference, None, store=store) == 0
    assert read_capture(store).frames[0].bank_word_12 == 256

    unlogged = tmp_path / "unlogged"
    shutil.copytree(reference, unlogged)
    write_capture(
        unlogged,
        CaptureSet(1, plain.film, Geometry(width=4, height=2), (page,)),
        frame_diagnostics=[{"emu_frame": 101}],
    )
    refused = tmp_path / "refused.json"
    assert script.run_bank_words(video_dir, unlogged, refused) == 2
    assert not refused.exists()
    assert script.run_bank_words(video_dir, unlogged, None, tmp_path / "refused") == 2
    assert not (tmp_path / "refused").exists()
