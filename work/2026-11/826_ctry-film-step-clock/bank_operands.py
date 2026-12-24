"""One-off for #826: which bank word each bank-reading display-list opcode picks in an archive.

Usage: python bank_operands.py ARCHIVE.ALL [ARCHIVE.ALL ...]

A raw scan at every byte offset (so a superset of the real instances: a word pair that only looks
like an opcode is counted too) for the seven opcodes whose handlers read the angle bank
(``work:0x810E + operand``): ``OP_BVLT``, ``OP_BVGT``, ``OP_ROTZ``, ``OP_ROTX``, ``OP_ROTY`` and
``OP_SCALEIT`` pick the word by their first operand, ``OP_ANIMATE`` by its third. Prints each
archive's SHA-256 and, per opcode, the count of each selecting operand among the bank words
``0x10``..``0x1A``, and how many candidates name word ``0x10``.
"""

from __future__ import annotations

import hashlib
import struct
import sys
from collections import Counter
from pathlib import Path

# opcode word -> (name, byte offset of the operand that picks the bank word)
OPS = {
    0x02F4: ("BVLT", 2),
    0x02FD: ("BVGT", 2),
    0x02EB: ("ROTZ", 2),
    0x02E2: ("ROTX", 2),
    0x01DD: ("ROTY", 2),
    0x0321: ("SCALEIT", 2),
    0x01F8: ("ANIMATE", 6),
}
BANK = range(0x10, 0x1B, 2)


def main() -> int:
    for arg in sys.argv[1:]:
        raw = Path(arg).read_bytes()
        print(f"{Path(arg).parent.name}/{Path(arg).name}: sha256 {hashlib.sha256(raw).hexdigest()}")
        tally: Counter[tuple[str, int]] = Counter()
        for at in range(len(raw) - 8):
            op = struct.unpack_from("<H", raw, at)[0]
            if op in OPS:
                name, off = OPS[op]
                tally[name, struct.unpack_from("<H", raw, at + off)[0]] += 1
        for name, _ in OPS.values():
            words = {f"0x{w:02X}": n for (o, w), n in sorted(tally.items()) if o == name and w in BANK}
            print(f"  {name:8s} bank operands {words or 'none'}")
        print(f"  candidates naming word 0x10: {sum(n for (_, w), n in tally.items() if w == 0x10)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
