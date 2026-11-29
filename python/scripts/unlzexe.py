"""Unpack a LZEXE 0.91 executable for `PLAYONE.EXE` analysis.

LZEXE 0.91 is by Fabrice Bellard; the unpacker in ``stunt_reel.unlzexe`` is a minimal Python
implementation written for analysis, not a copy or distribution of LZEXE.

Writes the unpacked load image (no MZ header) to ``out`` and ``out.json`` holding the entry
registers, image size and relocation linear offsets. Reads a proprietary executable from the
local, gitignored ``corpus/stuntisl/``; nothing it produces is committed (see ``AGENTS.md``).

Usage: ``mise run unlzexe -- [<exe> <out>] [--mz]``. With no paths it unpacks the data root's
``corpus/stuntisl/PLAYONE.EXE`` to the data root's ``build/re/playone.img``.

With ``--mz`` the output is instead a complete unpacked MZ executable (header plus image), for
tools such as Ghidra that load MZ files:
``mise run unlzexe -- --mz`` writes ``build/re/playone_unpacked.exe`` in the data root.

An executable whose entry point was moved off the loader, as by the resident stub appended to
``corpus/stuntisl/STUNT.EXE``, unpacks to the program under it. The stub is dropped and its
entry is recorded as ``stub`` in the metadata.

The unpacker itself is ``stunt_reel.unlzexe``; this script is its CLI (ADR 0061).
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

from stunt_reel.dataroot import read_data_file_or_report
from stunt_reel.unlzexe import default_exe, default_output, to_mz, unpack


def main(argv: list[str]) -> int:
    mz = "--mz" in argv
    argv = [a for a in argv if a != "--mz"]
    if len(argv) == 1:
        argv = [argv[0], str(default_exe()), str(default_output(mz))]
    if len(argv) != 3:
        print(__doc__)
        return 2
    # A corpus/... input is read from the data root; any other file reads as it is.
    data = read_data_file_or_report("unlzexe", Path(argv[1]))
    if data is None:
        return 2
    image, meta = unpack(data)
    out = Path(argv[2])
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_bytes(to_mz(image, meta) if mz else image)
    print(f"wrote {out}")
    Path(f"{out}.json").write_text(json.dumps(meta), encoding="utf-8")
    print(len(image), meta["entry"])
    if "stub" in meta:
        print(f"entry {meta['stub']} is a stub ahead of the loader; it is not unpacked")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
