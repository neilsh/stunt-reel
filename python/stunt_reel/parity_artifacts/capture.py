"""The capture document: a capture directory's ``meta.json`` and its palette files."""

from __future__ import annotations

from dataclasses import dataclass
from typing import TYPE_CHECKING, Any, cast

from stunt_reel.parity_artifacts._fields import (
    CAPTURE_META,
    PALETTE_ENTRIES,
    SCHEMA_VERSION,
    _as_array,
    _as_object,
    _as_unsigned,
    _error,
    _optional_string,
    _optional_unsigned,
    _read_json,
    _write_json,
    _wrong_type,
)
from stunt_reel.parity_artifacts.render import FilmId, Geometry, _film_fields

if TYPE_CHECKING:
    from collections.abc import Mapping, Sequence
    from pathlib import Path


#: Width of the Mode 13h raster a capture without a width was made at.
CAPTURE_WIDTH = 320
#: Height of the Mode 13h raster a capture without a height was made at.
CAPTURE_HEIGHT = 200
#: Zero-padding of a capture ordinal in its default raster file names.
CAPTURE_ORDINAL_WIDTH = 4
#: The one subdirectory of a capture a frame or palette file name may point into (ADR 0024).
CAPTURE_FRAMES_DIR = "frames"


def render_tick(film_tick: int, slot_clock: int | None, slot_ticks: int | None) -> int:
    """The render-store tick ADR 0057 pairs a non-stale frame with, as ``stunt_parity::render_tick``.

    ``slot_clock - slot_ticks + 1``, or *film_tick* without both words or with a ticks word above
    the clock.
    """
    if slot_clock is None or slot_ticks is None or slot_ticks > slot_clock:
        return film_tick
    return slot_clock - slot_ticks + 1


def bank_span(
    slot_clock: int | None,
    slot_ticks: int | None,
    prev_slot_clock: int | None,
    prev_slot_ticks: int | None,
) -> int:
    """The film ticks back word ``0x12`` takes var 10's change over, as ``stunt_parity::bank_span``.

    1 when the page's slot pass ran two or more passes after the previous frame's words or the
    words went back; 0 when any word is missing, the ticks word exceeds the clock, the words repeat
    the previous frame's, or the page's pass is the one after the previous frame's.
    """
    if slot_clock is None or slot_ticks is None or prev_slot_clock is None:
        return 0
    if prev_slot_ticks is None or slot_ticks > slot_clock:
        return 0
    stale = stale_read(slot_clock, slot_ticks, prev_slot_clock, prev_slot_ticks)
    return int(not stale and slot_clock - slot_ticks != prev_slot_clock)


def stale_read(
    slot_clock: int | None,
    slot_ticks: int | None,
    prev_slot_clock: int | None,
    prev_slot_ticks: int | None,
) -> bool:
    """Whether a page's slot words repeat the previous emulated frame's, as ``stunt_parity::stale_read``.

    False when any word is missing or the ticks word exceeds the clock.
    """
    if slot_clock is None or slot_ticks is None or slot_ticks > slot_clock:
        return False
    return (prev_slot_clock, prev_slot_ticks) == (slot_clock, slot_ticks)


@dataclass(frozen=True)
class CapturedFrame:
    """One captured frame's place in a capture directory."""

    ordinal: int
    film_tick: int
    frame_file: str
    palette_file: str
    #: The slot pass's clock and the ticks word read as the page was kept; ``None`` for a
    #: capture made before the harness logged them.
    slot_clock: int | None = None
    slot_ticks: int | None = None
    #: The slot words read at the emulated frame before the kept one; ``None`` for a capture
    #: made before the harness logged them.
    prev_slot_clock: int | None = None
    prev_slot_ticks: int | None = None
    #: Angle-bank word 0x12 at the kept page's emulated frame and the one before, from the film's
    #: video log; ``None`` for a capture made before it was logged.
    bank_word_12: int | None = None
    prev_bank_word_12: int | None = None

    @property
    def render_tick(self) -> int:
        """The render-store tick this page is scored against, as ``CapturedFrame::render_tick``.

        The page shows the state at ``slot_clock - slot_ticks`` (the slot pass before the one the
        words name), which the store keys one above; a :func:`stale_read` shows ``slot_clock``,
        so takes ``slot_clock + 1``; without both words, or with a ticks word above the clock, it
        is the tag.
        """
        if self.slot_clock is not None and stale_read(
            self.slot_clock, self.slot_ticks, self.prev_slot_clock, self.prev_slot_ticks
        ):
            # A u32 clock cannot add its one in Rust, which keeps the tag.
            return self.slot_clock + 1 if self.slot_clock < 2**32 - 1 else self.film_tick
        return render_tick(self.film_tick, self.slot_clock, self.slot_ticks)

    @property
    def bank_span(self) -> int:
        """The bank span :attr:`render_tick` is drawn at for this page: :func:`bank_span`."""
        return bank_span(
            self.slot_clock, self.slot_ticks, self.prev_slot_clock, self.prev_slot_ticks
        )


