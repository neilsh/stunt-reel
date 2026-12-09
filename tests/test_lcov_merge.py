"""``lcov_merge.py`` sums the tracefiles of the sharded Rust coverage parts."""

from __future__ import annotations

from typing import TYPE_CHECKING

import cov_summary
import lcov_merge

if TYPE_CHECKING:
    from pathlib import Path

    import pytest


PART_A = """SF:/w/crates/stunt-core/src/lib.rs
FN:1,f
FN:5,g
FNDA:2,f
FNDA:0,g
FNF:2
FNH:1
BRDA:2,0,0,1
BRDA:2,0,1,-
DA:1,2
DA:2,2
DA:5,0
LF:3
LH:2
end_of_record
"""

PART_B = """SF:/w/crates/stunt-core/src/lib.rs
FN:5,g
FNDA:3,g
FNF:1
FNH:1
BRDA:2,0,1,4
DA:5,3
DA:6,3
LF:2
LH:2
end_of_record
SF:/w/crates/stunt-render/src/gpu.rs
FN:1,h
FNDA:0,h
DA:1,0
LF:1
LH:0
end_of_record
"""


def test_merge_sums_hits_and_recounts_totals() -> None:
    merged = lcov_merge.merge([PART_A, PART_B])
    core = merged.split("end_of_record")[0]
    assert "DA:5,3" in core
    assert "DA:6,3" in core
    assert "LF:4\nLH:4" in core
    assert "FNDA:3,g" in core
    assert "FNF:2\nFNH:2" in core
    assert "BRDA:2,0,1,4" in core
    assert "BRF:2\nBRH:2" in core


def test_merged_totals_feed_the_summary_table() -> None:
    groups = cov_summary.lcov_groups(lcov_merge.merge([PART_A, PART_B]))
    assert (groups["crates/stunt-core"].lines_hit, groups["crates/stunt-core"].lines_total) == (
        4,
        4,
    )
    assert (groups["crates/stunt-render"].lines_hit, groups["crates/stunt-render"].lines_total) == (
        0,
        1,
    )


def test_merging_one_file_keeps_its_counts() -> None:
    merged = lcov_merge.merge([PART_A])
    assert "LF:3\nLH:2" in merged
    assert "BRDA:2,0,1,-" in merged


def test_main_writes_the_merge(tmp_path: Path) -> None:
    a, b = tmp_path / "a.info", tmp_path / "b.info"
    a.write_text(PART_A, encoding="utf-8")
    b.write_text(PART_B, encoding="utf-8")
    out = tmp_path / "out" / "lcov.info"
    assert lcov_merge.main([str(out), str(a), str(b)]) == 0
    assert out.read_text(encoding="utf-8") == lcov_merge.merge([PART_A, PART_B])


def test_main_fails_on_a_missing_part(tmp_path: Path) -> None:
    assert lcov_merge.main([str(tmp_path / "lcov.info"), str(tmp_path / "absent.info")]) == 1
    assert lcov_merge.main([str(tmp_path / "lcov.info")]) == 2


def test_malformed_record_names_file_and_line(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    bad = tmp_path / "part.info"
    bad.write_text("SF:/w/a.rs\nDA:1,2\nDA:7,DA:0\nend_of_record\n", encoding="utf-8")
    assert lcov_merge.main([str(tmp_path / "out.info"), str(bad)]) == 1
    err = capsys.readouterr().err
    assert f"{bad}:3: malformed DA record 'DA:7,DA:0'" in err
    assert not (tmp_path / "out.info").exists()
