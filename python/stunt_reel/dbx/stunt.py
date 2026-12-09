"""Boot STUNT.EXE in DOSBox-X on one staged set and walk its menus to the flight.

The UI path is the one driven by hand on the retail build: two Escapes past the intro, the
copy-protection answer, two No answers, then Set Designer, Load, the set's name, Fly Stunt and
the top panel's flight start. The last click is the boot's; probes arm after it.
"""

from __future__ import annotations

import contextlib
import os
import shutil
import subprocess
import tempfile
import time
from contextlib import contextmanager
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

from stunt_reel.dbx import boot
from stunt_reel.dbx.link import Link, LinkError, Listener

if TYPE_CHECKING:
    from collections.abc import Iterator

#: The unpatched STUNT.EXE image paragraph holding DGROUP.
DGROUP_PARAGRAPH: int = 0x1486
#: The DS word the per-tick timer callback increments; `run_plan`'s film clock.
CLOCK: int = 0x9206

#: The BIOS key word for Escape, which skips the intro.
ESC: tuple[int, int] = (0x1B, 0x01)


@dataclass(frozen=True, slots=True)
class Wait:
    """Pause for *seconds* of wall clock."""

    seconds: float


@dataclass(frozen=True, slots=True)
class Keys:
    """Queue *keys* through the BIOS keyboard buffer."""

    keys: tuple[tuple[int, int], ...]


@dataclass(frozen=True, slots=True)
class Click:
    """Click the game's mouse words at screen (*x*, *y*)."""

    x: int
    y: int


@dataclass(frozen=True, slots=True)
class LoadSet:
    """Type ``s`` and the staged set's lower-case stem into the Load Set field."""


type UiAction = Wait | Keys | Click | LoadSet


def _typed(text: str) -> tuple[tuple[int, int], ...]:
    """The BIOS key words for each character of *text*."""
    return tuple(boot.char_key(char) for char in text)


#: The eight UI steps, each its actions in order; the click on the flight menu starts the flight.
UI_STEPS: tuple[tuple[UiAction, ...], ...] = (
    (Wait(8.0), Keys((ESC,)), Wait(4.0), Keys((ESC,)), Wait(3.0)),
    (Keys((*_typed("1"), boot.KEY_ENTER)), Wait(4.0)),
    (Keys(_typed("n")), Wait(3.0), Keys(_typed("n")), Wait(4.0)),
    (Click(128, 141), Wait(6.0)),
    (Click(226, 176), Wait(3.0)),
    (LoadSet(), Wait(6.0)),
    (Click(235, 191), Wait(8.0)),
    (Click(40, 28),),
)


def _sm(link: Link, ds: int, off: int, data: bytes) -> None:
    """Write *data* at ``DS:off`` one hex byte at a time (`SM` reads a bare ``AF`` as a flag)."""
    link.ex(f"SM {ds:04X}:{off:04X} " + " ".join(f"0{byte:02X}" for byte in data))


def click(link: Link, ds: int, x: int, y: int) -> None:
    """Poke the game's mouse words and click at screen (*x*, *y*) with DS paragraph *ds*."""
    _sm(link, ds, 0x91F6, b"".join(value.to_bytes(2, "little") for value in (x, y)))
    _sm(link, ds, 0x91CE, b"\xff")
    time.sleep(0.5)
    link.req("BREAK")
    _sm(link, ds, 0x91F4, b"\x01")
    link.ex(f"FM {ds:04X}:91F4")
    link.ex("RUN")
    time.sleep(1.0)
    link.req("BREAK")
    link.ex("BPDEL *")
    _sm(link, ds, 0x91F4, b"\x00")
    link.ex("RUN")
    time.sleep(0.5)


