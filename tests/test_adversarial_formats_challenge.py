"""Offline tests for the adversarial challenge's skipped-film and skipped-archive reports."""

from __future__ import annotations

import sys
import types
from pathlib import Path
from typing import Any

import pytest

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import adversarial_formats_challenge  # noqa: E402

# The palette bounds test_area4 checks, as (lo index, lo colour, hi index, hi colour).
PALETTE_BOUNDS = [
    (0, "#000000", 15, "#837373"),
    (16, "#3F0F1B", 31, "#FF9FDF"),
    (32, "#534343", 63, "#F7F7F7"),
    (64, "#3F3723", 95, "#FFDB8B"),
    (96, "#2B271B", 127, "#A79F63"),
    (128, "#000000", 143, "#7387DB"),
    (144, "#73574F", 159, "#BBBFCB"),
    (160, "#536353", 191, "#BBBB67"),
    (192, "#274717", 207, "#97006F"),
    (208, "#134B7B", 239, "#FFFB97"),
    (240, "#00FF00", 255, "#FFFFFF"),
]


class _StubFilmParser:
    """The corpus parser's slice read, cut down: a 3-byte header, then opcodes up to 0xFF.

    0x98 carries no payload and any other opcode one byte; a read past the end
    raises, as the corpus parser's does. Like it, the stub knows no epilogue.
    """

    def __init__(self, data: bytes, **_options: object) -> None:
        self.data = data
        self.pos = 0

    def _take(self, count: int) -> None:
        if self.pos + count > len(self.data):
            raise ValueError(f"Unexpected EOF while reading byte at offset 0x{self.pos:04X}")
        self.pos += count

    def parse_slice(self, _idx: int) -> Any:
        if self.pos >= len(self.data):
            return None
        start = self.pos
        self._take(3)
        while self.pos < len(self.data):
            tag = self.data[self.pos]
            self.pos += 1
            if tag == 0xFF:
                break
            if tag != 0x98:
                self._take(1)
        return types.SimpleNamespace(start_pos=start)


def _header(prev_slice_len: int, tick_duration: int) -> bytes:
    """A 3-byte slice header: the back-pointer and the 50 Hz duration."""
    return prev_slice_len.to_bytes(2, "little") + bytes([tick_duration])


# One slice, then the end-of-film epilogue: its back-pointer and the 0xFF marker.
GOOD_FILM = b"FILM" + _header(0, 10) + b"\x98\xff" + _header(5, 0xFF)
# A slice cut off inside an opcode's payload, with no terminator or epilogue.
TRUNCATED_FILM = b"FILM" + _header(0, 10) + b"\x1a"


def _rgb(hex_color: str) -> tuple[int, int, int]:
    red, green, blue = bytes.fromhex(hex_color[1:])
    return red, green, blue


def _si_pal() -> bytes:
    """A 256-colour palette whose bounds match the documented ones area4 verifies."""
    colors = [(0, 0, 0)] * 256
    for idx_lo, hex_lo, idx_hi, hex_hi in PALETTE_BOUNDS:
        colors[idx_lo] = _rgb(hex_lo)
        colors[idx_hi] = _rgb(hex_hi)
    return b"".join(bytes(color) for color in colors)


def _all_with_8042() -> bytes:
    """A readable .ALL whose 0x8042 chunk is 720 palette bytes (240 colours) behind a 0x02D0 prefix."""
    chunk = b"\xd0\x02" + _si_pal()[:720]
    return b"\x01\x00" + b"\x42\x80" + (8).to_bytes(4, "little") + chunk


def _all_without_8042() -> bytes:
    """A readable .ALL holding one chunk that is not 0x8042."""
    return b"\x01\x00" + b"\x34\x12" + (8).to_bytes(4, "little") + b"\x00" * 8


def _corpus(tmp_path: Path) -> Path:
    """A corpus root with the palette file and the developer source directory area3 adds to sys.path."""
    root = tmp_path / "corpus"
    palette = root / "siarchive" / "SITools" / "SpriteMaker" / "si.pal"
    palette.parent.mkdir(parents=True)
    palette.write_bytes(_si_pal())
    (root / "siarchive" / "Developer" / "SI_FLM_Format" / "Source").mkdir(parents=True)
    return root


class _StubFilmParserModule(types.ModuleType):
    """The corpus module area3 imports, carrying the stub parser for one test."""

    FilmParser = _StubFilmParser