@dataclass(frozen=True)
class CaptureSet:
    """Document written by the capture harness as ``meta.json``.

    A capture without ``schema_version`` reads as the current version, so a
    legacy document and a new one are the same value here.
    """

    schema_version: int
    film: FilmId
    geometry: Geometry
    frames: tuple[CapturedFrame, ...]

    def validate(self, path: Path | None = None) -> None:
        """Check the schema version, geometry and frame identity."""
        if self.schema_version != SCHEMA_VERSION:
            raise _error(
                "unsupported_version",
                f"unsupported schema version {self.schema_version}; expected {SCHEMA_VERSION}",
                path,
            )
        self.geometry.validate(path)
        if self.geometry.viewport_rows is not None:
            # meta.json has no viewport field: a capture is the whole screen.
            raise _error("geometry", "invalid geometry: a capture has no viewport_rows", path)
        for frame in self.frames:
            if not frame.frame_file or not frame.palette_file:
                raise _error(
                    "frame",
                    f"frame {frame.ordinal}: frame_file and palette_file are required",
                    path,
                )
            for field_name, name in (
                ("frame_file", frame.frame_file),
                ("palette_file", frame.palette_file),
            ):
                leaf = name.removeprefix(f"{CAPTURE_FRAMES_DIR}/")
                if not leaf or "/" in leaf or "\\" in name:
                    raise _error(
                        "frame",
                        f"frame {frame.ordinal}: {field_name} must be a basename, "
                        f"optionally under {CAPTURE_FRAMES_DIR}/",
                        path,
                    )


def _capture_palette_object(document: Any, path: Path | None) -> tuple[tuple[int, int, int], ...]:
    entries = _as_array(document, path, "the palette")
    if len(entries) != PALETTE_ENTRIES:
        raise _wrong_type(path, "the palette", f"{PALETTE_ENTRIES} RGB triples, got {len(entries)}")
    palette: list[tuple[int, int, int]] = []
    for index, value in enumerate(entries):
        entry = _as_array(value, path, f"[{index}]")
        if len(entry) < 3:
            raise _wrong_type(path, f"[{index}]", "at least 3 channel values")
        palette.append(
            (
                _as_unsigned(entry[0], path, f"[{index}][0]", 0xFF),
                _as_unsigned(entry[1], path, f"[{index}][1]", 0xFF),
                _as_unsigned(entry[2], path, f"[{index}][2]", 0xFF),
            )
        )
    return tuple(palette)


#: Top-level fields the capture document owns; a diagnostic may not overwrite one.
_CAPTURE_FIELDS = frozenset(
    {
        "schema_version",
        "film",
        "flm_bytes",
        "flm_sha256",
        "all_sha256",
        "frames",
        "width",
        "height",
    }
)
#: Per-frame fields the capture document owns; a diagnostic may not overwrite one.
_CAPTURE_FRAME_FIELDS = frozenset(
    {
        "ordinal",
        "film_tick",
        "frame_file",
        "palette_file",
        "slot_clock",
        "slot_ticks",
        "prev_slot_clock",
        "prev_slot_ticks",
        "bank_word_12",
        "prev_bank_word_12",
    }
)


