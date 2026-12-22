"""Sum lcov tracefiles from separate coverage runs into one (issue #1967).

Line (``DA``), function (``FN``/``FNDA``) and branch (``BRDA``) hits add up per source file;
``LF``/``LH``, ``FNF``/``FNH`` and ``BRF``/``BRH`` are recomputed from the sums. Merging
tracefiles, not ``.profraw`` profiles, lets each part report from its own binaries.

Usage: ``python python/scripts/lcov_merge.py OUT PART...`` (run by ``mise run cov-merge``).
"""

from __future__ import annotations

import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Sequence


@dataclass
class _File:
    lines: dict[int, int] = field(default_factory=dict)
    fn_line: dict[str, int] = field(default_factory=dict)
    fn_hits: dict[str, int] = field(default_factory=dict)
    branches: dict[tuple[str, str, str], int | None] = field(default_factory=dict)


def _add(old: int | None, new: int | None) -> int | None:
    """Sum two branch counts where ``None`` (lcov's ``-``) means never reached."""
    if old is None:
        return new
    return old if new is None else old + new


class LcovError(ValueError):
    """A tracefile record that does not parse, naming the file, line and text."""


def parse(text: str, files: dict[str, _File], source: str = "<text>") -> None:
    """Add the records of one tracefile *text* into *files*; *source* names it in errors."""
    current: _File | None = None
    for number, raw in enumerate(text.splitlines(), 1):
        key, _, value = raw.strip().partition(":")
        try:
            if key == "SF":
                current = files.setdefault(value, _File())
            elif key == "end_of_record":
                current = None
            elif current is not None:
                _record(current, key, value)
        except ValueError as err:
            msg = f"{source}:{number}: malformed {key} record {raw.strip()[:120]!r} ({err})"
            raise LcovError(msg) from err


def _record(current: _File, key: str, value: str) -> None:
    """Add one ``DA``/``FN``/``FNDA``/``BRDA`` record to *current*; other keys are ignored."""
    if key == "DA":
        line, count = value.split(",")[:2]
        current.lines[int(line)] = current.lines.get(int(line), 0) + int(count)
    elif key == "FN":
        line, name = value.split(",", 1)
        current.fn_line.setdefault(name, int(line))
    elif key == "FNDA":
        count, name = value.split(",", 1)
        current.fn_hits[name] = current.fn_hits.get(name, 0) + int(count)
    elif key == "BRDA":
        line, block, branch, taken = value.split(",")
        slot = (line, block, branch)
        hits = None if taken == "-" else int(taken)
        current.branches[slot] = _add(current.branches.get(slot), hits)


def render(files: dict[str, _File]) -> str:
    """One tracefile holding *files*, sorted by path."""
    out: list[str] = []
    for path in sorted(files):
        f = files[path]
        out += ["SF:" + path]
        names = sorted(f.fn_line.keys() | f.fn_hits.keys(), key=lambda n: (f.fn_line.get(n, 0), n))
        out += [f"FN:{f.fn_line[n]},{n}" for n in names if n in f.fn_line]
        out += [f"FNDA:{f.fn_hits.get(n, 0)},{n}" for n in names]
        out += [f"FNF:{len(names)}", f"FNH:{sum(1 for n in names if f.fn_hits.get(n, 0))}"]
        for (line, block, branch), taken in sorted(
            f.branches.items(), key=lambda kv: tuple(map(int, kv[0]))
        ):
            out.append(f"BRDA:{line},{block},{branch},{'-' if taken is None else taken}")
        if f.branches:
            out += [f"BRF:{len(f.branches)}", f"BRH:{sum(1 for t in f.branches.values() if t)}"]
        out += [f"DA:{line},{count}" for line, count in sorted(f.lines.items())]
        out += [
            f"LF:{len(f.lines)}",
            f"LH:{sum(1 for c in f.lines.values() if c)}",
            "end_of_record",
        ]
    return "\n".join(out) + "\n"


def merge(texts: Sequence[str], sources: Sequence[str] = ()) -> str:
    """The sum of the tracefile *texts*; *sources* name them in a parse error."""
    files: dict[str, _File] = {}
    for i, text in enumerate(texts):
        parse(text, files, sources[i] if i < len(sources) else f"<text {i}>")
    return render(files)


def main(argv: Sequence[str] | None = None) -> int:
    args = list(sys.argv[1:] if argv is None else argv)
    if {"-h", "--help"} & set(args):
        print(__doc__)
        return 0
    if len(args) < 2:
        print("usage: lcov_merge.py OUT PART...", file=sys.stderr)
        return 2
    out, parts = Path(args[0]), [Path(p) for p in args[1:]]
    missing = [str(p) for p in parts if not p.is_file()]
    if missing:
        print(f"lcov_merge: missing {', '.join(missing)}", file=sys.stderr)
        return 1
    out.parent.mkdir(parents=True, exist_ok=True)
    try:
        merged = merge([p.read_text(encoding="utf-8") for p in parts], [str(p) for p in parts])
    except LcovError as err:
        print(f"lcov_merge: {err}", file=sys.stderr)
        return 1
    out.write_text(merged, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
