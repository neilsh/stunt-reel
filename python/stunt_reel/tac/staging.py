"""Stage one film for an emulator capture run.

PLAYONE.EXE takes no film argument and its listbox only jumps by first letter, so
the mount holds the demo's engine files and a VAULT with just this film's .FLM and
.ALL: the keys are then always the first letter, Down, Enter. Staging copies into a
fresh stage directory under the data root and writes a conf that mounts it beside the mount:
dosbox-automation refuses a mount under the checkout ("outside allowed directories").
"""

from __future__ import annotations

import itertools
import os
import shutil
from pathlib import Path
from typing import TYPE_CHECKING, Literal, NamedTuple

from stunt_reel import dataroot, parity_layout
from stunt_reel.all_archive import stub_sound_samples
from stunt_reel.tac.emulator import LaunchFailed

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

#: ``capture`` (also used by ``play``) is the dynamic core at 45,000 cycles, the middle of the
#: plateau where PLAYONE draws a new page on about 99% of emulated frames (7,000: 46%; more than
#: 100,000 or ``max`` draws fewer). Its replays are byte-identical and it costs 0.23 of a host core
#: against the normal core's 0.39 at the same rate (capture-dosbox-automation.md § 4.4).
#: ``archive`` is the fast core for MAKEONE, which nothing samples (ADR 0023: 13 s against 179 s).
CpuProfile = Literal["capture", "archive"]

#: How a staged film's ``.ALL`` holds its sound range: ``stubbed`` replaces each chunk in it with
#: one byte, as replays repeat with (ADR 0043); ``kept`` copies the archive as is.
SoundSamples = Literal["stubbed", "kept"]
_CPU_LINES: dict[str, tuple[str, str]] = {
    "capture": ("core = dynamic", "cpu_cycles = 45000"),
    "archive": ("core = dynamic", "cpu_cycles = max"),
}


def cpu_settings(cpu: CpuProfile) -> tuple[str, str]:
    """The ``core`` and ``cpu_cycles`` values the *cpu* profile's conf sets."""
    core, cycles = (line.partition(" = ")[2] for line in _CPU_LINES[cpu])
    return core, cycles


__all__ = [
    "ENGINE_FILES",
    "MAKEONE_FILES",
    "CpuProfile",
    "StagedMount",
    "cpu_settings",
    "mount_refusal",
    "render_conf",
    "stage_film",
    "stage_makeone",
    "stage_play",
    "unstage",
]

#: Mount labels are per call, so two sessions in one process cannot share a mount.
_LABELS: Iterator[int] = itertools.count(1)


class StagedMount(NamedTuple):
    """One session's staged mount and the conf that mounts it, both inside :attr:`root`."""

    mount: Path
    conf: Path

    @property
    def root(self) -> Path:
        """The stage directory that holds the mount and the conf."""
        return self.conf.parent

    def write_conf(
        self,
        port: int,
        *,
        program: str = "playone.exe",
        cpu: CpuProfile = "capture",
        capture_dir: Path | None = None,
    ) -> Path:
        """Write the conf for *port* running *program* on the *cpu* profile; return its path.

        *capture_dir* is where ``dosbox.capture_start()`` writes its recording.

        Each port gets its own file beside :attr:`conf`, because dump passes launch side by side
        from one stage and a shared file would hand one emulator another's port.
        """
        path = self.conf.with_name(f"{self.conf.stem}-{port}{self.conf.suffix}")
        path.write_text(
            render_conf(self.mount, port=port, program=program, cpu=cpu, capture_dir=capture_dir),
            encoding="utf-8",
        )
        return path


def _stage_label() -> str:
    """A mount label that is unique within this process and across processes."""
    return f"{os.getpid()}-{next(_LABELS)}"


#: Engine files the player needs beside PLAYONE.EXE (everything in the demo root but VAULT).
ENGINE_FILES: tuple[str, ...] = (
    "DRIVER1.BIN",
    "DRIVER2.BIN",
    "DRIVER3.BIN",
    "GAME.CFG",
    "INSTALL.CFG",
    "PFONT.BIN",
    "PLAYONE.EXE",
    "VDATA.BIN",
)

#: What MAKEONE.EXE needs at the mount root; its RES tree is copied beside them.
MAKEONE_FILES: tuple[str, ...] = (
    "MAKEONE.EXE",
    "DRIVER1.BIN",
    "DRIVER2.BIN",
    "DRIVER3.BIN",
    "GAME.CFG",
    "INSTALL.CFG",
    "PFONT.BIN",
    "VDATA.BIN",
)


def _engine_root(film: Path) -> Path:
    """Where PLAYONE's engine files come from: the film's game tree, else the demo.

    A film beside its engine files (``<tree>/VAULT/X.FLM`` with ``PLAYONE.EXE`` in ``<tree>``)
    uses that tree; a film kept anywhere else, such as one ``film:archive make`` converted from another
    folder, takes the demo's, because the engine files are the same for every film.
    """
    beside = film.parent.parent
    if (beside / "PLAYONE.EXE").is_file():
        return beside
    return dataroot.corpus_root() / "stisldem"


#: Paths dosbox-automation's mount policy refuses as "system path": it logs the refusal and
#: leaves the guest at the DOS prompt, so a capture would wait for a film that never starts
#: (docs/cloud-sessions.md § Running the emulator). Only ``/root`` is observed; extend with evidence.
_REFUSED_MOUNT_BASES: tuple[Path, ...] = (Path("/root"),)


def mount_refusal(mount: Path) -> str | None:
    """Why dosbox-automation would refuse to mount *mount*, or None when nothing says it would."""
    for base in _REFUSED_MOUNT_BASES:
        if mount.is_relative_to(base):
            return (
                f"dosbox-automation's mount policy refuses {mount} as a system path "
                f"(it is under {base.as_posix()}); set {dataroot.DATA_ENV} to a directory outside "
                f"{base.as_posix()}, "
                "such as /home/user/stunt-reel.data"
            )
    return None


