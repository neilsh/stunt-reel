"""The TYPESET flip sweep's variant generation and dump diff, on a synthetic set."""

from __future__ import annotations

import re
import subprocess
lazy from pathlib import Path

import pytest
import typeset_flip as tf


def _set(slots: list[int]) -> bytes:
    """A synthetic set: zero header, no events, one zero record per slot."""
    records = b"".join(bytes([s, 0]) + bytes(tf.PROP_SIZE - 2) for s in slots)
    return bytes(tf.HEADER) + records


def _editor(data: bytes, slots: list[int]) -> tf.PropEdit:
    """A stand-in for ``stuntreel set edit --prop`` on a set built by :func:`_set`."""

    def edit(spec: str) -> bytes:
        m = re.fullmatch(r"(\d+)\.(byte|bit)\[(0x[0-9A-F]+)(?::(\d))?\]=(\w+)", spec)
        assert m, spec
        slot, kind, off, bit, value = m.groups()
        at = tf.HEADER + tf.PROP_SIZE * slots.index(int(slot)) + int(off, 0)
        out = bytearray(data)
        if kind == "byte":
            out[at] = int(value, 0)
        else:
            out[at] = out[at] & ~(1 << int(bit)) | int(value) << int(bit)
        return bytes(out)

    return edit


def _mirroring_editor(data: bytes, slots: list[int]) -> tf.PropEdit:
    """:func:`_editor`, plus the ``+0x02``-``+0x03`` mirror into the previous consecutive slot."""
    inner = _editor(data, slots)

    def edit(spec: str) -> bytes:
        out = bytearray(inner(spec))
        for i in range(1, len(slots)):
            if slots[i] == slots[i - 1] + 1:
                own = tf.HEADER + tf.PROP_SIZE * i
                prev = own - tf.PROP_SIZE
                out[prev + 0x3E : prev + 0x40] = out[own + 0x02 : own + 0x04]
        return bytes(out)

    return edit


def test_variants_record_the_own_byte_when_the_flag_is_mirrored() -> None:
    data = _set([0, 1])
    vs = tf.variants(data, _mirroring_editor(data, [0, 1]), [1], [], [(0x02, 0), (0x03, 1)])
    assert [(v.slot, v.offset, v.old, v.new) for v in vs] == [(1, 0x02, 0, 1), (1, 0x03, 0, 2)]
    assert vs[0].data[tf.HEADER + tf.PROP_SIZE + 0x02] == 1
    assert vs[0].data[tf.HEADER + 0x3E] == 1


def test_variants_refuse_an_edit_changing_unrelated_bytes() -> None:
    data = _set([0])

    def edit(_spec: str) -> bytes:
        out = bytearray(data)
        out[tf.HEADER + 0x18] ^= 1
        out[tf.HEADER + 0x30] ^= 1
        return bytes(out)

    with pytest.raises(ValueError, match="changed 2 bytes"):
        tf.variants(data, edit, [0], [0x18], [])


def test_parse_offsets_and_bits() -> None:
    assert tf.parse_offsets("0x18,0x22-0x24") == [0x18, 0x22, 0x23, 0x24]
    assert tf.parse_bits("0x02:0,0x34:7") == [(0x02, 0), (0x34, 7)]
    assert tf.parse_bits("") == []


@pytest.mark.parametrize("spec", ["0x40", "0x18-0x40"], ids=["past", "range-past"])
def test_parse_offsets_refuses_a_byte_outside_the_record(spec: str) -> None:
    with pytest.raises(ValueError, match="64-byte"):
        tf.parse_offsets(spec)


@pytest.mark.parametrize(
    ("spec", "message"),
    [("0x02:8", "bit 8"), ("0x40:0", "offset 0x40")],
    ids=["bit-past-seven", "offset-past-the-record"],
)
def test_parse_bits_refuses_a_bit_or_offset_outside_the_record(spec: str, message: str) -> None:
    with pytest.raises(ValueError, match=message):
        tf.parse_bits(spec)


def test_variants_flip_each_bit_and_fill_once() -> None:
    data = _set([0, 3])
    vs = tf.variants(data, _editor(data, [0, 3]), [3], [0x18], [(0x18, 0), (0x34, 7)])
    # Eight bit flips and 0xFF; the 0x00 fill equals the old byte, and 0x18:0 repeats a flip.
    assert [v.new for v in vs] == [1, 2, 4, 8, 16, 32, 64, 128, 0xFF, 0x80]
    assert [v.old for v in vs] == [0] * len(vs)
    at = tf.HEADER + tf.PROP_SIZE + 0x18
    first = vs[0]
    assert first.data[at] == 1
    assert sum(a != b for a, b in zip(first.data, data, strict=True)) == 1
    assert len({v.name for v in vs}) == len(vs)
    assert all(len(v.name) <= 8 for v in vs)


def test_variants_flip_a_set_bit_to_zero() -> None:
    data = bytearray(_set([0]))
    data[tf.HEADER + 0x18] = 0x01
    vs = tf.variants(bytes(data), _editor(bytes(data), [0]), [0], [], [(0x18, 0)])
    assert [(v.old, v.new) for v in vs] == [(0x01, 0x00)]


