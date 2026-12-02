"""Addresses and dialog keys for driving PLAYONE.EXE through dosbox-automation.

A run is a plan (``plan.py``): Lua traces the film clock per emulated frame, then replays the
boot and dumps the frames Python picked. The dialog is driven by ``KBD_*`` key names in the
generated Lua (``film_selection_names``). The retired DOSBox-X harness is described in
``research/playone-exe/dosbox-x-legacy.md``.
"""

from __future__ import annotations

import hashlib
from dataclasses import dataclass
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from pathlib import Path

__all__ = [
    "AUTOMATION_DS",
    "BANK_WORD_12_OFFSET",
    "DGROUP_PARAGRAPH",
    "FILM_CLOCK_OFFSET",
    "FILM_PREFIX_LETTER",
    "GLOBAL_TICK_OFFSET",
    "IMAGE_PARAGRAPH",
    "LAYOUTS",
    "PATCH3",
    "UNPATCHED",
    "WORKING_PALETTE_OFFSET",
    "PlayoneLayout",
    "UnknownBuild",
    "film_selection_names",
    "layout_for",
]

#: DS offset of the active film clock, 50 Hz ticks into the film (# [MEM-FLM-TICK]).
FILM_CLOCK_OFFSET: int = 0x4896
#: DS offset of the global 50 Hz timer tick, whose offset from the film clock is not constant (memory.md 3.2).
GLOBAL_TICK_OFFSET: int = 0x22B8
#: First letter of the film to play when a name is missing; jumps the listbox.
FILM_PREFIX_LETTER: str = "c"
#: DGROUP paragraph within the image, and the paragraph dosbox-automation loads the image at.
DGROUP_PARAGRAPH: int = 0x0D51
IMAGE_PARAGRAPH: int = 0x01F5
#: Runtime DS under dosbox-automation: image + DGROUP.
AUTOMATION_DS: int = IMAGE_PARAGRAPH + DGROUP_PARAGRAPH
#: DS offset of the working palette in 6-bit DAC units (768 bytes).
WORKING_PALETTE_OFFSET: int = 0x2768
#: Work-segment offset of angle-bank word 0x12, var 10's change since the previous frame, which
#: ``BVGT 0x12`` reads to pick a rotor's arm (``research/playone-exe/angle-bank.md``); the same
#: on both builds.
BANK_WORD_12_OFFSET: int = 0x8120


class UnknownBuild(ValueError):  # noqa: N818 - names the condition, like NoArchive
    """A PLAYONE.EXE whose hash matches no known layout, so its offsets are unknown."""


@dataclass(frozen=True)
class PlayoneLayout:
    """Where one build of PLAYONE.EXE keeps what a capture reads, identified by its SHA-256.

    Offsets are DS-relative. Patch #3 relinked the program: its DGROUP starts 0xE0 paragraphs
    lower. Data at DS:0x2200 and above moved down by 0x67A; ``work_segment_pointer``, below
    0x0A00, moved up by 0x7C instead (``research/playone-exe/patch3.md``).
    """

    name: str
    sha256: str
    dgroup_paragraph: int
    film_clock: int
    global_tick: int
    #: DS offsets of the slot pass's clock and of the ticks word, which holds the ticks since the
    #: previous slot pass; a window pass records both with the page it keeps.
    slot_clock: int
    slot_ticks: int
    working_palette: int
    #: DS offsets of the two words holding the composed pages' segments (the tear test).
    composed_pages: tuple[int, int]
    #: DS offset of the word holding the display-list work segment (``mov es,[...]``), which
    #: the lighting probe reads to find the light vector.
    work_segment_pointer: int
    #: The display-list work segment's paragraph within the image.
    work_paragraph: int
    #: DS offset of var 10 at the previous frame's bank write (``p10``).
    previous_var10: int
    #: Names of the offsets above that were inferred from another build, not read from this one's
    #: code, in field spelling (ADR 0057).
    inferred: tuple[str, ...] = ()

    @property
    def ds(self) -> int:
        """Runtime DS under dosbox-automation: the load paragraph plus DGROUP's."""
        return IMAGE_PARAGRAPH + self.dgroup_paragraph

    @property
    def work_segment(self) -> int:
        """Runtime work segment under dosbox-automation: the load paragraph plus the image's."""
        return IMAGE_PARAGRAPH + self.work_paragraph


#: The 1992 PLAYONE.EXE that ``corpus/stuntisl`` and the demo ship (102,703 bytes).
UNPATCHED = PlayoneLayout(
    name="unpatched",
    sha256="3c93493c5ec4eb64e4942ccaaa77d3fdb658fb5b5ab0f2454e57590ffe9977f4",
    dgroup_paragraph=DGROUP_PARAGRAPH,
    film_clock=FILM_CLOCK_OFFSET,
    global_tick=GLOBAL_TICK_OFFSET,
    slot_clock=0x489A,
    slot_ticks=0x22DC,
    working_palette=WORKING_PALETTE_OFFSET,
    composed_pages=(0x22CA, 0x22CC),
    work_segment_pointer=0x0542,
    work_paragraph=0x15D4,
    previous_var10=0x22BC,
)
#: Patch #3's PLAYONE.EXE (97,790 bytes; ``mise run game-builds`` puts it in the ``patch3`` tree).
PATCH3 = PlayoneLayout(
    name="patch3",
    sha256="fc532c94e4ff3e70bffdc3c51b72cce5f5a20e5d502256bb9fb58c3c4f411769",
    dgroup_paragraph=0x0C71,
    film_clock=0x421C,
    global_tick=0x1C3E,
    # Inferred from the uniform 0x67A shift, as `composed_pages` below is.
    slot_clock=0x4220,
    slot_ticks=0x1C62,
    working_palette=0x20EE,
    # Inferred from the uniform 0x67A shift, not read from code; a live tear rate checks it,
    # and a capture's composed_matches of zero would say the offsets read no real page.
    composed_pages=(0x1C50, 0x1C52),
    # Patch #3 shifts DGROUP data below 0x0A00 by +0x7C; 13 instructions that read 0x0542 on the
    # unpatched build read 0x05BE here (#170 pairs the same offset by function).
    work_segment_pointer=0x05BE,
    # Relocated by 22 `mov ax, seg` immediates (patch3.md); `pair-builds` matches 0x22BC to 0x1C42.
    work_paragraph=0x14BF,
    previous_var10=0x1C42,
    inferred=("slot_clock", "slot_ticks", "composed_pages"),
)
LAYOUTS: tuple[PlayoneLayout, ...] = (UNPATCHED, PATCH3)


def layout_for(exe: Path) -> PlayoneLayout:
    """The layout of the PLAYONE.EXE at *exe*; raises UnknownBuild for any other file."""
    digest = hashlib.sha256(exe.read_bytes()).hexdigest()
    for layout in LAYOUTS:
        if layout.sha256 == digest:
            return layout
    known = ", ".join(f"{layout.name} {layout.sha256[:8]}" for layout in LAYOUTS)
    raise UnknownBuild(f"{exe} (sha256 {digest[:8]}) is no known PLAYONE.EXE build ({known})")


def film_selection_names(name: str) -> list[str]:
    """The dosbox-automation key names that select the film whose file name starts with name[0].

    The listbox starts on [..]; the prefix jump lands on the first entry starting with the
    letter (the film's .ALL, when VAULT holds only that film's pair), one Down selects its
    .FLM, and Enter confirms.
    """
    letter = name[:1].lower() or FILM_PREFIX_LETTER
    return [f"KBD_{letter}", "KBD_down", "KBD_enter"]