def _use_corpus(monkeypatch: pytest.MonkeyPatch, root: Path) -> None:
    """Point the challenge at *root* and give area3 a stub parser to import."""
    monkeypatch.setitem(sys.modules, "flm_extract", _StubFilmParserModule("flm_extract"))
    monkeypatch.setattr(sys, "path", list(sys.path))
    monkeypatch.setattr(adversarial_formats_challenge, "corpus_root", lambda: root)
    monkeypatch.setattr(
        adversarial_formats_challenge, "require_corpus_or_report", lambda _name: root
    )


def _passing_area1() -> dict[str, Any]:
    return {"bam_passed": True, "fp_passed": True, "doc_anomaly_found": False}


def _passing_area2() -> dict[str, Any]:
    return {"opcode_table_passed": True, "arena_passed": True, "decal_passed": True}


def _passing_area3() -> dict[str, Any]:
    return {
        "total_slices_verified": 1,
        "back_pointer_matches": 1,
        "back_pointer_mismatches": 0,
        "back_pointer_fidelity": 100.0,
        "mismatch_details": [],
        "skipped_films": [],
        "expected_truncations": [],
        "films_parsed": 1,
    }


def _passing_area4() -> dict[str, Any]:
    return {
        "all_files_checked": 1,
        "files_with_8042": 1,
        "prefix_verified": 1,
        "bit_exact_matches": 1,
        "skipped_archives": [],
        "palette_bounds_passed": True,
        "doc_hex_typo": None,
    }