def stage_set(set_file: Path, build: Path) -> Path:
    """A fresh temporary copy of *build* without ``NEV_001`` or ``*.exo``, with *set_file* in
    ``SETS/<NAME>.SET``; the caller removes the stage."""
    if not set_file.is_file():
        msg = f"{set_file} not found"
        raise FileNotFoundError(msg)
    if not (build / "STUNT.EXE").is_file():
        msg = f"{build} has no STUNT.EXE"
        raise FileNotFoundError(msg)
    stage = Path(tempfile.mkdtemp(prefix=f"stunt-{set_file.stem.lower()}-"))
    try:
        shutil.copytree(
            build,
            stage,
            dirs_exist_ok=True,
            ignore=shutil.ignore_patterns("NEV_001", "*.exo", "*.EXO"),
        )
        sets = stage / "SETS"
        sets.mkdir(exist_ok=True)
        shutil.copy2(set_file, sets / f"{set_file.stem.upper()}.SET")
    except BaseException:
        shutil.rmtree(stage, ignore_errors=True)
        raise
    return stage


@dataclass(frozen=True, slots=True)
class BootedStunt:
    """STUNT.EXE at its started flight: the debugger link, load paragraph and staged tree."""

    link: Link
    load: int
    stage: Path

    @property
    def ds(self) -> int:
        """The runtime DS."""
        return self.load + DGROUP_PARAGRAPH


def _load_set(link: Link, set_file: Path) -> None:
    """Type ``s`` and *set_file*'s lower-case stem, then Enter (the field swallows one key)."""
    boot.send_keys(link, (*_typed("s" + set_file.stem.lower()), boot.KEY_ENTER))


def _run_step(link: Link, set_file: Path, step: tuple[UiAction, ...], ds: int | None) -> None:
    """Play one UI step's actions in order; a click needs *ds*."""
    for action in step:
        if isinstance(action, Wait):
            time.sleep(action.seconds)
        elif isinstance(action, Keys):
            boot.send_keys(link, action.keys)
        elif isinstance(action, Click):
            if ds is None:
                msg = "a click before the load paragraph is known"
                raise ValueError(msg)
            click(link, ds, action.x, action.y)
        else:
            _load_set(link, set_file)


@contextmanager
def booted_stunt(set_file: Path, build: Path, *, cycles: str = "max") -> Iterator[BootedStunt]:
    """Stage *set_file* on *build*, boot STUNT.EXE and walk to a started flight; clean up on exit.

    Yields with the flight running and no probes armed: the caller arms them and resumes.
    """
    exe = boot.dosbox_x_exe()
    stage = stage_set(set_file, build)
    listener: Listener | None = None
    proc: subprocess.Popen[bytes] | None = None
    link: Link | None = None
    try:
        with boot.emulator_stdio() as tty:
            conf = stage / "dosbox-x.conf"
            template = boot.TEMPLATE.read_text(encoding="utf-8").replace("PLAYONE.EXE", "STUNT.EXE")
            conf.write_text(
                boot.render_conf(template, mount=stage, cycles=cycles),
                encoding="utf-8",
                newline="\n",
            )
            # Upper case: the debugger upper-cases the relative path MEMDUMPBIN names (Link).
            dump_dir = stage / "DUMP"
            dump_dir.mkdir()
            listener = Listener()
            proc = subprocess.Popen(  # noqa: S603 - the pinned emulator and our own conf
                [
                    str(exe),
                    "-conf",
                    str(conf),
                    "-fastlaunch",
                    "-set",
                    f"dosbox mcp_server={listener.port}",
                ],
                cwd=stage,
                env=boot.emulator_env(dict(os.environ)),
                stdin=tty,
                stdout=tty,
                stderr=tty,
            )
            link = Link(listener.accept(boot.ACCEPT_TIMEOUT), dump_dir, cwd=stage)
            link.req("PING")
            for step in UI_STEPS[:3]:
                _run_step(link, set_file, step, None)
            load = boot.parse_mcbs(link.ex("DOS MCBS"), "STUNT") + 0x10
            for step in UI_STEPS[3:]:
                _run_step(link, set_file, step, load + DGROUP_PARAGRAPH)
            yield BootedStunt(link, load, stage)
    finally:
        if link is not None:
            with contextlib.suppress(LinkError, OSError):
                link.req("BREAK", timeout=2.0)
            link.close()
        if proc is not None:
            proc.kill()
            proc.wait(timeout=30)
        if listener is not None:
            listener.close()
        shutil.rmtree(stage, ignore_errors=True)