def _captured_frame_object(
    value: Any, path: Path | None, field_name: str, ordinal: int
) -> CapturedFrame:
    """One frame entry, defaulting the ordinal's file names when the legacy document omits them."""
    frame = _as_object(value, path, field_name)
    film_tick = _as_unsigned(frame.get("film_tick"), path, f"{field_name}.film_tick", 0xFFFFFFFF)
    frame_file = _optional_string(frame.get("frame_file"), path, f"{field_name}.frame_file")
    palette_file = _optional_string(frame.get("palette_file"), path, f"{field_name}.palette_file")
    default_frame = f"tick_{ordinal:0{CAPTURE_ORDINAL_WIDTH}d}.idx"
    default_palette = f"palettes_{ordinal:0{CAPTURE_ORDINAL_WIDTH}d}.json"
    return CapturedFrame(
        ordinal=ordinal,
        film_tick=film_tick,
        frame_file=default_frame if frame_file is None else frame_file,
        palette_file=default_palette if palette_file is None else palette_file,
        slot_clock=_optional_unsigned(frame.get("slot_clock"), path, f"{field_name}.slot_clock"),
        slot_ticks=_optional_unsigned(frame.get("slot_ticks"), path, f"{field_name}.slot_ticks"),
        prev_slot_clock=_optional_unsigned(
            frame.get("prev_slot_clock"), path, f"{field_name}.prev_slot_clock"
        ),
        prev_slot_ticks=_optional_unsigned(
            frame.get("prev_slot_ticks"), path, f"{field_name}.prev_slot_ticks"
        ),
        bank_word_12=_optional_unsigned(
            frame.get("bank_word_12"), path, f"{field_name}.bank_word_12", 0xFFFF
        ),
        prev_bank_word_12=_optional_unsigned(
            frame.get("prev_bank_word_12"), path, f"{field_name}.prev_bank_word_12", 0xFFFF
        ),
    )


def _capture_object(document: Mapping[str, Any], path: Path | None) -> CaptureSet:
    """A capture set from the flat ``meta.json`` shape, applying the legacy defaults."""
    frames = _as_array(document.get("frames"), path, "frames")
    version = document.get("schema_version")
    return CaptureSet(
        schema_version=(
            SCHEMA_VERSION
            if version is None
            else _as_unsigned(version, path, "schema_version", 0xFFFFFFFF)
        ),
        film=_film_fields(document, path),
        geometry=Geometry(
            width=_as_unsigned(document.get("width", CAPTURE_WIDTH), path, "width", 0xFFFFFFFF),
            height=_as_unsigned(document.get("height", CAPTURE_HEIGHT), path, "height", 0xFFFFFFFF),
            viewport_rows=None,
        ),
        frames=tuple(
            _captured_frame_object(value, path, f"frames[{index}]", index + 1)
            for index, value in enumerate(frames)
        ),
    )


def _frame_document(frame: CapturedFrame) -> dict[str, Any]:
    """One frame entry; the clock words are written only when the harness read them."""
    entry: dict[str, Any] = {
        "ordinal": frame.ordinal,
        "film_tick": frame.film_tick,
        "frame_file": frame.frame_file,
        "palette_file": frame.palette_file,
    }
    if frame.slot_clock is not None:
        entry["slot_clock"] = frame.slot_clock
    if frame.slot_ticks is not None:
        entry["slot_ticks"] = frame.slot_ticks
    if frame.prev_slot_clock is not None:
        entry["prev_slot_clock"] = frame.prev_slot_clock
    if frame.prev_slot_ticks is not None:
        entry["prev_slot_ticks"] = frame.prev_slot_ticks
    if frame.bank_word_12 is not None:
        entry["bank_word_12"] = frame.bank_word_12
    if frame.prev_bank_word_12 is not None:
        entry["prev_bank_word_12"] = frame.prev_bank_word_12
    return entry


def _capture_document(capture: CaptureSet) -> dict[str, Any]:
    """The port's capture document, in the flat shape every capture already has."""
    document: dict[str, Any] = {"schema_version": capture.schema_version}
    if capture.film.name is not None:
        document["film"] = capture.film.name
    if capture.film.flm_bytes is not None:
        document["flm_bytes"] = capture.film.flm_bytes
    if capture.film.flm_sha256 is not None:
        document["flm_sha256"] = capture.film.flm_sha256
    if capture.film.all_sha256 is not None:
        document["all_sha256"] = capture.film.all_sha256
    document["frames"] = [_frame_document(frame) for frame in capture.frames]
    document["width"] = capture.geometry.width
    document["height"] = capture.geometry.height
    return document