def test_area3_records_a_film_it_cannot_open(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    """One unreadable .FLM among readable ones is named, and the run fails at 100% fidelity."""
    root = _corpus(tmp_path)
    films = root / "siarchive" / "Films" / "FLMOnly"
    films.mkdir(parents=True)
    (films / "good.FLM").write_bytes(GOOD_FILM)
    (films / "bad.FLM").mkdir()
    _use_corpus(monkeypatch, root)
    monkeypatch.setattr(
        adversarial_formats_challenge, "test_area1_bam_and_fixed_point", _passing_area1
    )
    monkeypatch.setattr(
        adversarial_formats_challenge, "test_area2_sod_vm_opcodes_and_geometry", _passing_area2
    )
    monkeypatch.setattr(
        adversarial_formats_challenge, "test_area4_palette_and_lighting", _passing_area4
    )

    assert adversarial_formats_challenge.main() == 1
    output = capsys.readouterr().out
    assert "Skipped Film" in output
    assert "bad.FLM" in output

    findings = adversarial_formats_challenge.test_area3_flm_timeline_and_cuts()

    assert findings["back_pointer_fidelity"] == 100.0
    assert len(findings["skipped_films"]) == 1, findings["skipped_films"]
    skipped_path, error_type, _message = findings["skipped_films"][0]
    assert Path(skipped_path).name == "bad.FLM"
    assert error_type in {"IsADirectoryError", "PermissionError"}


def test_area3_records_a_film_its_parser_cannot_read(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    """A film the corpus parser rejects is named with its type and message, and the run fails."""
    root = _corpus(tmp_path)
    films = root / "siarchive" / "Films" / "FLMOnly"
    films.mkdir(parents=True)
    (films / "good.FLM").write_bytes(GOOD_FILM)
    (films / "truncated.FLM").write_bytes(TRUNCATED_FILM)
    _use_corpus(monkeypatch, root)
    monkeypatch.setattr(
        adversarial_formats_challenge, "test_area1_bam_and_fixed_point", _passing_area1
    )
    monkeypatch.setattr(
        adversarial_formats_challenge, "test_area2_sod_vm_opcodes_and_geometry", _passing_area2
    )
    monkeypatch.setattr(
        adversarial_formats_challenge, "test_area4_palette_and_lighting", _passing_area4
    )

    assert adversarial_formats_challenge.main() == 1
    output = capsys.readouterr().out
    assert "Skipped Film" in output
    assert "ValueError: Unexpected EOF while reading byte at offset 0x0004" in output

    findings = adversarial_formats_challenge.test_area3_flm_timeline_and_cuts()

    assert findings["back_pointer_fidelity"] == 100.0
    assert findings["skipped_films"] == [
        (
            str(films / "truncated.FLM"),
            "ValueError",
            "Unexpected EOF while reading byte at offset 0x0004",
        )
    ]


def _films_only(monkeypatch: pytest.MonkeyPatch, root: Path) -> None:
    """Run area 3 on *root* and pass every other area."""
    _use_corpus(monkeypatch, root)
    for name, result in (
        ("test_area1_bam_and_fixed_point", _passing_area1),
        ("test_area2_sod_vm_opcodes_and_geometry", _passing_area2),
        ("test_area4_palette_and_lighting", _passing_area4),
    ):
        monkeypatch.setattr(adversarial_formats_challenge, name, result)


def _archives_only(monkeypatch: pytest.MonkeyPatch, root: Path) -> None:
    """Run area 4 on *root* and pass every other area."""
    _use_corpus(monkeypatch, root)
    for name, result in (
        ("test_area1_bam_and_fixed_point", _passing_area1),
        ("test_area2_sod_vm_opcodes_and_geometry", _passing_area2),
        ("test_area3_flm_timeline_and_cuts", _passing_area3),
    ):
        monkeypatch.setattr(adversarial_formats_challenge, name, result)


def test_area3_stops_at_the_epilogue_before_its_filler(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    """Bytes after the 0xFF epilogue are filler, not a slice the parser runs out of bytes in."""
    root = _corpus(tmp_path)
    films = root / "siarchive" / "Films" / "FLMOnly"
    films.mkdir(parents=True)
    (films / "padded.FLM").write_bytes(GOOD_FILM + b"\x1a")
    _films_only(monkeypatch, root)

    assert adversarial_formats_challenge.main() == 0
    output = capsys.readouterr().out
    assert "Total Authentic Corpus Slices Analyzed: 1 (1 film parsed, 0 skipped)" in output

    findings = adversarial_formats_challenge.test_area3_flm_timeline_and_cuts()

    assert findings["skipped_films"] == []
    assert findings["total_slices_verified"] == 1


def test_area3_passes_an_expected_truncation(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    """A film in the expected-truncation set is named as one and does not fail the run."""
    root = _corpus(tmp_path)
    films = root / "siarchive" / "Films" / "FLMOnly"
    films.mkdir(parents=True)
    (films / "good.FLM").write_bytes(GOOD_FILM)
    (films / "SR71FLM.FLM").write_bytes(TRUNCATED_FILM)
    _films_only(monkeypatch, root)

    assert adversarial_formats_challenge.main() == 0
    output = capsys.readouterr().out
    assert "Expected truncation: " in output
    assert "SR71FLM.FLM" in output
    assert "Skipped Film" not in output
    assert "(1 film parsed, 1 skipped, 1 of them an expected truncation)" in output

    findings = adversarial_formats_challenge.test_area3_flm_timeline_and_cuts()

    assert findings["skipped_films"] == []
    assert [Path(path).name for path, *_ in findings["expected_truncations"]] == ["SR71FLM.FLM"]


def test_area3_fails_a_film_without_the_magic(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    """A .FLM whose first four bytes are not FILM is named and fails the run."""
    root = _corpus(tmp_path)
    films = root / "siarchive" / "Films" / "FLMOnly"
    films.mkdir(parents=True)
    (films / "good.FLM").write_bytes(GOOD_FILM)
    (films / "nomagic.FLM").write_bytes(b"FIL")
    _films_only(monkeypatch, root)

    assert adversarial_formats_challenge.main() == 1
    output = capsys.readouterr().out
    assert "Skipped Film" in output
    assert "nomagic.FLM" in output
    assert "(1 film parsed, 1 skipped)" in output


@pytest.mark.docs
@pytest.mark.parametrize(
    ("data", "reason"),
    [
        (b"\x01", "1 bytes, shorter than the 2-byte item count"),
        (b"\x02\x00\x42\x80", "4 bytes, shorter than the 14-byte header of 2 items"),
    ],
)
def test_area4_fails_an_archive_shorter_than_its_header(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    data: bytes,
    reason: str,
) -> None:
    """A .ALL too short for its count or its directory is named and fails the run."""
    root = _corpus(tmp_path)
    archives = root / "siarchive" / "Films" / "MultiFLM" / "one"
    archives.mkdir(parents=True)
    (archives / "good.ALL").write_bytes(_all_with_8042())
    (archives / "short.ALL").write_bytes(data)
    _archives_only(monkeypatch, root)

    assert adversarial_formats_challenge.main() == 1
    output = capsys.readouterr().out
    assert "Skipped Archive" in output
    assert f"short.ALL (ShortArchive: {reason})" in output


@pytest.mark.docs
def test_area4_records_an_archive_it_cannot_open(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    """A run where every .ALL is unreadable is reported, not passed by 0 == 0."""
    root = _corpus(tmp_path)
    (root / "siarchive" / "Films" / "MultiFLM" / "one" / "bad.ALL").mkdir(parents=True)
    _use_corpus(monkeypatch, root)
    monkeypatch.setattr(
        adversarial_formats_challenge, "test_area1_bam_and_fixed_point", _passing_area1
    )
    monkeypatch.setattr(
        adversarial_formats_challenge, "test_area2_sod_vm_opcodes_and_geometry", _passing_area2
    )
    monkeypatch.setattr(
        adversarial_formats_challenge, "test_area3_flm_timeline_and_cuts", _passing_area3
    )

    assert adversarial_formats_challenge.main() == 1
    output = capsys.readouterr().out
    assert "Skipped Archive" in output
    assert "bad.ALL" in output

    findings = adversarial_formats_challenge.test_area4_palette_and_lighting()

    assert findings["files_with_8042"] == 0
    assert findings["bit_exact_matches"] == 0
    assert len(findings["skipped_archives"]) == 1, findings["skipped_archives"]
    skipped_path, error_type, _message = findings["skipped_archives"][0]
    assert Path(skipped_path).name == "bad.ALL"
    assert error_type in {"IsADirectoryError", "PermissionError"}
    assert findings["palette_bounds_passed"]


@pytest.mark.docs
def test_area4_fails_a_readable_archive_beside_an_unreadable_one(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    """A readable 0x8042 archive does not pass the run while another .ALL is unreadable."""
    root = _corpus(tmp_path)
    archives = root / "siarchive" / "Films" / "MultiFLM" / "one"
    archives.mkdir(parents=True)
    (archives / "good.ALL").write_bytes(_all_with_8042())
    (archives / "bad.ALL").mkdir()
    _use_corpus(monkeypatch, root)
    monkeypatch.setattr(
        adversarial_formats_challenge, "test_area1_bam_and_fixed_point", _passing_area1
    )
    monkeypatch.setattr(
        adversarial_formats_challenge, "test_area2_sod_vm_opcodes_and_geometry", _passing_area2
    )
    monkeypatch.setattr(
        adversarial_formats_challenge, "test_area3_flm_timeline_and_cuts", _passing_area3
    )

    assert adversarial_formats_challenge.main() == 1
    output = capsys.readouterr().out
    assert "Skipped Archive" in output
    assert "bad.ALL" in output

    findings = adversarial_formats_challenge.test_area4_palette_and_lighting()

    assert findings["files_with_8042"] == 1
    assert findings["bit_exact_matches"] == 1
    assert len(findings["skipped_archives"]) == 1, findings["skipped_archives"]
    assert Path(findings["skipped_archives"][0][0]).name == "bad.ALL"


@pytest.mark.docs
def test_area4_fails_when_no_archive_has_8042(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    """A readable .ALL without chunk 0x8042 fails the run even when nothing was skipped."""
    root = _corpus(tmp_path)
    archives = root / "siarchive" / "Films" / "MultiFLM" / "one"
    archives.mkdir(parents=True)
    (archives / "plain.ALL").write_bytes(_all_without_8042())
    _use_corpus(monkeypatch, root)
    monkeypatch.setattr(
        adversarial_formats_challenge, "test_area1_bam_and_fixed_point", _passing_area1
    )
    monkeypatch.setattr(
        adversarial_formats_challenge, "test_area2_sod_vm_opcodes_and_geometry", _passing_area2
    )
    monkeypatch.setattr(
        adversarial_formats_challenge, "test_area3_flm_timeline_and_cuts", _passing_area3
    )

    assert adversarial_formats_challenge.main() == 1
    output = capsys.readouterr().out
    assert "VERDICT: EMPIRICAL CHALLENGE FAILED" in output
    assert "Skipped Archive" not in output

    findings = adversarial_formats_challenge.test_area4_palette_and_lighting()

    assert findings["files_with_8042"] == 0
    assert findings["bit_exact_matches"] == 0
    assert findings["skipped_archives"] == []
    assert findings["palette_bounds_passed"]
