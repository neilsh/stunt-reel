"""Compare `stuntreel music-wav`'s OPL2 register writes with those of `DRIVER3.BIN` itself.

Runs the driver's own code in an 8086 emulator for every `.XMA`, `.XMP` and `.XMM` song of a
game folder, then `stuntreel` for the same songs, and prints one row per run and a total.
`result` compares the chip state at the first key-on and every later value-changing write;
`every_write` compares the whole write sequence, unchanged values included.
`unicorn` is GPL-2.0, so it is never a project dependency:

    cargo build --release -p stunt-cli
    uv run --no-project --with unicorn python compare_writes.py <gamedir> <stuntreel> <outdir>

The game folder is a `builds/patched`; the logs and audio in `outdir` are derived from the
game and are never committed.
"""

import csv
import pathlib
import struct
import subprocess
import sys

from unicorn import UC_ARCH_X86, UC_HOOK_INSN, UC_MODE_16, Uc
from unicorn.x86_const import (
    UC_X86_INS_IN,
    UC_X86_INS_OUT,
    UC_X86_REG_AX,
    UC_X86_REG_CS,
    UC_X86_REG_DS,
    UC_X86_REG_ES,
    UC_X86_REG_IP,
    UC_X86_REG_SP,
    UC_X86_REG_SS,
)

# Segments in the emulator: driver, VDATA, song, state table, timbre cache, stack, return.
DRIVER, VDATA, SONG, STATE, CACHE, STACK, RETURN = (
    0x1000,
    0x2000,
    0x3000,
    0x5000,
    0x6000,
    0x8000,
    0x0800,
)
# More service calls than any shipped song lasts.
CALL_LIMIT = 20000


def songs(res: bytes) -> list[bytes]:
    """The songs of a music file, each from its `FORM XDIR`, in item order."""
    starts, at = [], 0
    while (at := res.find(b"XDIR", at)) >= 0:
        starts.append(at - 8)
        at += 4
    return [
        res[s : starts[i + 1] if i + 1 < len(starts) else len(res)] for i, s in enumerate(starts)
    ]


def driver_log(
    driver: bytes, vdata: bytes, song: bytes, percent: int
) -> list[tuple[int, int, int]]:
    """`(tick, register, value)` for every write the driver makes, start-up writes at tick 0."""
    mu = Uc(UC_ARCH_X86, UC_MODE_16)
    mu.mem_map(0, 0x110000)
    mu.mem_write(DRIVER * 16, driver)
    mu.mem_write(VDATA * 16 + 2, vdata)
    mu.mem_write(SONG * 16, song)
    mu.mem_write(RETURN * 16, b"\xf4")
    table, at = {}, struct.unpack_from("<H", driver, 0)[0]
    while (entry := struct.unpack_from("<HH", driver, at))[0] != 0xFFFF:
        table[entry[0]] = entry[1]
        at += 4
    log: list[tuple[int, int, int]] = []
    tick, address = [0], [0]

    def out(_uc, port, _size, value, _user):
        if port == 0x388:
            address[0] = value & 255
        elif port == 0x389:
            log.append((tick[0], address[0], value & 255))

    mu.hook_add(UC_HOOK_INSN, lambda *_: 0, None, 1, 0, UC_X86_INS_IN)
    mu.hook_add(UC_HOOK_INSN, out, None, 1, 0, UC_X86_INS_OUT)

    def call(function, *args):
        words = [0, RETURN, 0, *args]  # return offset and segment, driver handle, arguments
        mu.reg_write(UC_X86_REG_SS, STACK)
        mu.reg_write(UC_X86_REG_SP, 0xFF00)
        mu.mem_write(
            STACK * 16 + 0xFF00, struct.pack(f"<{len(words)}H", *[w & 0xFFFF for w in words])
        )
        for register in (UC_X86_REG_DS, UC_X86_REG_ES):
            mu.reg_write(register, STACK)
        mu.reg_write(UC_X86_REG_AX, function)
        mu.reg_write(UC_X86_REG_CS, DRIVER)
        mu.emu_start(DRIVER * 16 + table[function], RETURN * 16, count=50_000_000)
        ip = mu.reg_read(UC_X86_REG_CS) * 16 + mu.reg_read(UC_X86_REG_IP)
        assert ip == RETURN * 16, (hex(function), hex(ip))
        return mu.reg_read(UC_X86_REG_AX)

    call(0x64)
    call(0x66, 0x388, -1, -1, -1)
    call(0x96)
    call(0x9A, 0, CACHE, call(0x99))
    at = 0
    while vdata[at : at + 2] != b"\xff\xff":
        patch, bank, offset = struct.unpack_from("<BBH", vdata, at)
        if bank == 0 or (bank == 0x7F and 0x23 <= patch <= 0x4B):
            call(0x9C, bank, patch, offset + 2, VDATA)
        at += 6
    sequence = call(0x97, 0, SONG, 0, 0, STATE, 0, 0)
    call(0xAA, sequence)
    call(0xB1, sequence, percent, 0)
    for n in range(CALL_LIMIT):
        if call(0xAE, sequence) != 1:
            return log
        tick[0] = n
        call(0x67)
    raise RuntimeError("the song did not end")