def test_header_variants_flip_header_bytes_as_slot_minus_one() -> None:
    data = _set([0])
    vs = tf.header_variants(data, tf.parse_offsets("0x2E", tf.HEADER))
    assert [v.new for v in vs] == [1, 2, 4, 8, 16, 32, 64, 128, 0xFF]
    assert {v.slot for v in vs} == {-1}
    assert all(v.data[0x2E] == v.new for v in vs)
    with pytest.raises(ValueError, match="84-byte"):
        tf.parse_offsets("0x54", tf.HEADER)


def test_dump_diff_ignores_print_header_and_names_section() -> None:
    base = "File Name :BASE.SET\nPrinted at :Mon\n\nProp #1\nRoll :0\tRoll Anim :0\nProp #2\nX :1\n"
    same = (
        "File Name :V0000.SET\nPrinted at :Tue\n\nProp #1\nRoll :0\tRoll Anim :0\nProp #2\nX :1\n"
    )
    other = (
        "File Name :V0001.SET\nPrinted at :Tue\n\nProp #1\nRoll :0\tRoll Anim :18\nProp #2\nX :1\n"
    )
    assert tf.dump_diff(base, same) == []
    assert tf.dump_diff(base, other) == [
        "Prop #1: - Roll :0\tRoll Anim :0",
        "Prop #1: + Roll :0\tRoll Anim :18",
    ]


def test_summarize_names_changed_values_or_layout() -> None:
    assert tf.summarize([]) == "none"
    pair = ["Prop #1: - Roll :0\tRoll Anim :0", "Prop #1: + Roll :0\tRoll Anim :18"]
    assert tf.summarize(pair) == "Roll Anim: 0->18"
    assert tf.summarize(["Prop #1: - Speed :0\tAcceleration :0"]) == "layout"


def _main(tmp_path: Path, monkeypatch: pytest.MonkeyPatch, fake: object, *extra: str) -> int:
    set_path, exe = tmp_path / "S.SET", tmp_path / "TYPESET.EXE"
    data = _set([0])
    set_path.write_bytes(data)
    exe.write_bytes(b"MZ")
    monkeypatch.setattr(tf, "run_typeset", fake)
    monkeypatch.setattr(tf, "stuntreel_set", lambda _path: ([0], _editor(data, [0])))
    argv = ["--set", str(set_path), "--typeset", str(exe), "--out", str(tmp_path / "out")]
    return tf.main([*argv, "--slots", "0", "--offsets", "0x18", "--bits", "", *extra])


def test_main_reports_missing_dump_apart_from_changes_and_fails(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    def fake(stage: Path, names: list[str], _timeout: float) -> None:
        (stage / "BASE.TXT").write_text("Prop #1\nX :0\n")
        (stage / "V0000.TXT").write_text("Prop #1\nX :1\n")
        for n in names[3:]:  # V0001 prints no dump
            (stage / f"{n}.TXT").write_text("Prop #1\nX :0\n")

    assert _main(tmp_path, monkeypatch, fake) == 1
    assert "1 with a printed change, 1 with no dump" in capsys.readouterr().out
    rows = (tmp_path / "out/report.csv").read_text().splitlines()
    assert rows[1:3] == ["0,0x18,0x00,0x01,X: 0->1", "0,0x18,0x00,0x02,no dump"]


def test_main_reports_missing_base_dump(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    def fake(*_: object) -> None:
        pass

    assert _main(tmp_path, monkeypatch, fake) == 1
    assert "TYPESET printed no base dump" in capsys.readouterr().err


def test_main_preserves_input_inside_stage(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    source = tmp_path / "out/stage/TYPESET.EXE"
    source.parent.mkdir(parents=True)
    source.write_bytes(b"MZ")

    assert _main(tmp_path, monkeypatch, None, "--typeset", str(source)) == 2
    assert "input is inside the staging directory" in capsys.readouterr().err
    assert source.read_bytes() == b"MZ"


def test_main_passes_when_every_variant_prints(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    (tmp_path / "out/stage/old").mkdir(parents=True)  # a stale subdirectory is cleared

    def fake(stage: Path, names: list[str], _timeout: float) -> None:
        for n in names:
            (stage / f"{n}.TXT").write_text("Prop #1\nX :0\n")

    assert _main(tmp_path, monkeypatch, fake) == 0
    assert not (tmp_path / "out/stage/old").exists()


@pytest.mark.parametrize(
    ("error", "message"),
    [
        (subprocess.CalledProcessError(3, "dosbox-x"), "DOSBox-X exited 3"),
        (subprocess.TimeoutExpired("dosbox-x", 5), "did not exit within 5 s"),
    ],
)
def test_main_reports_dosbox_failure(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    error: Exception,
    message: str,
) -> None:
    def fake(*_: object) -> None:
        raise error

    assert _main(tmp_path, monkeypatch, fake, "--timeout", "5") == 1
    assert message in capsys.readouterr().err


def test_main_rejects_unstored_slot(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    assert _main(tmp_path, monkeypatch, None, "--slots", "5") == 2
    assert "not stored" in capsys.readouterr().err


@pytest.mark.parametrize(
    ("flag", "value", "message"),
    [("--offsets", "0x40", "offset 0x40"), ("--bits", "0x02:8", "bit 8")],
    ids=["offset", "bit"],
)
def test_main_rejects_a_flip_outside_the_record(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    flag: str,
    value: str,
    message: str,
) -> None:
    assert _main(tmp_path, monkeypatch, None, flag, value) == 2
    assert message in capsys.readouterr().err
    assert not (tmp_path / "out").exists()
