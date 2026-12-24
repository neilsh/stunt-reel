"""Print event-record variants of DUCK.SET with the retail TYPESET.EXE and show each one's event block.

Run from the repository root after `mise run dosbox-x-build`:
`mise exec -- uv run python work/2026-12/1608_set-event-fields/typeset_events.py`.
Each variant edits the first event record (file offset 0x54); slot 2 is THEN slot index 2.
"""

from __future__ import annotations

import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO / "python/scripts"))

from stunt_reel.dataroot import corpus_root  # noqa: E402
from typeset_flip import run_typeset  # noqa: E402

EVENT = 0x54
SLOT2 = EVENT + 11 + 7 * 2

VARIANTS: dict[str, dict[int, bytes]] = {
    "BASE": {},
    "IF3_80": {EVENT + 3: b"\x80"},
    "IF3_01": {EVENT + 3: b"\x01"},
    "IF4_01": {EVENT + 4: b"\x01"},
    "IF12_0100": {EVENT + 1: b"\x00\x01"},
    "AND_SPD": {EVENT + 5: b"\x07\x00\x40"},
    "AND_EVT": {EVENT + 5: b"\x03\x05\x00"},
    "C_ZOOM": {SLOT2: bytes.fromhex("06 00 10 00 40 00 00")},
    "C_RANIM": {SLOT2: bytes.fromhex("06 00 07 00 40 00 00")},
    "C_PANIM": {SLOT2: bytes.fromhex("06 00 08 00 40 00 00")},
    "C_YANIM": {SLOT2: bytes.fromhex("06 00 09 00 40 00 00")},
    "C_HPANIM": {SLOT2: bytes.fromhex("06 00 0c 00 40 00 00")},
    "C_WE": {SLOT2: bytes.fromhex("06 00 01 00 80 4d fc")},
    "C_WELO": {SLOT2: bytes.fromhex("06 00 01 00 80 00 00")},
    "C_ALT": {SLOT2: bytes.fromhex("06 00 02 00 80 4d fc")},
    "C_ROLLHI": {SLOT2: bytes.fromhex("06 00 04 00 40 12 34")},
    "C_METH7": {SLOT2: bytes.fromhex("06 00 12 07 00 00 00")},
    "C_WATCH": {SLOT2: bytes.fromhex("06 00 11 05 00 00 00")},
    "C_MOBJ": {SLOT2: bytes.fromhex("06 00 13 05 00 00 00")},
    "C_VIS": {SLOT2: bytes.fromhex("06 00 14 02 00 00 00")},
    "C_DIST": {SLOT2: bytes.fromhex("06 00 17 00 40 00 00")},
    "C_SPEED": {SLOT2: bytes.fromhex("06 00 0e 00 40 00 00")},
    "SOUND": {SLOT2: bytes.fromhex("02 00 00 03 00 9c 02")},
    "FIN12": {SLOT2: bytes.fromhex("05 00 00 0c 00 00 00")},
    "TIME0": {SLOT2: bytes.fromhex("04 00 00 00 00 00 00")},
    "TIME8000": {SLOT2: bytes.fromhex("04 00 00 00 80 00 00")},
    "TGT_M1": {SLOT2: bytes.fromhex("0c ff 00 00 00 00 00")},
    "TGT_M2": {SLOT2: bytes.fromhex("0c fe 00 00 00 00 00")},
}


def event_block(text: str) -> str:
    """The lines from the first `Event#` line to the first prop line."""
    lines = text.splitlines()
    start = next(i for i, line in enumerate(lines) if line.startswith("Event#"))
    end = next((i for i in range(start + 1, len(lines)) if lines[i].startswith(("Event#", "Prop #"))), len(lines))
    return "\n".join(lines[start:end])


def main() -> int:
    """Stage the variants, print them in one DOSBox-X session, and echo each event block."""
    base = (corpus_root() / "stuntisl/SETS/DUCK.SET").read_bytes()
    stage = REPO / "build/typeset-events/stage"
    stage.mkdir(parents=True, exist_ok=True)
    (stage / "TYPESET.EXE").write_bytes((corpus_root() / "stuntisl/TYPESET.EXE").read_bytes())
    for name, edits in VARIANTS.items():
        data = bytearray(base)
        for at, value in edits.items():
            data[at : at + len(value)] = value
        (stage / f"{name[:8]}.SET").write_bytes(bytes(data))
    run_typeset(stage, [n[:8] for n in VARIANTS], 600.0)
    for name in VARIANTS:
        text = (stage / f"{name[:8]}.TXT").read_text(encoding="latin-1")
        print(f"== {name}\n{event_block(text)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