def ours_log(
    stuntreel: str, game: str, outdir: pathlib.Path, song_id: int, copy: str, percent: int
):
    """`(tick, register, value)` for every write `stuntreel music-wav` makes."""
    stem = outdir / f"{copy}-{song_id:04X}-{percent}"
    subprocess.run(
        [
            stuntreel,
            "music-wav",
            "--game",
            game,
            "--song",
            f"0x{song_id:04X}",
            "--copy",
            copy.lower(),
            "--volume",
            str(percent),
            "--out",
            f"{stem}.wav",
            "--opl-log",
            f"{stem}.csv",
        ],
        check=True,
    )
    with open(f"{stem}.csv", newline="") as handle:
        return [
            (int(r["tick"]), int(r["register"], 16), int(r["value"], 16))
            for r in csv.DictReader(handle)
        ]


def state_and_changes(log):
    """The chip state before the first key-on, then each later write that changes it."""
    state = dict.fromkeys(range(256), 0)
    keyed = next(i for i, (_, r, v) in enumerate(log) if 0xB0 <= r <= 0xB8 and v & 0x20)
    for _, register, value in log[:keyed]:
        state[register] = value
    before, changes = dict(state), []
    for tick, register, value in log[keyed:]:
        if register < 0x20 or register == 0xBD:
            changes.append((tick, register, value))  # neither side may write these now
        elif state[register] != value:
            changes.append((tick, register, value))
        state[register] = value
    return before, changes


def main() -> None:
    game, stuntreel, outdir = sys.argv[1], sys.argv[2], pathlib.Path(sys.argv[3])
    outdir.mkdir(parents=True, exist_ok=True)
    root = pathlib.Path(game)
    driver, vdata = (root / "DRIVER3.BIN").read_bytes(), (root / "VDATA.BIN").read_bytes()
    runs = []
    for copy in ("XMA", "XMP", "XMM"):
        for number, high in ((1, 0xC0), (2, 0xC1)):
            res = (root / "RES" / f"MUSIC{number}.{copy}").read_bytes()
            for index, song in enumerate(songs(res)):
                runs.append((copy, high << 8 | index + 2, song, 81))
    volumes = [
        run
        for run in runs
        if (run[0], run[1]) in {("XMA", 0xC002), ("XMA", 0xC010), ("XMP", 0xC00D)}
    ]
    for copy, song_id, song, _ in volumes:
        runs += [(copy, song_id, song, percent) for percent in (6, 31, 56)]
    failed, different = 0, 0
    print("song,volume,driver_writes,our_writes,driver_changes,our_changes,result,every_write")
    for copy, song_id, song, percent in runs:
        theirs = driver_log(driver, vdata, song, percent)
        ours = ours_log(stuntreel, game, outdir, song_id, copy, percent)
        (state_a, changes_a), (state_b, changes_b) = (
            state_and_changes(theirs),
            state_and_changes(ours),
        )
        problems = []
        if state_a != state_b:
            problems.append(
                "state differs at "
                + " ".join(f"{r:02X}" for r in state_a if state_a[r] != state_b[r])
            )
        if changes_a != changes_b:
            n = next(
                (i for i, (a, b) in enumerate(zip(changes_a, changes_b)) if a != b),
                min(len(changes_a), len(changes_b)),
            )
            problems.append(
                f"change {n}: driver {changes_a[n : n + 3]} ours {changes_b[n : n + 3]}"
            )
        failed += bool(problems)
        different += theirs != ours
        print(
            f"{copy}:0x{song_id:04X},{percent},{len(theirs)},{len(ours)},{len(changes_a)},{len(changes_b)},"
            + ("; ".join(problems) or "equal")
            + ("," + ("equal" if theirs == ours else "differs"))
        )
    print(
        f"{len(runs) - failed} of {len(runs)} equal; {len(runs) - different} of {len(runs)} equal in every write"
    )
    sys.exit(bool(failed))


if __name__ == "__main__":
    main()
