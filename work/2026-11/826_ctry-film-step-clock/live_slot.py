"""One-off for #826: does the slot pass's clock word hold the film step's reading of the clock?

Usage: python live_slot.py RUN.jsonl [RUN.jsonl ...]

Reads `mise run debug-x -- --plan tools/dosbox-x/plans/slot-clock.toml` runs. A drawn frame is a
`step` hit (the clock at 0x3A88, the film step's read, with BX = 0x4888) followed by its `slot` hit
at 0x4A1A (after the slot pass: `DS:0x489A`, `DS:0x22DC` and the clock). Prints, per run, how often
`0x489A` equals the film step's reading, `0x22DC` equals the step's reading less the previous
frame's, and the clock moved between the two hits, with each run's SHA-256. The step can loop
back to 0x3A88 within one frame; ``step`` is its last reading there, ``first`` its first.
"""

from __future__ import annotations

import hashlib
import json
import sys
from collections import Counter
from pathlib import Path


def word(hexstr: str) -> int:
    return int.from_bytes(bytes.fromhex(hexstr)[:2], "little")


def frames(path: Path) -> list[dict]:
    out: list[dict] = []
    cur: dict | None = None
    for line in path.read_text(encoding="utf-8").splitlines():
        r = json.loads(line)
        if r.get("type") != "hit":
            continue
        if r["probe"] == "step":
            if r["regs"]["bx"] != 0x4888:
                continue
            clock = word(r["mem"]["mem:DS:0x4896:2"])
            if cur is not None and "slot" not in cur:  # the step's loop back to 0x3A88
                cur["step"] = clock
                cur["reads"] += 1
                continue
            cur = {"first": clock, "step": clock, "reads": 1}
            out.append(cur)
        elif r["probe"] == "slot" and cur is not None and "slot" not in cur:
            m = r["mem"]
            cur["slot"] = word(m["mem:DS:0x489A:2"])
            cur["ticks"] = word(m["mem:DS:0x22DC:2"])
            cur["clock"] = word(m["mem:DS:0x4896:2"])
    return [f for f in out if "slot" in f]


def main() -> int:
    for arg in sys.argv[1:]:
        path = Path(arg)
        fs = frames(path)
        sha = hashlib.sha256(path.read_bytes()).hexdigest()
        print(f"{path.parent.parent.name}: {path.name} sha256 {sha}")
        print(f"  {len(fs)} frames, step ticks {fs[0]['step']}..{fs[-1]['step']}")
        print(f"  0x489A - step reading: {dict(sorted(Counter(f['slot'] - f['step'] for f in fs).items()))}")
        ok = Counter(b["ticks"] == b["slot"] - a["slot"] for a, b in zip(fs, fs[1:]))
        print(f"  0x22DC = 0x489A less the previous frame's: {ok[True]} of {sum(ok.values())}")
        ok2 = Counter(b["slot"] - b["ticks"] == a["step"] for a, b in zip(fs, fs[1:]))
        print(f"  0x489A - 0x22DC = the previous frame's step reading: {ok2[True]} of {sum(ok2.values())}")
        print(f"  clock at 0x4A1A - step reading: {dict(sorted(Counter(f['clock'] - f['step'] for f in fs).items()))}")
        print(f"  reads at 0x3A88 per frame: {dict(sorted(Counter(f['reads'] for f in fs).items()))}; "
              f"last - first reading: {dict(sorted(Counter(f['step'] - f['first'] for f in fs).items()))}")
        print(f"  ticks word: {dict(sorted(Counter(f['ticks'] for f in fs).items()))}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
