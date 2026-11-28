"""Offline tests for the adversarial challenge's skipped-film and skipped-archive reports."""

from __future__ import annotations

import sys
import types
from pathlib import Path
from typing import Any

lazy import pytest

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
    """A two-slice film whose back-pointer at offset 9 matches the slice before it."""

    def __init__(self, data: bytes, **_options: object) -> None:
        self.data = data
        self._positions = [0, 9]

    def parse_slice(self, idx: int) -> Any:
        if idx >= len(self._positions):
            return None
        return types.SimpleNamespace(start_pos=self._positions[idx])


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
    (films / "good.FLM").write_bytes(b"FILM\x00\x00\x00\x00\x00\x00\x00\x00\x00\x09\x00")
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