def _stage(film: Path, populate: Callable[[Path], None]) -> StagedMount:
    """Build one run's mount with *populate*, cleaning up on any failure.

    The stage is labelled per call, so two runs in one process cannot share one, and the
    caller removes it with :func:`unstage` once its emulator has stopped. The conf is written
    at launch ([`StagedMount.write_conf`]) because the port is only known then.

    Raises LaunchFailed, before anything is copied, when :func:`mount_refusal` says the emulator
    would refuse the mount: it would otherwise leave the guest at the DOS prompt, unreported.
    """
    label = _stage_label()
    refusal = mount_refusal(dataroot.data_root() / parity_layout.stage_mount(film.stem, label))
    if refusal is not None:
        raise LaunchFailed(refusal)
    root = dataroot.data_root() / parity_layout.stage_dir(film.stem, label)
    mount_dir = dataroot.data_root() / parity_layout.stage_mount(film.stem, label)
    staged_conf = dataroot.data_root() / parity_layout.stage_conf(film.stem, label)
    try:
        # A killed run can leave a stage under a reused pid's label; stale files must not leak in.
        shutil.rmtree(root, ignore_errors=True)
        (mount_dir / "VAULT").mkdir(parents=True)
        populate(mount_dir)
    except BaseException:
        # The caller never receives these paths, so nothing else can remove them.
        shutil.rmtree(root, ignore_errors=True)
        raise
    return StagedMount(mount_dir, staged_conf)


def unstage(staged: StagedMount) -> None:
    """Delete the whole stage (mount and conf); a second call is a no-op."""
    shutil.rmtree(staged.root, ignore_errors=True)


def render_conf(
    mount: Path,
    *,
    port: int,
    program: str,
    capture_dir: Path | None = None,
    cpu: CpuProfile = "capture",
) -> str:
    """The dosbox-automation conf that mounts *mount*, serves REST on *port* and runs *program*.

    The ``capture`` profile's runs replay bit for bit (``capture-dosbox-automation.md`` § 4.4).
    """
    lines = [
        "[sdl]",
        "output = texture",
        # 2x with 4:3 correction; the default sizes the window from the desktop, which fills it.
        "window_size = 640x480",
        "[dosbox]",
        "machine = svga_s3",
        "[cpu]",
        *_CPU_LINES[cpu],
        "[webserver]",
        "webserver_enabled = true",
        f"webserver_port = {port}",
    ]
    if capture_dir is not None:
        lines += ["[capture]", f"capture_dir = {capture_dir}"]
    lines += [
        "[sblaster]",
        "sbtype = sb16",
        "[autoexec]",
        "@echo off",
        f'mount c "{mount}"',
        "c:",
        program,
    ]
    return "\n".join(lines) + "\n"


def stage_play(
    film: Path,
    archive: Path,
    engine_root: Path | None = None,
    *,
    sound_samples: SoundSamples = "stubbed",
) -> StagedMount:
    """Stage *film* and its *archive* alone in a mount for PLAYONE.EXE.

    The engine files come from *engine_root* when given (a game tree, to run another PLAYONE.EXE
    build), else from the film's own tree or the demo. The film is copied into the mount's VAULT
    under its own name and the archive as ``<film stem>.ALL``, its sound samples stubbed unless
    *sound_samples* is ``kept``. Every call gets its own mount,
    so concurrent captures of one film do not share files.

    Raises FileNotFoundError if the film or archive is missing, and ArchiveError if a stubbed
    archive is malformed. Returns the stage; its conf is
    written at launch (``StagedMount.write_conf``).
    """
    for needed in (film, archive):
        if not needed.is_file():
            msg = f"{needed} not found (the film's .FLM and .ALL must sit together)"
            raise FileNotFoundError(msg)
    source_root = engine_root if engine_root is not None else _engine_root(film)

    def populate(mount_dir: Path) -> None:
        for name in ENGINE_FILES:
            shutil.copy2(source_root / name, mount_dir / name)
        shutil.copy2(film, mount_dir / "VAULT" / film.name)
        staged_all = mount_dir / "VAULT" / f"{film.stem}.ALL"
        if sound_samples == "kept":
            shutil.copy2(archive, staged_all)
        else:
            staged_all.write_bytes(stub_sound_samples(archive.read_bytes()))

    return _stage(film, populate)


def stage_film(film: Path, engine_root: Path | None = None) -> StagedMount:
    """Stage *film* with the ``.ALL`` that sits beside it (see :func:`stage_play`)."""
    return stage_play(film, film.with_suffix(".ALL"), engine_root)


def stage_makeone(film: Path, game_root: Path) -> StagedMount:
    """Stage *film* in a fresh mount for MAKEONE.EXE (launch it with ``program="makeone.exe"``).

    The mount holds :data:`MAKEONE_FILES`, the whole ``RES`` tree from *game_root* and
    the film in its VAULT directory only, and is never reused: MAKEONE writes its ``.ALL`` into the mount, so
    a mount that already held one would make the output ambiguous.
    """
    res = game_root / "RES"
    for needed in (film, res):
        if not needed.exists():
            raise FileNotFoundError(
                f"{needed} not found (MAKEONE needs the film and the game's RES tree)"
            )

    def populate(mount_dir: Path) -> None:
        for name in MAKEONE_FILES:
            shutil.copy2(game_root / name, mount_dir / name)
        shutil.copytree(res, mount_dir / "RES")
        shutil.copy2(film, mount_dir / "VAULT" / film.name)

    return _stage(film, populate)