def _merge_diagnostics(
    document: dict[str, Any],
    diagnostics: Mapping[str, Any] | None,
    owned: frozenset[str],
    path: Path | None,
    *,
    where: str | None = None,
) -> None:
    """Add evidence keys after the port document, refusing to shadow a port field."""
    if diagnostics is None:
        return
    for key, value in diagnostics.items():
        if key in owned:
            prefix = f"{where}." if where is not None else ""
            raise _error(
                "conflict",
                f"diagnostic {prefix}{key} would overwrite a capture document field",
                path,
            )
        document[key] = value


def read_capture(directory: Path) -> CaptureSet:
    """Read and validate a capture directory's ``meta.json``.

    A document without ``schema_version`` reads as the current version, and a
    frame without an ordinal or file names takes the capture-order defaults.
    """
    path = directory / CAPTURE_META
    capture = _capture_object(_as_object(_read_json(path), path, "the capture metadata"), path)
    capture.validate(path)
    return capture


def write_capture(
    directory: Path,
    capture: CaptureSet,
    *,
    diagnostics: Mapping[str, Any] | None = None,
    frame_diagnostics: Sequence[Mapping[str, Any]] | None = None,
) -> dict[str, Any]:
    """Validate and write a capture directory's ``meta.json``, returning the document.

    The port document is written first and through a temporary file and rename, so
    readers never see half a capture. ``diagnostics`` and ``frame_diagnostics``
    then add the harness's evidence keys; a diagnostic may not overwrite a field
    the port owns.
    """
    path = directory / CAPTURE_META
    capture.validate(path)
    document = _capture_document(capture)
    _merge_diagnostics(document, diagnostics, _CAPTURE_FIELDS, path)
    if frame_diagnostics is not None:
        frames = cast("list[dict[str, Any]]", document["frames"])
        if len(frame_diagnostics) != len(frames):
            raise _wrong_type(
                path,
                "frame_diagnostics",
                f"an array of {len(frames)} objects",
            )
        for index, (frame, extra) in enumerate(zip(frames, frame_diagnostics, strict=True)):
            _merge_diagnostics(
                frame,
                extra,
                _CAPTURE_FRAME_FIELDS,
                path,
                where=f"frames[{index}]",
            )
    _write_json(path, document)
    return document


def set_previous_slot_words(directory: Path, words: Mapping[int, tuple[int, int]]) -> None:
    """Set ``prev_slot_clock`` and ``prev_slot_ticks`` on each frame of *directory*'s ``meta.json``
    whose ordinal *words* names, keeping every other key, and write it back."""
    _set_frame_words(directory, words, ("prev_slot_clock", "prev_slot_ticks"))


def set_bank_words(directory: Path, words: Mapping[int, tuple[int, int]]) -> None:
    """Set ``bank_word_12`` and ``prev_bank_word_12`` on each frame of *directory*'s ``meta.json``
    whose ordinal *words* names, keeping every other key, and write it back."""
    _set_frame_words(directory, words, ("bank_word_12", "prev_bank_word_12"))


def _set_frame_words(
    directory: Path, words: Mapping[int, tuple[int, int]], names: tuple[str, str]
) -> None:
    path = directory / CAPTURE_META
    document = _as_object(_read_json(path), path, "the capture metadata")
    frames = _as_array(document.get("frames"), path, "frames")
    known = set(range(1, len(frames) + 1))
    absent = sorted(ordinal for ordinal in words if ordinal not in known)
    if absent:
        raise _error("frame", f"frame {absent[0]}: the capture has no such frame", path)
    for ordinal, (first, second) in words.items():
        frame = _as_object(frames[ordinal - 1], path, f"frames[{ordinal - 1}]")
        frame[names[0]], frame[names[1]] = first, second
    _capture_object(document, path).validate(path)
    _write_json(path, document)


def read_capture_palette(path: Path) -> tuple[tuple[int, int, int], ...]:
    """The 256 RGB triples of a capture's ``palettes_%04d.json``."""
    return _capture_palette_object(_read_json(path), path)
